//! Standalone viewer: Lap started with an image path (e.g. "Open with" in Windows Explorer).
//!
//! This process never touches the user's real library. It runs on a throw-away app-data folder
//! (empty DB, default config, own caches and WebView profile) and registers the opened file and
//! its folder neighbours there, so the regular Image Viewer works on them unchanged.

use crate::t_common;
use crate::t_config;
use crate::t_sqlite::{AFile, AFolder, Album};
use crate::t_utils;
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

struct Launch {
    data_dir: PathBuf,
    /// Persistent `standalone-settings.json` (in the real app-data folder, not in the throw-away one).
    settings_path: Option<PathBuf>,
    /// Prepared in advance and hidden until the big Lap sends a photo (see `t_standby`).
    standby: bool,
}

/// What the viewer shows.
struct Target {
    file: String,
    dir: String,
    /// Started with `--grid`: the thumbnails of the folder are shown first, not a photo.
    grid: bool,
    /// Started with `--grid <archive>`: the archive (read-only) that `standalone_extract` unpacks into `dir`.
    archive: Option<String>,
}

static LAUNCH: OnceLock<Launch> = OnceLock::new();
/// Set at the start, in a prepared viewer when its photo comes.
static TARGET: OnceLock<Target> = OnceLock::new();
/// Content of `standalone-settings.json` read at startup (one tiny file read, no extra IPC).
static SAVED_SETTINGS: Mutex<Option<String>> = Mutex::new(None);

fn target() -> Result<&'static Target, String> {
    TARGET.get().ok_or_else(|| "Not a standalone viewer".to_string())
}

fn saved_settings() -> Option<String> {
    SAVED_SETTINGS.lock().ok()?.clone()
}

/// The throw-away album and its folders (one per directory of the shown files: an archive has subfolders).
struct FolderCache {
    album_id: i64,
    folders: HashMap<String, i64>,
}
static FOLDERS: Mutex<Option<FolderCache>> = Mutex::new(None);

/// Archives the viewer can open (unpacked by 7-Zip).
const ARCHIVE_EXTS: &[&str] = &["zip", "rar", "7z", "cbz", "cbr", "cb7", "tar"];

fn is_archive_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| ARCHIVE_EXTS.iter().any(|a| a.eq_ignore_ascii_case(e)))
        .unwrap_or(false)
}
/// Start of main(): the common time base of all startup marks (Rust and frontend). In a prepared viewer it moves to the
/// start of the process that brought the photo.
static START: Mutex<Option<Instant>> = Mutex::new(None);

const TEMP_PREFIX: &str = "lap-standalone-";
const SETTINGS_FILE: &str = "standalone-settings.json";
/// Upper bound of the saved settings (a few hundred bytes are normal).
const SETTINGS_MAX_BYTES: usize = 256 * 1024;

/// The data folder of a viewer process.
pub fn data_dir_of(process_id: u32) -> PathBuf {
    std::env::temp_dir().join(format!("{TEMP_PREFIX}{process_id}"))
}

/// What a path stands for; None when the viewer cannot show it.
/// `Lap.exe "photo"` opens the photo; `Lap.exe --grid "folder"` (or `--grid "photo"`) opens the thumbnails of the folder.
fn resolve(path: &Path, grid: bool, data_dir: &Path) -> Option<Target> {
    // `--grid "archive.zip"`: the archive is unpacked into the throw-away folder (see `standalone_extract`).
    if grid && path.is_file() && is_archive_path(path) {
        // The archive stands for "the opened file" until it is unpacked.
        let archive = path.to_string_lossy().to_string();
        let dir = data_dir.join("archive").to_string_lossy().to_string();
        return Some(Target { file: archive.clone(), dir, grid, archive: Some(archive) });
    }
    if path.is_dir() {
        let dir = path.to_string_lossy().to_string();
        // The first photo of the folder (in the order of the thumbnails) stands for "the opened file".
        let file = list_folder_files(&dir).ok()?.into_iter().next()?;
        return Some(Target { file, dir, grid, archive: None });
    }
    let file = path.to_string_lossy().to_string();
    t_utils::get_file_type(&file)?;
    let dir = path.parent()?.to_string_lossy().to_string();
    Some(Target { file, dir, grid, archive: None })
}

