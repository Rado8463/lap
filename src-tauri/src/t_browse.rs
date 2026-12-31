/**
 * Disk tab: opening a folder that is only browsed (its album is not listed under Albums).
 * The files directly in the folder are registered together with their basic data, so the list shows at once; the rest of
 * the metadata (XMP, ICC, comments ...) is read afterwards by one background thread that steps aside for thumbnails.
 */
use crate::t_sqlite::{AFile, AFolder, AThumb, Album, FolderScanState, FolderSubfolderState};
use crate::t_utils;
use once_cell::sync::Lazy;
use std::collections::VecDeque;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::Emitter;
use walkdir::WalkDir;

const SCANNER: &str = "deep_metadata";
const SCANNER_VERSION: i64 = 1;

#[derive(Clone)]
struct Pending {
    library_id: String,
    album_id: i64,
    folder_id: i64,
    file_id: i64,
}

#[derive(Default)]
struct Backfill {
    queue: VecDeque<Pending>,
    running: bool,
    /// The selected photo: its metadata are announced right away, not with the next batch.
    urgent: i64,
}

static BACKFILL: Lazy<Mutex<Backfill>> = Lazy::new(|| Mutex::new(Backfill::default()));

/// Register the new files of the folder, start reading their complete metadata and return their number.
pub(crate) fn register_folder(app: &tauri::AppHandle, album_id: i64, folder_path: &str) -> Result<u32, String> {
    let Some(registered) = register_files(album_id, folder_path)? else { return Ok(0) };
    if !registered.incomplete.is_empty() {
        let library_id = crate::t_config::current_library_id()?;
        let folder_id = registered.folder_id;
        start_backfill(app, registered.incomplete.into_iter().map(|file_id| Pending {
            library_id: library_id.clone(), album_id, folder_id, file_id,
        }).collect());
    }
    Ok(registered.count)
}

struct Registered {
    folder_id: i64,
    /// Number of the files that were added now.
    count: u32,
    /// Files whose complete metadata are not read yet.
    incomplete: Vec<i64>,
}

/// `None` leaves everything to the regular folder sync: the album is busy, or a known file was changed, renamed or
/// deleted meanwhile (that one recognizes renamed files).
fn register_files(album_id: i64, folder_path: &str) -> Result<Option<Registered>, String> {
    let busy = || t_utils::album_scan_active(album_id) || t_utils::album_removal_pending(album_id);
    if busy() {
        return Ok(None);
    }
    let lock = t_utils::album_sync_lock(album_id);
    let _guard = lock.write().map_err(|_| format!("Album sync lock poisoned: {album_id}"))?;
    if busy() {
        return Ok(None);
    }
    let started = Instant::now();
    let album = Album::get_album_by_id(album_id)?;
    if album.small_image_filter != 0
        || album.excludes_path(Path::new(folder_path))
        || !t_utils::directory_accessible(folder_path)
    {
        return Ok(None);
    }
    // Taken before the listing: a file added while it runs makes the next sync look again.
    let folder_modified = t_utils::FileInfo::new(folder_path)?.modified;
    let folder_id = AFolder::add_to_db(album_id, folder_path)?.id.ok_or("Folder has no id")?;
    let mut known = AFile::file_stats_in_folder(folder_id)?;
    let had_files = !known.is_empty();
    let mut has_subfolders = false;
    let mut new_files = Vec::new();
    for entry in WalkDir::new(folder_path)
        .min_depth(1)
        .max_depth(1)
        .into_iter()
        .filter_entry(t_utils::is_visible_or_root)
    {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.file_type().is_dir() {
            has_subfolders = true;
        }
        if !entry.file_type().is_file() {
            continue;
        }
        let Some(path) = entry.path().to_str() else { continue };
        let Some(file_type) = t_utils::get_file_type(path) else { continue };
        if !album.allows_file_type(file_type) {
            continue;
        }
        match known.remove(&t_utils::get_file_name(path)) {
            Some((size, modified)) => {
                let unchanged = entry.metadata().is_ok_and(|meta| {
                    meta.len() as i64 == size && t_utils::systemtime_to_timestamp(meta.modified().ok()) == modified
                });
                if !unchanged {
                    return Ok(None);
                }
            }
            None => new_files.push((folder_id, path.to_string(), file_type)),
        }
    }
    if !known.is_empty() {
        return Ok(None);
    }

    let registered = AFile::add_many_lite(&new_files, chrono::Utc::now().timestamp_millis());
    let mut ids: Vec<i64> = registered.iter().flatten().filter_map(|file| file.id).collect();
    let count = ids.len() as u32;
    // The folder is up to date now: the regular sync that follows finds nothing to do.
    FolderSubfolderState::update_after_scan(album_id, &[FolderSubfolderState {
        path: folder_path.to_string(),
        created_at: None,
        modified_at: folder_modified,
        inode: None,
        has_subfolders,
    }])?;
    FolderScanState::mark_completed(
        folder_id,
        FolderScanState::LIVE_PHOTO_PAIRING,
        FolderScanState::LIVE_PHOTO_PAIRING_VERSION,
    )?;
    if count > 0 && crate::t_synclog::enabled() {
        crate::t_synclog::log(&format!(
            "browse: {count} files registered in {} ms: {folder_path}", started.elapsed().as_millis()));
    }

    // Lap was closed before the metadata of the folder were complete: read them for all of its files.
    if had_files && FolderScanState::needs_version(folder_id, SCANNER, SCANNER_VERSION)? {
        let waiting = BACKFILL.lock().map_err(|e| e.to_string())?.queue.iter().any(|item| item.folder_id == folder_id);
        if !waiting {
            ids = AFile::get_files_by_folder_id(folder_id)?.into_iter().filter_map(|file| file.id).collect();
        }
    }
    Ok(Some(Registered { folder_id, count, incomplete: ids }))
}

