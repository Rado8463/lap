//! A standalone viewer that is prepared in advance (Settings of the big Lap, "Prepared viewer").
//!
//! Half of the time of opening a photo from Explorer is the creation of the window and its browser. While the big Lap
//! runs, it therefore keeps one hidden viewer process (`Lap.exe --standby`) that has all of that behind it:
//!
//! - `Lap.exe "photo"` asks the big Lap through a named pipe, hands the path over and ends. The big Lap passes it on to
//!   the hidden viewer, which shows itself and becomes an ordinary viewer; soon another one is prepared.
//! - No big Lap, no prepared viewer, no quick answer: `Lap.exe "photo"` opens the photo by itself, as always.
//! - The hidden viewer reads its standard input: a line is a photo to open, the end means that the big Lap is gone (or
//!   the setting was turned off) and it ends as well. So nothing stays behind, not even after a crash.
//!
//! Protocol, one line each: request (JSON) -> process id of the viewer, or "0" and why not -> "go" -> "ok" or "no". The process id lets
//! the asking process, which was just started by the user, pass on the right to come to the foreground.

#![cfg_attr(not(windows), allow(dead_code))] // the named pipe exists only on Windows

use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

pub const ARGUMENT: &str = "--standby";
/// Pause before the next viewer is prepared: the photo that was just opened goes first.
const NEXT_AFTER: Duration = Duration::from_secs(3);
/// The asking process waits this long for the big Lap (normally about a millisecond), then opens the photo itself.
const ANSWER_WITHIN: Duration = Duration::from_millis(400);

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Request {
    pub path: String,
    pub grid: bool,
    /// When it was asked for (ms since 1970): the start-up log counts from there.
    pub started_ms: u64,
}

// ---- The asking process: `Lap.exe "photo"` ------------------------------------------------------

const UNDECIDED: u8 = 0;
const COMMITTED: u8 = 1;
const GIVEN_UP: u8 = 2;

/// The conversation from the side that asks. Ok: the photo is being opened by the prepared viewer; else why not.
fn ask<S: Read + Write>(stream: S, request: &str, decision: &AtomicU8, allow_foreground: impl Fn(u32)) -> Result<(), String> {
    let mut stream = BufReader::new(stream);
    let say = |stream: &mut BufReader<S>, text: &str| {
        stream.get_mut().write_all(format!("{text}\n").as_bytes()).and_then(|_| stream.get_mut().flush()).is_ok()
    };
    let hear = |stream: &mut BufReader<S>| {
        let mut line = String::new();
        stream.read_line(&mut line).ok().map(|_| line.trim().to_string())
    };
    if !say(&mut stream, request) {
        return Err("the request could not be sent".to_string());
    }
    let answer = hear(&mut stream).filter(|line| !line.is_empty()).ok_or("no answer")?;
    let (viewer, reason) = answer.split_once(' ').unwrap_or((answer.as_str(), "none is ready"));
    let Some(viewer) = viewer.parse::<u32>().ok().filter(|pid| *pid != 0) else {
        return Err(reason.to_string());
    };
    allow_foreground(viewer);
    // From here on the photo is opened over there. Not when this process has just decided to open it itself.
    if decision.compare_exchange(UNDECIDED, COMMITTED, Ordering::SeqCst, Ordering::SeqCst).is_err() {
        return Err("too late".to_string());
    }
    if say(&mut stream, "go") && hear(&mut stream).as_deref() == Some("ok") {
        Ok(())
    } else {
        Err("it did not take the photo".to_string())
    }
}

/// `ask` with a time limit: a big Lap that hangs must not keep the photo closed.
fn ask_in_time<S: Read + Write + Send + 'static>(stream: S, request: String, limit: Duration, allow: fn(u32)) -> Result<(), String> {
    use std::sync::{Arc, mpsc};
    let decision = Arc::new(AtomicU8::new(UNDECIDED));
    let (sender, receiver) = mpsc::channel();
    let shared = decision.clone();
    std::thread::spawn(move || {
        let _ = sender.send(ask(stream, &request, &shared, allow));
    });
    let late = || Err("no answer in time".to_string());
    match receiver.recv_timeout(limit) {
        Ok(answer) => answer,
        Err(_) if decision.compare_exchange(UNDECIDED, GIVEN_UP, Ordering::SeqCst, Ordering::SeqCst).is_ok() => late(),
        // The request is on its way to the viewer: a little more patience instead of opening the photo twice.
        Err(_) => receiver.recv_timeout(limit * 3).unwrap_or_else(|_| late()),
    }
}

/// Gives the photo (or folder, archive) to a prepared viewer. Err: open it here (and why, for the start-up log).
#[cfg(windows)]
pub fn hand_over(path: &Path, grid: bool) -> Result<(), String> {
    use windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;
    let pipe = std::fs::OpenOptions::new().read(true).write(true).open(pipe_name()).map_err(|error| match error.raw_os_error() {
        Some(2) => "Lap is not running or the setting is off".to_string(), // no such pipe
        Some(231) => "another photo is just being handed over".to_string(),
        _ => error.to_string(),
    })?;
    let request = Request { path: path.to_string_lossy().to_string(), grid, started_ms: now_ms() };
    let request = serde_json::to_string(&request).map_err(|error| error.to_string())?;
    ask_in_time(pipe, request, ANSWER_WITHIN, |viewer| {
        // SAFETY: a plain system call with a process id.
        let _ = unsafe { AllowSetForegroundWindow(viewer) };
    })
}