/// Call first thing in main(): detects the launch argument and redirects all app data.
pub fn init_from_args() {
    set_start(Instant::now());
    let data_dir = data_dir_of(std::process::id());
    let standby = std::env::args_os().skip(1).any(|a| a == crate::t_standby::ARGUMENT);
    let mut not_handed_over = String::new();
    let target = if standby {
        None
    } else {
        // A folder without `--grid` stays a normal start of Lap.
        let grid = std::env::args_os().skip(1).any(|a| a == "--grid");
        let Some(arg) = std::env::args_os().skip(1).find_map(|a| {
            let path = PathBuf::from(a);
            (path.is_file() || (grid && path.is_dir())).then_some(path)
        }) else {
            return;
        };
        let Ok(canonical) = arg.canonicalize() else { return };
        let canonical = strip_verbatim(&canonical);
        let Some(target) = resolve(&canonical, grid, &data_dir) else { return };
        // A viewer that waits with everything prepared opens it much sooner.
        match crate::t_standby::hand_over(&canonical, grid) {
            Ok(()) => std::process::exit(0),
            Err(reason) => not_handed_over = reason,
        }
        Some(target)
    };

    // Must be resolved before the data folder is redirected to the throw-away one.
    let settings_path = t_config::get_app_data_dir().ok().map(|d| d.join(SETTINGS_FILE));
    cleanup_stale_dirs();
    if std::fs::create_dir_all(&data_dir).is_err() {
        if standby {
            std::process::exit(1);
        }
        return;
    }
    // (The number of a process may have belonged to an earlier viewer.)
    let _ = std::fs::remove_file(crate::t_standby::ready_file(std::process::id()));
    t_config::set_data_dir_override(data_dir.clone());
    // Own WebView2 profile: the viewer must not share (and overwrite) the settings in the
    // browser storage of a running Lap. (A profile kept between the starts was tried: it saved only about 20 ms.)
    #[cfg(target_os = "windows")]
    // SAFETY: runs at the very start of main(); nothing else reads or writes the environment yet.
    unsafe {
        std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", data_dir.join("webview"));
    }
    let _ = LAUNCH.set(Launch { data_dir, settings_path, standby });
    load_saved_settings();
    if let Some(target) = target {
        let _ = TARGET.set(target);
    }
    // New log for every launch (read it after closing the viewer).
    let _ = std::fs::write(log_path(), "");
    if let Some(age) = process_age_ms() {
        mark(&format!("rust: (process was created {age:.0} ms before main() started - not counted in the times below)"));
    }
    if !not_handed_over.is_empty() {
        mark(&format!("rust: no prepared viewer: {not_handed_over}"));
    }
    mark("rust: args parsed, temp profile created");
    // The list of thumbnails is what this process is for: three quarters of the processor may work on it
    // (the default of 8 leaves half of a 16-thread one idle).
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(8);
    crate::t_sqlite::set_thumb_generation_limit((threads * 3 / 4).clamp(8, 16));
    start_early_work();
}

fn load_saved_settings() {
    let Some(path) = LAUNCH.get().and_then(|launch| launch.settings_path.as_ref()) else { return };
    let Ok(text) = std::fs::read_to_string(path) else { return };
    // The colour behind transparent pictures: the early decode needs it before the frontend can send it.
    let color = serde_json::from_str::<serde_json::Value>(&text).ok().and_then(|saved| {
        let hex = saved["transparencyColor"].as_str()?.strip_prefix('#')?;
        (hex.len() == 6).then(|| u32::from_str_radix(hex, 16).ok()).flatten()
    });
    if let Some(color) = color {
        crate::t_image::set_png_alpha_background(color);
    }
    if let Ok(mut saved) = SAVED_SETTINGS.lock() {
        *saved = Some(text);
    }
}

/// A big PNG/TIFF takes 0.7 - 3 s to decode: that starts before the frontend asks for it.
fn start_early_work() {
    let Some(target) = TARGET.get().filter(|t| !t.grid) else { return };
    std::thread::spawn(move || {
        if crate::t_image::prewarm_decode(&target.file) {
            mark("rust: early decode finished");
        }
        prewarm_fit(&target.file);
    });
}

/// True in a viewer that was prepared in advance (also after it got its photo).
pub fn is_prepared() -> bool {
    LAUNCH.get().is_some_and(|launch| launch.standby)
}

/// The frontend of a prepared viewer has nothing more to do without a photo.
#[tauri::command(async)]
pub fn standalone_ready() {
    mark("rust: ready for a photo");
    let _ = std::fs::write(crate::t_standby::ready_file(std::process::id()), "");
}

/// Lays the hidden window of a prepared viewer over the primary screen, so that little changes when it becomes full
/// screen. (Moving and resizing do not activate a window, full screen does.)
pub fn cover_screen(app: &tauri::AppHandle) {
    use tauri::Manager;
    let (Some(window), Ok(Some(monitor))) = (app.get_webview_window("main"), app.primary_monitor()) else { return };
    if window.outer_position().ok() != Some(*monitor.position()) {
        let _ = window.set_position(*monitor.position());
    }
    if window.inner_size().ok() != Some(*monitor.size()) {
        let _ = window.set_size(*monitor.size());
    }
}

