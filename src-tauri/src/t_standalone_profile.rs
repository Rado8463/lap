//! Kept WebView2 profiles of the standalone viewer.
//!
//! Every viewer used to get a brand-new profile, so WebView2 went through its first-run set-up at each start.
//! Now a few profiles stay in the temporary folder. One viewer process owns one profile (a locked file says so),
//! because two viewers must not see each other's browser storage. The viewer relies on starting clean: storage and
//! cache of the previous viewer are moved away before the browser starts (file ids begin at 1 in every viewer, so a
//! kept cache would even show thumbnails of other photos). Compiled scripts and shaders are what stays.
#![cfg_attr(not(windows), allow(dead_code))] // WebView2 exists only on Windows

use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// More viewers than this at the same time: the others get a throw-away profile, as before.
const PROFILES: usize = 4;
const PROFILE_PREFIX: &str = "lap-standalone-profile-";
const LOCK_FILE: &str = "in-use.lock";
/// Exists from the choice of the profile until the frontend runs. Found at the next start = that viewer never got
/// that far, perhaps because of a damaged profile: it is thrown away.
const STARTING_FILE: &str = "starting";
/// Folder that WebView2 makes inside the user data folder.
const BROWSER_DIR: &str = "EBWebView";
/// The browser keeps this file open while it runs and Windows deletes it with the last handle.
const BROWSER_LOCK: &str = "lockfile";
/// What must not pass from one viewer to the next one (inside `EBWebView\Default`).
const FORGET: &[&str] = &["Local Storage", "Session Storage", "IndexedDB", "Service Worker", "Cache"];

struct Profile {
    dir: PathBuf,
    /// Locked while this process lives (the system releases it in any case).
    _lock: File,
}

static PROFILE: OnceLock<Profile> = OnceLock::new();

/// Takes a free profile below `base`, made ready for a clean start. `trash` is a folder on the same drive for what the
/// previous viewer left there. The text says for the start-up log what was found.
fn take(base: &Path, trash: &Path) -> Option<(Profile, String)> {
    for number in 1..=PROFILES {
        let dir = base.join(format!("{PROFILE_PREFIX}{number}"));
        if fs::create_dir_all(&dir).is_err() {
            continue;
        }
        let Ok(lock) = OpenOptions::new().create(true).truncate(false).write(true).open(dir.join(LOCK_FILE)) else {
            continue;
        };
        if lock.try_lock().is_err() {
            continue; // another viewer
        }
        let browser = dir.join(BROWSER_DIR);
        // The browser of a viewer closed a moment ago is still finishing: its profile is left alone.
        // (A file that nothing holds open is only a remnant and can be deleted.)
        let browser_lock = browser.join(BROWSER_LOCK);
        if browser_lock.exists() && fs::remove_file(&browser_lock).is_err() {
            continue;
        }
        let starting = dir.join(STARTING_FILE);
        let mut state = if browser.is_dir() { "kept" } else { "new" };
        if browser.is_dir() && (starting.exists() || !forget(&browser, trash)) {
            if !move_away(&browser, &trash.join(BROWSER_DIR)) {
                continue;
            }
            state = "renewed";
        }
        if fs::write(&starting, "").is_err() {
            continue;
        }
        return Some((Profile { dir, _lock: lock }, format!("profile {number}, {state}")));
    }
    None
}

fn move_away(from: &Path, to: &Path) -> bool {
    to.parent().is_some_and(|parent| fs::create_dir_all(parent).is_ok()) && fs::rename(from, to).is_ok()
}

/// Moves the storage of the previous viewer away; false when something could not be moved.
fn forget(browser: &Path, trash: &Path) -> bool {
    let default = browser.join("Default");
    FORGET.iter().all(|name| {
        let from = default.join(name);
        !from.exists() || move_away(&from, &trash.join(name))
    })
}

/// The user data folder for this viewer, and a note for the log. None: use a throw-away one.
pub fn acquire(trash: &Path) -> Option<(PathBuf, String)> {
    let (profile, state) = take(&std::env::temp_dir(), trash)?;
    let dir = profile.dir.clone();
    PROFILE.set(profile).ok()?;
    // Moving was instant, deleting (up to hundreds of MB of cache) waits until the photo is on screen.
    let trash = trash.to_path_buf();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(4));
        let _ = fs::remove_dir_all(trash);
    });
    Some((dir, state))
}

/// The frontend runs: the profile is good.
pub fn started() {
    if let Some(profile) = PROFILE.get() {
        let _ = fs::remove_file(profile.dir.join(STARTING_FILE));
    }
}

/// Command (cmd.exe) for the clean-up after this process: deletes the browser cache of the profile unless a new viewer
/// uses it by then.
pub fn cleanup_command() -> Option<String> {
    let browser = PROFILE.get()?.dir.join(BROWSER_DIR);
    Some(format!(
        "(if not exist \"{}\" rmdir /s /q \"{}\")",
        browser.join(BROWSER_LOCK).display(),
        browser.join("Default").join("Cache").display()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kept_profile_starts_clean_and_belongs_to_one_viewer() {
        let base = std::env::temp_dir().join(format!("lap-profile-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let trash = |n: u32| base.join(format!("trash-{n}"));

        let (first, state) = take(&base, &trash(1)).unwrap();
        assert_eq!(state, "profile 1, new");
        let default = first.dir.join(BROWSER_DIR).join("Default");
        for name in ["Local Storage", "Cache", "Code Cache"] {
            fs::create_dir_all(default.join(name)).unwrap();
            fs::write(default.join(name).join("data"), "x").unwrap();
        }
        // A second viewer at the same time gets another profile.
        let (second, state) = take(&base, &trash(2)).unwrap();
        assert_eq!(state, "profile 2, new");
        assert_ne!(first.dir, second.dir);

        // The next viewer: storage and cache are gone, compiled scripts stay.
        fs::remove_file(first.dir.join(STARTING_FILE)).unwrap();
        let first_dir = first.dir.clone();
        drop(first);
        let (third, state) = take(&base, &trash(3)).unwrap();
        assert_eq!((state.as_str(), &third.dir), ("profile 1, kept", &first_dir));
        assert!(!default.join("Local Storage").exists() && !default.join("Cache").exists());
        assert!(default.join("Code Cache").join("data").exists());
        drop(third);

        // That one never told that it had started: nothing of its profile is used again.
        let (_fourth, state) = take(&base, &trash(4)).unwrap();
        assert_eq!(state, "profile 1, renewed");
        assert!(!first_dir.join(BROWSER_DIR).exists());

        // Four at most.
        let _more = [take(&base, &trash(5)).unwrap(), take(&base, &trash(6)).unwrap()];
        assert!(take(&base, &trash(7)).is_none());
        let _ = fs::remove_dir_all(&base);
    }
}