#[cfg(not(windows))]
pub fn hand_over(_path: &Path, _grid: bool) -> Result<(), String> {
    Err("only on Windows".to_string())
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// One pipe per Windows user.
fn pipe_name() -> String {
    let user: String = std::env::var("USERNAME").unwrap_or_default().chars().filter(|c| c.is_alphanumeric()).collect();
    format!(r"\\.\pipe\lap-prepared-viewer-{user}")
}

// ---- The big Lap: keeps a viewer ready ----------------------------------------------------------

struct Prepared {
    process: Child,
    input: ChildStdin,
}

struct Host {
    enabled: bool,
    /// This Lap owns the pipe (a second big Lap does not prepare viewers nobody could ask for).
    listening: bool,
    prepared: Option<Prepared>,
}

static HOST: Mutex<Host> = Mutex::new(Host { enabled: false, listening: false, prepared: None });

fn host() -> std::sync::MutexGuard<'static, Host> {
    HOST.lock().unwrap_or_else(|e| e.into_inner())
}

/// The hidden viewer makes this file when it can take a photo.
pub fn ready_file(process_id: u32) -> PathBuf {
    crate::t_standalone::data_dir_of(process_id).join("ready")
}

impl Host {
    /// Starts a hidden viewer unless one is there.
    fn prepare(&mut self) {
        if !self.enabled || !self.listening {
            return;
        }
        if let Some(prepared) = self.prepared.as_mut() {
            if matches!(prepared.process.try_wait(), Ok(None)) {
                return;
            }
            self.prepared = None; // it ended by itself
        }
        let Ok(program) = std::env::current_exe() else { return };
        let mut command = std::process::Command::new(program);
        command
            .arg(ARGUMENT)
            .current_dir(std::env::temp_dir())
            // The browser settings of the big Lap (its cache folder above all) are not for the viewer.
            .env_remove("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS")
            .env_remove("WEBVIEW2_USER_DATA_FOLDER")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        match command.spawn() {
            Ok(mut process) => {
                if let Some(input) = process.stdin.take() {
                    self.prepared = Some(Prepared { process, input });
                }
            }
            Err(error) => eprintln!("Failed to prepare a viewer: {error}"),
        }
    }

    /// Process id of the viewer that can take a photo now, or why there is none.
    fn ready(&mut self) -> Result<u32, String> {
        if !self.enabled {
            return Err("the setting is off".to_string());
        }
        let Some(prepared) = self.prepared.as_mut() else {
            return Err("the next one is not started yet".to_string());
        };
        match prepared.process.try_wait() {
            Ok(None) => {}
            Ok(Some(status)) => return Err(format!("it ended by itself ({status})")),
            Err(error) => return Err(error.to_string()),
        }
        let id = prepared.process.id();
        if ready_file(id).exists() { Ok(id) } else { Err("it is still being prepared".to_string()) }
    }

    /// Passes the request on; the viewer belongs to the user from now on.
    fn give(&mut self, request: &str) -> bool {
        let Some(mut prepared) = self.prepared.take() else { return false };
        prepared.input.write_all(format!("{}\n", request.trim()).as_bytes()).and_then(|_| prepared.input.flush()).is_ok()
    }
}

/// The conversation from the side of the big Lap. True: a viewer was given away.
async fn answer<S: AsyncRead + AsyncWrite + Unpin>(
    stream: S,
    ready: impl FnOnce() -> Result<u32, String>,
    give: impl FnOnce(&str) -> bool,
) -> std::io::Result<bool> {
    let mut stream = tokio::io::BufReader::new(stream);
    let mut request = String::new();
    // Longer than any path.
    (&mut stream).take(256 * 1024).read_line(&mut request).await?;
    let viewer = serde_json::from_str::<Request>(&request).map_err(|_| "the request was not understood".to_string()).and_then(|_| ready());
    let reply = match &viewer {
        Ok(id) => format!("{id}\n"),
        Err(reason) => format!("0 {}\n", reason.replace(['\r', '\n'], " ")),
    };
    stream.write_all(reply.as_bytes()).await?;
    stream.flush().await?;
    let mut given = false;
    if viewer.is_ok() {
        let mut go = String::new();
        (&mut stream).take(16).read_line(&mut go).await?;
        if go.trim() == "go" {
            given = give(&request);
            stream.write_all(if given { b"ok\n" } else { b"no\n" }).await?;
            stream.flush().await?;
        }
    }
    // Until the other side has read the answer and closed: a pipe that is cut off earlier loses it.
    let _ = tokio::time::timeout(Duration::from_millis(500), stream.read(&mut [0u8; 1])).await;
    Ok(given)
}