/// A photo has come from the big Lap: the hidden viewer becomes an ordinary one.
pub fn open_in_prepared_viewer(app: &tauri::AppHandle, request: crate::t_standby::Request) {
    use tauri::{Emitter, Manager};
    let Some(launch) = LAUNCH.get() else { return };
    let since_start = std::time::Duration::from_millis(crate::t_standby::now_ms().saturating_sub(request.started_ms).min(10_000));
    set_start(Instant::now().checked_sub(since_start).unwrap_or_else(Instant::now));
    let Some(target) = resolve(Path::new(&request.path), request.grid, &launch.data_dir) else {
        app.exit(0); // the file disappeared a moment ago
        return;
    };
    // Other viewers may have changed them since this one was prepared.
    load_saved_settings();
    let _ = TARGET.set(target);
    let _ = std::fs::write(log_path(), "");
    mark("rust: photo handed over to a prepared viewer");
    start_early_work();

    // First the photo, then the window: the operations with the window keep its thread busy, and the message for the
    // page would wait behind them.
    let file_id = TARGET
        .get()
        .filter(|t| !t.grid)
        .and_then(|t| standalone_register(app.clone(), t.file.clone()).ok())
        .unwrap_or(0);
    let _ = app.emit("standalone-activate", boot(file_id));
    mark("rust: photo sent to the page");

    if let Some(window) = app.get_webview_window("main") {
        // The screen may have changed since the window was made (monitor off and on).
        cover_screen(app);
        let _ = window.set_fullscreen(true);
        let _ = window.show();
        let _ = window.set_focus();
        mark("rust: window shown");
    }
}

/// Size of the primary screen in real pixels, before there is any window (and whatever the display scaling is).
#[cfg(windows)]
fn primary_screen() -> Option<(u32, u32)> {
    use windows::Win32::Graphics::Gdi::{DEVMODEW, ENUM_CURRENT_SETTINGS, EnumDisplaySettingsW};
    let mut mode = DEVMODEW { dmSize: std::mem::size_of::<DEVMODEW>() as u16, ..Default::default() };
    // SAFETY: `mode` is a DEVMODEW of the announced size; no device name means the primary screen.
    let ok = unsafe { EnumDisplaySettingsW(windows::core::PCWSTR::null(), ENUM_CURRENT_SETTINGS, &mut mode) };
    (ok.as_bool() && mode.dmPelsWidth > 0 && mode.dmPelsHeight > 0).then_some((mode.dmPelsWidth, mode.dmPelsHeight))
}

#[cfg(not(windows))]
fn primary_screen() -> Option<(u32, u32)> {
    None
}

/// Pictures from this size on are shown as a screen-sized preview (`HYBRID_MIN_PIXELS` in Image.vue).
const FIT_PREVIEW_MIN_PIXELS: u64 = 12_000_000;

fn has_extension(file: &str, extensions: &[&str]) -> bool {
    Path::new(file)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| extensions.iter().any(|x| x.eq_ignore_ascii_case(e)))
}

/// Long side of the preview that the viewer will ask for: the photo fitted into the screen, whichever way it is
/// turned (`hybridFitEdge` in Image.vue; the same steps, so that the rounding agrees).
fn fit_edge(photo: (u32, u32), screen: (u32, u32)) -> u32 {
    let (area_w, area_h) = (screen.0 as f64, screen.1 as f64);
    let edge_for = |a: f64, b: f64| a.max(b) * 1f64.min(area_w / a).min(area_h / b);
    let (w, h) = (photo.0 as f64, photo.1 as f64);
    (edge_for(w, h).max(edge_for(h, w)).round() as u32).clamp(512, 8192)
}

/// Makes the screen-sized preview of a big photo right from the process start, with the size and the options the
/// viewer asks for later (it then gets it from the cache, or waits only for the rest of the work).
fn prewarm_fit(file: &str) {
    let saved: serde_json::Value =
        saved_settings().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default();
    let shown_as_preview = has_extension(file, &["jpg", "jpeg", "jpe", "png", "bmp", "tif", "tiff", "psd", "psb"]);
    if !shown_as_preview || saved["hybridPreview"].as_bool() == Some(false) {
        return;
    }
    let Some(screen) = primary_screen() else { return };
    let Ok(photo) = crate::t_image::get_image_dimensions(file) else { return };
    if photo.0 as u64 * (photo.1 as u64) < FIT_PREVIEW_MIN_PIXELS {
        return;
    }
    let edge = fit_edge(photo, screen);
    let opts = crate::t_image::FitOpts {
        sharp: saved["hybridSharpness"].as_f64().unwrap_or(40.0).clamp(0.0, 100.0) as u32,
        filter: saved["hybridFilter"].as_f64().unwrap_or(0.0).clamp(0.0, 2.0) as u32,
        disk: true,
        hq: false,
        exact: false,
    };
    mark(&format!("rust: preview warm-up started ({edge} px)"));
    let produced = crate::t_image::prewarm_fit_preview(file, edge, opts);
    mark(&format!("rust: preview warm-up finished (produced: {produced})"));
}