/// The folder opened last goes first.
fn start_backfill(app: &tauri::AppHandle, items: Vec<Pending>) {
    let Ok(mut state) = BACKFILL.lock() else { return };
    for item in items.into_iter().rev() {
        state.queue.push_front(item);
    }
    if !state.running {
        state.running = true;
        let app = app.clone();
        std::thread::spawn(move || run_backfill(app));
    }
}

fn run_backfill(app: tauri::AppHandle) {
    // The list and the first thumbnails come first.
    std::thread::sleep(Duration::from_millis(1500));
    let mut done: Vec<Pending> = Vec::new();
    let mut last_event = Instant::now();
    loop {
        let (item, urgent) = {
            let Ok(mut state) = BACKFILL.lock() else { return };
            match state.queue.pop_front() {
                Some(item) => {
                    let urgent = state.urgent == item.file_id;
                    (item, urgent)
                }
                None => {
                    state.running = false;
                    break;
                }
            }
        };
        if !urgent {
            wait_for_thumbnails();
        }
        let result = crate::t_cmds::with_current_library(&item.library_id, || {
            if t_utils::album_removal_pending(item.album_id) {
                return Ok(false);
            }
            let lock = t_utils::album_sync_lock(item.album_id);
            let _guard = lock.read().map_err(|e| e.to_string())?;
            if Album::get_album_by_id(item.album_id).is_err() {
                return Ok(false);
            }
            if let Err(error) = AThumb::with_generation_guard(item.file_id, 0, || AFile::refresh_metadata(item.file_id, true)) {
                eprintln!("browse: metadata of file {} not read: {error}", item.file_id);
            }
            Ok(true)
        });
        if !matches!(result, Ok(true)) {
            // The album was removed or another library was opened.
            if let Ok(mut state) = BACKFILL.lock() {
                state.queue.retain(|other| other.album_id != item.album_id || other.library_id != item.library_id);
            }
            continue;
        }
        let folder_done = BACKFILL.lock()
            .is_ok_and(|state| !state.queue.iter().any(|other| other.folder_id == item.folder_id));
        if folder_done {
            let _ = crate::t_cmds::with_current_library(&item.library_id, || {
                FolderScanState::mark_completed(item.folder_id, SCANNER, SCANNER_VERSION)
            });
        }
        done.push(item);
        if urgent || folder_done || done.len() >= 100 || last_event.elapsed() >= Duration::from_secs(2) {
            announce(&app, &mut done);
            last_event = Instant::now();
        }
    }
    announce(&app, &mut done);
}