fn prepare_after(pause: Duration) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(pause).await;
        let _ = tauri::async_runtime::spawn_blocking(|| host().prepare()).await;
    });
}

#[cfg(windows)]
fn listen() -> bool {
    use tokio::net::windows::named_pipe::ServerOptions;
    // Creating it needs the runtime of the caller.
    let Ok(first) = ServerOptions::new().first_pipe_instance(true).create(pipe_name()) else {
        return false;
    };
    tauri::async_runtime::spawn(async move {
        let mut server = Some(first);
        loop {
            // Every conversation gets a new pipe. One that is used again answers the next caller with the "closed" that
            // was left in it by the previous one.
            let pipe = match server.take() {
                Some(pipe) => pipe,
                None => match ServerOptions::new().create(pipe_name()) {
                    Ok(pipe) => pipe,
                    Err(_) => {
                        tokio::time::sleep(Duration::from_millis(200)).await;
                        continue;
                    }
                },
            };
            if pipe.connect().await.is_err() {
                continue;
            }
            // The next caller finds a pipe while this conversation is still ending.
            server = ServerOptions::new().create(pipe_name()).ok();
            let talk = answer(pipe, || host().ready(), |request| host().give(request));
            let _ = tokio::time::timeout(Duration::from_secs(3), talk).await;
            // Does nothing when the viewer is still there.
            prepare_after(NEXT_AFTER);
        }
    });
    true
}

#[cfg(not(windows))]
fn listen() -> bool {
    false
}

/// Setting of the big Lap: keep a prepared viewer or not.
#[tauri::command]
pub async fn set_prepared_viewer(enabled: bool) {
    if crate::t_standalone::is_active() {
        return;
    }
    {
        let mut host = host();
        host.enabled = enabled;
        if !enabled {
            host.prepared = None; // the end of its input ends it
            return;
        }
        if !host.listening {
            host.listening = listen();
        }
    }
    let _ = tauri::async_runtime::spawn_blocking(|| host().prepare()).await;
}

// ---- The prepared viewer: `Lap.exe --standby` ---------------------------------------------------

/// What comes from the big Lap: a request, or None at the end of the input.
fn next_request(input: impl BufRead) -> Option<Request> {
    input.lines().map_while(Result::ok).find_map(|line| serde_json::from_str(&line).ok())
}

/// Waits for the photo on a thread of its own.
pub fn wait_for_photo(app: tauri::AppHandle) {
    std::thread::spawn(move || match next_request(std::io::stdin().lock()) {
        Some(request) => crate::t_standalone::open_in_prepared_viewer(&app, request),
        None => app.exit(0),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU32;

    fn request() -> Request {
        Request { path: r"C:\Fotky\ľúbivá 1.tif".to_string(), grid: false, started_ms: 5 }
    }

    #[cfg(unix)]
    fn talk(ready: Result<u32, String>, accepts: bool, answers: bool) -> (Result<(), String>, Option<String>, u32) {
        static ALLOWED: AtomicU32 = AtomicU32::new(0);
        static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
        let _guard = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        ALLOWED.store(0, Ordering::SeqCst);
        let (client, server) = std::os::unix::net::UnixStream::pair().unwrap();
        let host = std::thread::spawn(move || {
            if !answers {
                std::thread::sleep(Duration::from_millis(400));
                return None;
            }
            server.set_nonblocking(true).unwrap();
            tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(async {
                let mut got = None;
                let server = tokio::net::UnixStream::from_std(server).unwrap();
                let expected = ready.is_ok() && accepts;
                let given = answer(server, || ready, |text| { got = Some(text.to_string()); accepts }).await.unwrap();
                assert_eq!(given, expected);
                got
            })
        });
        let text = serde_json::to_string(&request()).unwrap();
        let opened = ask_in_time(client, text, Duration::from_millis(100), |pid| ALLOWED.store(pid, Ordering::SeqCst));
        (opened, host.join().unwrap(), ALLOWED.load(Ordering::SeqCst))
    }

    #[cfg(unix)]
    #[test]
    fn a_photo_goes_to_the_prepared_viewer_or_is_opened_here() {
        let (opened, got, allowed) = talk(Ok(77), true, true);
        assert_eq!((opened, allowed), (Ok(()), 77));
        // The line that the viewer reads is the request itself.
        assert_eq!(next_request(got.unwrap().as_bytes()), Some(request()));
        // Nothing prepared: the reason comes along.
        assert_eq!(talk(Err("still being prepared".into()), true, true), (Err("still being prepared".into()), None, 0));
        assert!(talk(Ok(77), false, true).0.is_err()); // the viewer has just died
        assert_eq!(talk(Ok(77), true, false), (Err("no answer in time".into()), None, 0)); // the big Lap hangs
    }

    #[test]
    fn the_end_of_the_input_ends_the_prepared_viewer() {
        assert_eq!(next_request(&b""[..]), None);
        assert_eq!(next_request(&b"nonsense\n"[..]), None);
    }
}