/// Time between the creation of this process and now (loader, DLLs, antivirus scan of the exe).
#[cfg(windows)]
fn process_age_ms() -> Option<f64> {
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;
    use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
    let mut created = FILETIME::default();
    let mut exited = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    unsafe {
        GetProcessTimes(GetCurrentProcess(), &mut created, &mut exited, &mut kernel, &mut user).ok()?;
        let now = GetSystemTimeAsFileTime();
        let to_u64 = |t: FILETIME| ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64;
        // FILETIME counts 100 ns steps.
        Some(to_u64(now).saturating_sub(to_u64(created)) as f64 / 10_000.0)
    }
}

#[cfg(not(windows))]
fn process_age_ms() -> Option<f64> {
    None
}

/// `%TEMP%\lap-standalone-startup.log`: one line per startup stage, in ms since main() started.
/// A viewer that is only being prepared writes to `lap-standalone-standby.log`: the other one belongs to an opened photo.
fn log_path() -> PathBuf {
    let waiting = is_prepared() && TARGET.get().is_none();
    std::env::temp_dir().join(if waiting { "lap-standalone-standby.log" } else { "lap-standalone-startup.log" })
}

fn set_start(start: Instant) {
    if let Ok(mut value) = START.lock() {
        *value = Some(start);
    }
}

/// Startup timestamp (standalone viewer only): printed and appended to the log file.
pub fn mark(stage: &str) {
    mark_earlier(stage, 0);
}

/// The same for something that happened `ago_ms` ago.
fn mark_earlier(stage: &str, ago_ms: u64) {
    if !is_active() || MARKS_OFF.with(|off| off.get()) {
        return;
    }
    let ms = START.lock().ok().and_then(|start| *start).map(|t| t.elapsed().as_secs_f64() * 1000.0 - ago_ms as f64).unwrap_or(0.0);
    let line = format!("{ms:8.1} ms  {stage}");
    println!("[standalone] {line}");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(log_path()) {
        let _ = writeln!(f, "{line}");
    }
}

thread_local! {
    static MARKS_OFF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Run `f` without startup marks on this thread: every mark opens the log file, too much for a whole folder of files.
pub(crate) fn without_marks<T>(f: impl FnOnce() -> T) -> T {
    let previous = MARKS_OFF.with(|off| off.replace(true));
    let result = f();
    MARKS_OFF.with(|off| off.set(previous));
    result
}

/// The frontend reports its own startup stages here, so they share the Rust time base.
#[tauri::command]
pub fn standalone_mark(stage: String, at: Option<u64>) {
    // `at`: the clock of the page when it happened; the message itself waits while the window is busy.
    let ago = at.map_or(0, |at| crate::t_standby::now_ms().saturating_sub(at)).min(10_000);
    mark_earlier(&format!("js:   {stage}"), ago);
}

pub fn is_active() -> bool {
    LAUNCH.get().is_some()
}

/// While true, closing the viewer window does not quit: the frontend is told (event `standalone-close-to-grid`)
/// and shows the thumbnails instead. The frontend sets it when a photo is shown after the thumbnails were visited.
static CLOSE_TO_GRID: AtomicBool = AtomicBool::new(false);

#[tauri::command]
pub fn standalone_set_close_to_grid(enabled: bool) {
    CLOSE_TO_GRID.store(enabled, Ordering::SeqCst);
}

/// Called when the main window is asked to close: true when the close was turned into "show the thumbnails".
pub fn intercept_close<R: tauri::Runtime>(window: &tauri::Window<R>) -> bool {
    if !CLOSE_TO_GRID.load(Ordering::SeqCst) {
        return false;
    }
    use tauri::Emitter;
    let _ = window.emit("standalone-close-to-grid", ());
    true
}

/// Remove the throw-away folder on exit. While this process runs, the folder is not free: the WebView2 profile and
/// the database are in use, so it is not deleted here (that also kept the closing viewer visible for a second or two).
/// On Windows a hidden helper deletes it after this process is gone (three tries, a few seconds apart); the call returns at once.
pub fn cleanup() {
    let Some(launch) = LAUNCH.get() else { return };
    let dir = &launch.data_dir;
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let d = dir.to_string_lossy();
        let script = format!(
            "/C ping -n 3 127.0.0.1 >nul & rmdir /s /q \"{d}\" & ping -n 8 127.0.0.1 >nul & rmdir /s /q \"{d}\" & ping -n 20 127.0.0.1 >nul & rmdir /s /q \"{d}\""
        );
        let _ = std::process::Command::new("cmd")
            .raw_arg(script)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            // Only CREATE_NO_WINDOW: with DETACHED_PROCESS too, cmd had no console and its `ping` opened a visible one.
            .creation_flags(0x0800_0000)
            .spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// Is a process with this id running?
#[cfg(windows)]
fn process_alive(pid: u32) -> bool {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    unsafe {
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return false };
        let mut code = 0u32;
        let alive = GetExitCodeProcess(handle, &mut code).is_ok() && code == 259; // STILL_ACTIVE
        let _ = CloseHandle(handle);
        alive
    }
}

#[cfg(not(windows))]
fn process_alive(pid: u32) -> bool {
    unsafe { libc::kill(pid as libc::pid_t, 0) == 0 }
}

/// Folders left behind by a viewer that did not clean up (crash, killed process) are removed on the next start:
/// the process number in the folder name tells whether that viewer is still running.
fn cleanup_stale_dirs() {
    let Ok(entries) = std::fs::read_dir(std::env::temp_dir()) else { return };
    let own = std::process::id();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let Some(pid) = name.strip_prefix(TEMP_PREFIX).and_then(|rest| rest.parse::<u32>().ok()) else {
            continue;
        };
        if pid == own || process_alive(pid) {
            continue;
        }
        let _ = std::fs::remove_dir_all(entry.path());
    }
}