/// Thumbnails use the same disk: wait (not for ever) while many of them are being made.
fn wait_for_thumbnails() {
    let permits = crate::t_sqlite::thumb_background_generation_permits();
    for _ in 0..80 {
        if permits.available_permits() > 0 {
            return;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

fn announce(app: &tauri::AppHandle, done: &mut Vec<Pending>) {
    let Some(library_id) = done.last().map(|item| item.library_id.clone()) else { return };
    let ids: Vec<i64> = done.drain(..).filter(|item| item.library_id == library_id).map(|item| item.file_id).collect();
    let _ = app.emit("browse-metadata-ready", serde_json::json!({ "library_id": library_id, "file_ids": ids }));
}

/// Browse-only folder of the Disk tab: register its files before the list is shown.
#[tauri::command]
pub async fn browse_disk_folder(app_handle: tauri::AppHandle, album_id: i64, folder_path: String) -> Result<u32, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let library_id = crate::t_config::current_library_id()?;
        crate::t_cmds::with_current_library(&library_id, || register_folder(&app_handle, album_id, &folder_path))
    })
    .await
    .map_err(|e| format!("Opening the folder failed: {e}"))?
}

/// The selected photo gets its complete metadata next.
#[tauri::command]
pub fn browse_prioritize(file_id: i64) {
    let Ok(mut state) = BACKFILL.lock() else { return };
    if let Some(position) = state.queue.iter().position(|item| item.file_id == file_id) {
        if let Some(item) = state.queue.remove(position) {
            state.queue.push_front(item);
            state.urgent = file_id;
        }
    }
}

/// A browse-only album becomes a regular one: the album scan that follows reads what is still missing.
#[tauri::command]
pub async fn browse_album_promoted(album_id: i64) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let ids: Vec<i64> = {
            let mut state = BACKFILL.lock().map_err(|e| e.to_string())?;
            let ids = state.queue.iter().filter(|item| item.album_id == album_id).map(|item| item.file_id).collect();
            state.queue.retain(|item| item.album_id != album_id);
            ids
        };
        AFile::mark_metadata_pending(&ids)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::t_sqlite::TEST_DB_PATH;
    use std::path::PathBuf;

    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) {
            TEST_DB_PATH.with(|path| path.replace(None));
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn opened_folder_is_registered_once_and_without_its_subfolders() {
        let root = Fixture(std::env::temp_dir().join(format!("lap-browse-{}", uuid::Uuid::new_v4())));
        let folder = root.0.join("photos");
        std::fs::create_dir_all(folder.join("sub")).unwrap();
        for i in 0..30u32 {
            let ext = if i % 2 == 0 { "jpg" } else { "png" };
            image::RgbImage::new(40 + i, 20).save(folder.join(format!("p{i}.{ext}"))).unwrap();
        }
        image::RgbImage::new(8, 8).save(folder.join("sub").join("inner.png")).unwrap();
        std::fs::write(folder.join("notes.txt"), b"x").unwrap();
        TEST_DB_PATH.with(|path| path.replace(Some(root.0.join("catalog.db").to_str().unwrap().to_string())));
        crate::t_sqlite::create_db().unwrap();
        let folder_path = folder.to_str().unwrap();
        let album_id = Album::add_album_to_db(folder_path).unwrap().id.unwrap();

        let first = register_files(album_id, folder_path).unwrap().unwrap();
        assert_eq!((first.count, first.incomplete.len()), (30, 30));
        let files = AFile::get_files_by_folder_id(first.folder_id).unwrap();
        assert_eq!(files.len(), 30);
        for file in &files {
            let number: u32 = file.name[1..file.name.find('.').unwrap()].parse().unwrap();
            assert_eq!((file.width, file.height), (Some(40 + number), Some(20)));
        }
        let row = AFolder::fetch(folder_path).unwrap().unwrap();
        assert_eq!(row.modified_at, t_utils::FileInfo::new(folder_path).unwrap().modified);

        // Nothing new: only the metadata that were not completed are read again.
        let again = register_files(album_id, folder_path).unwrap().unwrap();
        assert_eq!((again.count, again.incomplete.len()), (0, 30));
        for id in &first.incomplete {
            AFile::refresh_metadata(*id, true).unwrap();
        }
        FolderScanState::mark_completed(first.folder_id, SCANNER, SCANNER_VERSION).unwrap();
        assert!(register_files(album_id, folder_path).unwrap().unwrap().incomplete.is_empty());

        // One more photo is added; a changed or deleted one is left to the regular sync.
        image::RgbImage::new(99, 20).save(folder.join("new.png")).unwrap();
        assert_eq!(register_files(album_id, folder_path).unwrap().unwrap().count, 1);
        std::fs::remove_file(folder.join("p3.png")).unwrap();
        assert!(register_files(album_id, folder_path).unwrap().is_none());
    }
}