/// `\\?\C:\x` -> `C:\x` (canonicalize returns verbatim paths on Windows).
fn strip_verbatim(path: &Path) -> PathBuf {
    let s = path.to_string_lossy();
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{rest}"));
    }
    if let Some(rest) = s.strip_prefix(r"\\?\") {
        return PathBuf::from(rest);
    }
    path.to_path_buf()
}

#[derive(Serialize)]
pub struct StandaloneFiles {
    pub files: Vec<String>,
    pub index: usize,
    /// Folder the files lie in (the unpacked archive): the grid names the subfolders relative to it.
    pub root: String,
}

/// Natural, case-insensitive ordering ("img2" before "img10").
fn natural_key(name: &str) -> Vec<(bool, String, u64)> {
    let mut out = Vec::new();
    let lower = name.to_lowercase();
    let mut chars = lower.chars().peekable();
    while let Some(&c) = chars.peek() {
        let digit = c.is_ascii_digit();
        let mut run = String::new();
        while let Some(&c) = chars.peek() {
            if c.is_ascii_digit() != digit {
                break;
            }
            run.push(c);
            chars.next();
        }
        if digit {
            out.push((true, String::new(), run.parse::<u64>().unwrap_or(u64::MAX)));
        } else {
            out.push((false, run, 0));
        }
    }
    out
}

/// Present only when this process was started with a file to show.
#[tauri::command]
pub fn get_standalone_launch() -> Option<String> {
    TARGET.get().map(|t| t.file.clone())
}

#[derive(Serialize, Clone)]
pub struct StandaloneBoot {
    /// Empty in a prepared viewer that still waits: the same data come later with the event `standalone-activate`.
    pub file: String,
    /// The photo is registered already (0: not yet).
    pub file_id: i64,
    /// Started with `--grid`: show the thumbnails of the folder first.
    pub grid: bool,
    /// The archive that is opened (read-only); it is unpacked by `standalone_extract` before the listing.
    pub archive: Option<String>,
    /// JSON text of the saved settings (None on the first launch or when the file is unreadable).
    pub settings: Option<String>,
    /// What the frontend needs to load the photo before it is registered (see `preloadLaunchFile`).
    pub file_type: i64,
    pub modified_at: i64,
    pub width: u32,
    pub height: u32,
}

/// Startup request of the frontend: the opened file and the saved settings in one round trip.
/// None when this process is not a standalone viewer.
#[tauri::command]
pub fn standalone_boot() -> Option<StandaloneBoot> {
    is_active().then(|| boot(0))
}

fn boot(file_id: i64) -> StandaloneBoot {
    let mut boot = StandaloneBoot {
        file: String::new(),
        file_id,
        grid: false,
        archive: None,
        settings: saved_settings(),
        file_type: 0,
        modified_at: 0,
        width: 0,
        height: 0,
    };
    let Some(target) = TARGET.get() else { return boot };
    boot.file = target.file.clone();
    boot.grid = target.grid;
    boot.archive = target.archive.clone();
    boot.file_type = t_utils::get_file_type(&target.file).unwrap_or(0);
    if !target.grid && target.archive.is_none() {
        boot.modified_at = t_utils::FileInfo::new(&target.file).ok().and_then(|info| info.modified).unwrap_or(0);
        // The dimensions decide between the original and a preview; the other formats always use a preview.
        const SIZE_MATTERS: &[&str] = &["jpg", "jpeg", "jpe", "jfif", "png", "bmp", "webp", "gif", "tif", "tiff", "psd", "psb"];
        if has_extension(&target.file, SIZE_MATTERS) {
            (boot.width, boot.height) = crate::t_image::get_image_dimensions(&target.file).unwrap_or((0, 0));
        }
    }
    boot
}

/// Save the chosen settings (called a moment after a change, never on the startup path).
// `async`: the command runs on a worker thread, so the file write never blocks the window.
#[tauri::command(async)]
pub fn standalone_save_settings(json: String) -> Result<(), String> {
    let launch = LAUNCH.get().ok_or("Not a standalone viewer")?;
    let path = launch.settings_path.as_ref().ok_or("No settings folder")?;
    if json.len() > SETTINGS_MAX_BYTES {
        return Err("Settings are too large".to_string());
    }
    serde_json::from_str::<serde_json::Value>(&json).map_err(|e| e.to_string())?;
    t_config::write_atomic(path, &json)
}

/// Supported files of a folder (no subfolders) in natural order of the names.
fn list_folder_files(dir: &str) -> Result<Vec<String>, String> {
    let mut files: Vec<String> = std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
        .map(|e| e.path().to_string_lossy().to_string())
        .filter(|p| t_utils::get_file_type(p).is_some())
        .collect();
    files.sort_by_cached_key(|p| {
        natural_key(
            &Path::new(p)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
        )
    });
    Ok(files)
}

/// Supported files of a folder and all its subfolders, ordered folder by folder (natural order of the names).
fn list_tree_files(root: &str) -> Vec<String> {
    let root_path = Path::new(root);
    let mut files: Vec<String> = walkdir::WalkDir::new(root_path)
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
        .map(|e| e.path().to_string_lossy().to_string())
        .filter(|p| t_utils::get_file_type(p).is_some())
        .collect();
    files.sort_by_cached_key(|p| {
        let path = Path::new(p);
        let parent = path
            .parent()
            .and_then(|d| d.strip_prefix(root_path).ok())
            .map(|d| d.to_string_lossy().to_string())
            .unwrap_or_default();
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        (natural_key(&parent), natural_key(&name))
    });
    files
}

/// 7-Zip (it opens zip, rar, 7z, tar ...): next to Lap.exe, in Program Files, or on the PATH.
fn find_seven_zip() -> Option<PathBuf> {
    let names: &[&str] = if cfg!(windows) { &["7z.exe"] } else { &["7zz", "7z", "7za"] };
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())) {
        dirs.push(dir);
    }
    for var in ["ProgramFiles", "ProgramW6432", "ProgramFiles(x86)"] {
        if let Some(base) = std::env::var_os(var) {
            dirs.push(PathBuf::from(base).join("7-Zip"));
        }
    }
    if let Some(paths) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&paths));
    }
    dirs.iter()
        .flat_map(|d| names.iter().map(move |n| d.join(n)))
        .find(|p| p.is_file())
}

/// Unpacks the opened archive (only photos and videos) into the throw-away folder with 7-Zip and returns how many
/// supported files there are. While it runs, the number of unpacked files is sent as `standalone-extract-progress`.
/// The archive itself is never changed: the viewer works on the unpacked copies, which are deleted on exit.
// `async`: runs on a worker thread, the window stays responsive while a big archive is unpacked.
#[tauri::command(async)]
pub fn standalone_extract(app_handle: tauri::AppHandle) -> Result<usize, String> {
    use tauri::Emitter;
    let launch = LAUNCH.get().ok_or("Not a standalone viewer")?;
    let target = target()?;
    let archive = target.archive.as_ref().ok_or("Not an archive launch")?;
    let seven = find_seven_zip().ok_or("7-Zip was not found. Install 7-Zip to open archives.")?;
    let out = Path::new(&target.dir);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;

    // Only the file types the viewer shows are unpacked (no documents, no archives inside archives ...).
    let mut patterns = String::new();
    for ext in t_common::NORMAL_IMGS
        .iter()
        .chain(t_common::FFMPEG_BACKED_IMGS)
        .chain(t_common::AFFINITY_IMGS)
        .chain(t_common::RAW_IMGS)
        .chain(t_common::VIDEOS)
    {
        patterns.push_str(&format!("*.{ext}\n"));
    }
    let include_path = launch.data_dir.join("archive-include.txt");
    let error_path = launch.data_dir.join("archive-error.txt");
    std::fs::write(&include_path, patterns).map_err(|e| e.to_string())?;
    let error_file = std::fs::File::create(&error_path).map_err(|e| e.to_string())?;

    let mut cmd = std::process::Command::new(&seven);
    cmd.arg("x")
        .arg("-y") // answer yes to everything: nothing may wait for input
        .arg("-aoa") // overwrite duplicates
        .arg("-bd") // no progress bar
        .arg("-bso0") // no normal output (only errors, written to a file)
        .arg(format!("-o{}", out.display()))
        .arg(format!("-ir@{}", include_path.display()))
        .arg(archive)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::from(error_file));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    mark("rust: archive: 7-Zip started");
    let mut child = cmd.spawn().map_err(|e| format!("Cannot start 7-Zip: {e}"))?;
    let mut last = usize::MAX;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(e) => return Err(e.to_string()),
        }
        let done = walkdir::WalkDir::new(out)
            .into_iter()
            .flatten()
            .filter(|e| e.file_type().is_file())
            .count();
        if done != last {
            last = done;
            let _ = app_handle.emit("standalone-extract-progress", done);
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    };
    mark("rust: archive: 7-Zip finished");

    let count = list_tree_files(&target.dir).len();
    // Exit code 1 is only a warning (e.g. one damaged file): what was unpacked is shown.
    let code = status.code().unwrap_or(-1);
    if count == 0 {
        let message = std::fs::read_to_string(&error_path).unwrap_or_default();
        if message.to_lowercase().contains("password") {
            return Err("The archive is password protected (not supported).".to_string());
        }
        if code > 1 || code < 0 {
            let message: String = message.trim().chars().take(400).collect();
            return Err(format!("The archive could not be unpacked (7-Zip code {code}). {message}"));
        }
        return Err("The archive contains no photos or videos.".to_string());
    }
    Ok(count)
}

/// Supported files of the opened file's folder (no subfolders) and the opened file's position.
// `async`: the command runs on a worker thread, so reading a big folder does not block the window.
#[tauri::command(async)]
pub fn standalone_list() -> Result<StandaloneFiles, String> {
    let target = target()?;
    if target.archive.is_some() {
        // All photos of the unpacked archive, folder by folder.
        let files = list_tree_files(&target.dir);
        return Ok(StandaloneFiles { files, index: 0, root: target.dir.clone() });
    }
    let mut files = list_folder_files(&target.dir)?;
    let opened = target.file.to_lowercase();
    let index = files
        .iter()
        .position(|p| p.to_lowercase() == opened)
        .unwrap_or_else(|| {
            files.insert(0, target.file.clone());
            0
        });
    Ok(StandaloneFiles { files, index, root: target.dir.clone() })
}

/// The throw-away album (rooted at the opened folder) and the folder row of `dir` (created once, on first use).
/// An unpacked archive has subfolders: every directory of the shown files gets its own folder row,
/// because a file's path in the database is its folder's path plus its name.
fn ensure_folder_id(app_handle: &tauri::AppHandle, target: &Target, dir: &str) -> Result<i64, String> {
    let mut guard = FOLDERS.lock().map_err(|_| "Standalone lock poisoned".to_string())?;
    if let Some(id) = guard.as_ref().and_then(|c| c.folders.get(dir).copied()) {
        return Ok(id);
    }
    // Retried: one failed attempt (e.g. a transient database error) used to leave the
    // album behind, so every later attempt failed too and the viewer stayed black.
    let mut last_error = String::new();
    let mut found = None;
    for attempt in 0..4 {
        if attempt > 0 {
            std::thread::sleep(std::time::Duration::from_millis(40));
        }
        let result = (|| -> Result<(i64, i64), String> {
            let album_id = match guard.as_ref() {
                Some(cache) => cache.album_id,
                None => {
                    t_utils::authorize_directory_scope(app_handle, &target.dir)?;
                    mark("rust: register: folder scope authorized");
                    let album = match Album::fetch(&target.dir) {
                        Ok(Some(existing)) => existing,
                        _ => Album::add_album_to_db(&target.dir)?,
                    };
                    album.id.ok_or("New album has no id")?
                }
            };
            let folder = AFolder::add_to_db(album_id, dir)?;
            let folder_id = folder.id.ok_or_else(|| "New folder has no id".to_string())?;
            Ok((album_id, folder_id))
        })();
        match result {
            Ok(ids) => {
                found = Some(ids);
                break;
            }
            Err(e) => {
                mark(&format!("rust: register: folder setup failed (attempt {}): {e}", attempt + 1));
                last_error = e;
            }
        }
    }
    let (album_id, folder_id) = found.ok_or(last_error)?;
    guard
        .get_or_insert_with(|| FolderCache { album_id, folders: HashMap::new() })
        .folders
        .insert(dir.to_string(), folder_id);
    mark("rust: register: album and folder added");
    Ok(folder_id)
}

/// Directory of a file path (the folder row the file belongs to).
fn parent_dir_of(file_path: &str, fallback: &str) -> String {
    Path::new(file_path)
        .parent()
        .map(|d| d.to_string_lossy().to_string())
        .filter(|d| !d.is_empty())
        .unwrap_or_else(|| fallback.to_string())
}

/// Register one file in the throw-away DB (on demand, so a big folder is not indexed at once)
/// and return its id for the regular viewer commands. The slow deep metadata read (a 40 MB PNG
/// took ~0.7 s) is left out here: the viewer calls `standalone_complete` for the shown file.
#[tauri::command(async)]
pub fn standalone_register(app_handle: tauri::AppHandle, file_path: String) -> Result<i64, String> {
    let target = target()?;
    let file_type = t_utils::get_file_type(&file_path)
        .ok_or_else(|| format!("Unsupported file type: {file_path}"))?;

    let folder_id = ensure_folder_id(&app_handle, target, &parent_dir_of(&file_path, &target.dir))?;

    let now = chrono::Utc::now().timestamp_millis();
    let (file, _) = crate::t_sqlite::with_lite_register(|| AFile::add_to_db(folder_id, &file_path, file_type, now)).map_err(|e| {
        mark(&format!("rust: register: file add failed: {e}"));
        e
    })?;
    mark("rust: register: file added");
    file.id.ok_or_else(|| "Registered file has no id".to_string())
}

#[derive(Serialize)]
pub struct StandaloneGridItem {
    pub id: i64,
    pub file_path: String,
    pub name: String,
    pub file_type: i64,
    pub modified_at: i64,
    pub size: i64,
    /// Dimensions as the viewer shows them (already turned by the EXIF orientation); the justified grid needs them.
    pub width: u32,
    pub height: u32,
    pub rotate: i32,
}

/// Register the given files (a part of the thumbnail grid of the opened folder) and return what the grid shows.
/// Same lite registration as `standalone_register` (no deep metadata), several files at a time; files that fail are left out.
#[tauri::command(async)]
pub fn standalone_register_many(app_handle: tauri::AppHandle, file_paths: Vec<String>) -> Result<Vec<StandaloneGridItem>, String> {
    let target = target()?;
    let now = chrono::Utc::now().timestamp_millis();
    let mut files = Vec::with_capacity(file_paths.len());
    for path in file_paths {
        let Some(file_type) = t_utils::get_file_type(&path) else { continue };
        let Ok(folder_id) = ensure_folder_id(&app_handle, target, &parent_dir_of(&path, &target.dir)) else { continue };
        files.push((folder_id, path, file_type));
    }
    let registered = AFile::add_many_lite(&files, now);
    let mut items = Vec::with_capacity(files.len());
    for ((_, path, file_type), file) in files.into_iter().zip(registered) {
        let Some(file) = file else { continue };
        let Some(id) = file.id else { continue };
        let name = Path::new(&path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| path.clone());
        items.push(StandaloneGridItem {
            id,
            file_path: path,
            name,
            file_type: file.file_type.unwrap_or(file_type as i64),
            modified_at: file.modified_at.unwrap_or(0),
            size: file.size,
            width: file.width.unwrap_or(0),
            height: file.height.unwrap_or(0),
            rotate: file.rotate.unwrap_or(0),
        });
    }
    mark(&format!("rust: grid: {} files registered", items.len()));
    Ok(items)
}

/// Reads the deep metadata (EXIF extras, XMP, ICC...) of a file registered by `standalone_register`.
#[tauri::command(async)]
pub fn standalone_complete(file_id: i64) -> Result<(), String> {
    LAUNCH.get().ok_or("Not a standalone viewer")?;
    crate::t_sqlite::AThumb::with_generation_guard(file_id, 0, || AFile::refresh_metadata(file_id, true))?;
    mark("rust: metadata completed");
    Ok(())
}

#[cfg(test)]
mod fit_edge_tests {
    use super::fit_edge;

    #[test]
    fn the_preview_has_the_size_of_the_photo_on_screen() {
        let screen = (3840, 1600);
        assert_eq!(fit_edge((6000, 4000), screen), 2400); // 2400 x 1600
        assert_eq!(fit_edge((4000, 6000), screen), 2400); // the dimensions may be those before the EXIF rotation
        assert_eq!(fit_edge((12000, 2000), screen), 3840); // a panorama is limited by the width
        assert_eq!(fit_edge((3000, 1500), screen), 3000); // never enlarged
    }
}
