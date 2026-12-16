//! External upscaler for small photos.
//!
//! Lap contains no model of its own. The user points it to a program (Real-ESRGAN ncnn Vulkan, a Python
//! script with PyTorch, ...) and a command template; this module runs it on a background job, one job at a
//! time, and keeps the result in a disk cache (JPEG, keyed by file, its modification time and the settings),
//! so the next opening of the same photo is instant.

use once_cell::sync::Lazy;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

const CACHE_FOLDER: &str = "upscale-cache";
const CACHE_MAX_FILES: usize = 300;
const CACHE_MAX_BYTES: u64 = 3 * 1024 * 1024 * 1024;
const MAX_INPUT_PIXELS: u64 = 8_000_000;
const MAX_OUTPUT_EDGE: u32 = 8192;
const JOB_TIMEOUT_SECS: u64 = 600;
const OUTPUT_JPEG_QUALITY: u8 = 95;
/// Results added by the user (made by a program outside of Lap) are stored with this quality.
const CUSTOM_JPEG_QUALITY: u8 = 97;
/// File names of the custom results: `{photo key}-c-{label}-hq.jpg` (kept for good, see `KEPT_SUFFIX`).
const CUSTOM_INFIX: &str = "-c-";
const CUSTOM_ASPECT_TOLERANCE: f64 = 0.02;
/// Results of manual jobs (the better model) are kept for good: the cache limits never remove them.
const KEPT_SUFFIX: &str = "-hq";
/// The HQ results (manual models, custom results) can be stored next to the photos, in this hidden subfolder of
/// the photo's folder (Lap skips dot folders when it scans), named after the photo and the model:
/// `photo.jpg_seedvr2-7b-fp8@4.jpg`, `photo.jpg_custom_SUPIR-v0F#42@3.91.jpg`. They go with the photos into
/// backups and survive a new Windows. The setting chooses where new results go; both places are always read.
const SIDE_FOLDER: &str = ".lap-upscaled";
const SIDE_CUSTOM: &str = "custom_";
/// Settings > Upscaling: new HQ results next to the photos (true) or in the cache folder of Lap (false).
static SIDE_STORAGE: AtomicBool = AtomicBool::new(true);

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct UpscaleSettings {
    /// Executable (or interpreter, e.g. python.exe).
    pub program: String,
    /// Arguments with the placeholders {input} {output} {scale} {model} {model_dir} {gpu}.
    pub args: String,
    pub scale: u32,
    pub model: String,
    pub model_dir: String,
    pub gpu: String,
    /// Keep the program running between photos (needs a script that understands `--server`, see
    /// tools/upscaler/lap_upscale.py), so a photo does not pay for the start and the loading of the model.
    #[serde(default)]
    pub server: bool,
    /// The running program ends after this many minutes without a photo (0 = never).
    #[serde(default)]
    pub idle_minutes: u32,
}

// One job at a time: the GPU is the bottleneck, and parallel jobs only compete for its memory.
static JOB_LOCK: Lazy<tokio::sync::Mutex<()>> = Lazy::new(|| tokio::sync::Mutex::new(()));
// Jobs the user asked for (shortcut, button) that wait for their turn; automatic jobs let them pass.
static MANUAL_WAITING: AtomicUsize = AtomicUsize::new(0);
// The program kept running between photos (see `UpscaleSettings::server`), used under JOB_LOCK.
static SERVER: Lazy<tokio::sync::Mutex<Option<ServerProcess>>> = Lazy::new(|| tokio::sync::Mutex::new(None));
// Cancel flags of the waiting and running jobs, per photo. A waiting job is dropped; a running one finishes
// (its result is cached for the next time).
static JOB_FLAGS: Lazy<Mutex<HashMap<String, Vec<Arc<AtomicBool>>>>> = Lazy::new(|| Mutex::new(HashMap::new()));

fn cache_dir() -> Result<PathBuf, String> {
    crate::t_config::get_app_data_dir().map(|dir| dir.join(CACHE_FOLDER))
}

/// `with_args`: the command line arguments are part of the key (the older cache files were named so).
fn cache_key_with(file_path: &str, settings: &UpscaleSettings, with_args: bool) -> Option<String> {
    let meta = std::fs::metadata(file_path).ok()?;
    let mtime = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos();
    let mut hasher = blake3::Hasher::new();
    hasher.update(file_path.as_bytes());
    hasher.update(&[0]);
    hasher.update(&mtime.to_le_bytes());
    hasher.update(&meta.len().to_le_bytes());
    let args = if with_args { settings.args.as_str() } else { "" };
    for part in [settings.program.as_str(), args, settings.model.as_str(), settings.model_dir.as_str()] {
        hasher.update(&[0]);
        hasher.update(part.as_bytes());
    }
    hasher.update(&[0]);
    hasher.update(&settings.scale.to_le_bytes());
    Some(hasher.finalize().to_hex()[..32].to_string())
}

/// The cache key of a photo and a model. The arguments are not part of it: changing a tuning option (like
/// --sharp) must not hide the results that were made before; a result is deleted from the model menu to make a new one.
fn cache_key(file_path: &str, settings: &UpscaleSettings) -> Option<String> {
    cache_key_with(file_path, settings, false)
}

fn side_storage() -> bool {
    SIDE_STORAGE.load(Ordering::SeqCst)
}

#[tauri::command]
pub fn upscale_set_storage(next_to_photos: bool) {
    SIDE_STORAGE.store(next_to_photos, Ordering::SeqCst);
}

/// Characters a Windows file name cannot hold are replaced.
fn file_name_safe(text: &str) -> String {
    let cleaned: String = text
        .chars()
        .map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '_' } else { c })
        .collect();
    cleaned.trim().trim_end_matches('.').to_string()
}

/// `name` without `prefix`, the case ignored (Windows file names).
fn strip_prefix_ci<'a>(name: &'a str, prefix: &str) -> Option<&'a str> {
    let len = prefix.len();
    if name.len() >= len && name.is_char_boundary(len) && name[..len].to_lowercase() == prefix.to_lowercase() {
        Some(&name[len..])
    } else {
        None
    }
}

fn side_dir(file_path: &str) -> Option<PathBuf> {
    Path::new(file_path).parent().map(|folder| folder.join(SIDE_FOLDER))
}

fn photo_file_name(file_path: &str) -> Option<String> {
    Path::new(file_path).file_name().and_then(|n| n.to_str()).map(|n| n.to_string())
}

/// `photo.jpg_seedvr2-7b-fp8@4.jpg`: the model with its scale (as written in Settings, e.g. `seedvr2-3b@3`).
fn side_model_name(file_path: &str, settings: &UpscaleSettings) -> Option<String> {
    let photo = photo_file_name(file_path)?;
    Some(format!("{photo}_{}@{}.jpg", file_name_safe(settings.model.trim()), settings.scale))
}

fn side_model_path(file_path: &str, settings: &UpscaleSettings) -> Option<PathBuf> {
    Some(side_dir(file_path)?.join(side_model_name(file_path, settings)?))
}

fn side_custom_prefix(file_path: &str) -> Option<String> {
    Some(format!("{}_{SIDE_CUSTOM}", photo_file_name(file_path)?))
}

fn side_custom_path(file_path: &str, label: &str) -> Option<PathBuf> {
    Some(side_dir(file_path)?.join(format!("{}{label}.jpg", side_custom_prefix(file_path)?)))
}

/// Creates the hidden subfolder next to the photo.
fn ensure_side_dir(dir: &Path) -> Result<(), String> {
    if dir.is_dir() {
        return Ok(());
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("folder {}: {e}", dir.display()))?;
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("attrib").arg("+h").arg(dir).creation_flags(0x0800_0000).status();
    }
    Ok(())
}

/// Moves a file, also to another drive (copy, then delete).
fn move_any(from: &Path, to: &Path) -> Result<(), String> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    std::fs::copy(from, to).map_err(|e| format!("copy: {e}"))?;
    if let Err(e) = std::fs::remove_file(from) {
        let _ = std::fs::remove_file(to);
        return Err(format!("remove: {e}"));
    }
    Ok(())
}

/// Moves a result of the cache folder next to the photo (nothing when one is there already: the cache copy is
/// then dropped). Returns the path of the result next to the photo.
fn move_to_side(from: &Path, to: &Path) -> Option<PathBuf> {
    if usable_result(to) {
        let _ = std::fs::remove_file(from);
        return Some(to.to_path_buf());
    }
    ensure_side_dir(to.parent()?).ok()?;
    move_any(from, to).ok().map(|_| to.to_path_buf())
}

/// Names of the files in the hidden subfolders, read once per folder (lower case; Windows names ignore the case).
#[derive(Default)]
struct SideIndex {
    folders: HashMap<PathBuf, std::collections::HashSet<String>>,
}

impl SideIndex {
    fn names(&mut self, file_path: &str) -> Option<&std::collections::HashSet<String>> {
        let dir = side_dir(file_path)?;
        if !self.folders.contains_key(&dir) {
            let names = std::fs::read_dir(&dir)
                .map(|read| read.flatten().map(|e| e.file_name().to_string_lossy().to_lowercase()).collect())
                .unwrap_or_default();
            self.folders.insert(dir.clone(), names);
        }
        self.folders.get(&dir)
    }

    fn has_model(&mut self, file_path: &str, settings: &UpscaleSettings) -> bool {
        let Some(name) = side_model_name(file_path, settings) else { return false };
        self.names(file_path).is_some_and(|names| names.contains(&name.to_lowercase()))
    }

    fn has_custom(&mut self, file_path: &str) -> bool {
        let Some(prefix) = side_custom_prefix(file_path) else { return false };
        let prefix = prefix.to_lowercase();
        self.names(file_path).is_some_and(|names| names.iter().any(|n| n.starts_with(&prefix) && n.ends_with(".jpg")))
    }
}

fn usable_result(path: &Path) -> bool {
    std::fs::metadata(path).map(|m| m.len() > 1024).unwrap_or(false)
}

/// The cached result of a photo and a model: the kept file first, then the plain one. A result that was named
/// by the older rule (the arguments in the key) is renamed to the current name when it is found.
fn resolve_cached(dir: &Path, file_path: &str, settings: &UpscaleSettings) -> Option<PathBuf> {
    // The result next to the photo first (it stays valid when the photo is edited).
    if let Some(side) = side_model_path(file_path, settings).filter(|p| usable_result(p)) {
        return Some(side);
    }
    resolve_in_cache(dir, file_path, settings)
}

/// The result in the cache folder of Lap only.
fn resolve_in_cache(dir: &Path, file_path: &str, settings: &UpscaleSettings) -> Option<PathBuf> {
    let key = cache_key(file_path, settings)?;
    let names = |key: &str| [format!("{key}{KEPT_SUFFIX}.jpg"), format!("{key}.jpg")];
    if let Some(found) = names(&key).iter().map(|name| dir.join(name)).find(|path| usable_result(path)) {
        return Some(found);
    }
    let legacy = cache_key_with(file_path, settings, true)?;
    if legacy == key {
        return None;
    }
    for (old, new) in names(&legacy).iter().zip(names(&key).iter()) {
        let old = dir.join(old);
        if usable_result(&old) {
            let new = dir.join(new);
            return Some(if std::fs::rename(&old, &new).is_ok() { new } else { old });
        }
    }
    None
}

/// Splits a command line into arguments; quotes group words with spaces.
fn split_args(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut started = false;
    for c in text.chars() {
        match quote {
            Some(q) => {
                if c == q { quote = None; } else { current.push(c); }
            }
            None => {
                if c == '"' || c == '\'' {
                    quote = Some(c);
                    started = true;
                } else if c.is_whitespace() {
                    if started || !current.is_empty() {
                        out.push(std::mem::take(&mut current));
                        started = false;
                    }
                } else {
                    current.push(c);
                }
            }
        }
    }
    if started || !current.is_empty() {
        out.push(current);
    }
    out
}

/// Replaces the placeholders. An option whose value is only an empty placeholder (e.g. "-g {gpu}" with no GPU
/// chosen) is dropped together with its flag.
fn build_args(template: &str, input: &str, output: &str, settings: &UpscaleSettings) -> Vec<String> {
    let scale = settings.scale.to_string();
    let values: [(&str, &str); 6] = [
        ("{input}", input),
        ("{output}", output),
        ("{scale}", scale.as_str()),
        ("{model}", settings.model.as_str()),
        ("{model_dir}", settings.model_dir.as_str()),
        ("{gpu}", settings.gpu.as_str()),
    ];
    let mut args: Vec<String> = Vec::new();
    for token in split_args(template) {
        if let Some((_, value)) = values.iter().find(|(name, _)| *name == token) {
            if value.trim().is_empty() {
                if args.last().map(|prev| prev.starts_with('-')).unwrap_or(false) {
                    args.pop();
                }
                continue;
            }
        }
        let mut text = token;
        for (name, value) in values.iter() {
            text = text.replace(name, value);
        }
        args.push(text);
    }
    args
}

fn touch(path: &Path) {
    if let Ok(file) = std::fs::OpenOptions::new().write(true).open(path) {
        let _ = file.set_modified(SystemTime::now());
    }
}

/// A result of a manual job (see `KEPT_SUFFIX`).
fn is_kept(path: &Path) -> bool {
    path.file_stem().and_then(|s| s.to_str()).map(|s| s.ends_with(KEPT_SUFFIX)).unwrap_or(false)
}

fn prune_cache() {
    let Ok(dir) = cache_dir() else { return };
    let Ok(read) = std::fs::read_dir(&dir) else { return };
    let mut files: Vec<(SystemTime, u64, PathBuf)> = read
        .flatten()
        .filter(|e| e.path().extension().and_then(|x| x.to_str()) == Some("jpg"))
        .filter(|e| !is_kept(&e.path()))
        .filter_map(|e| {
            let meta = e.metadata().ok()?;
            Some((meta.modified().ok()?, meta.len(), e.path()))
        })
        .collect();
    let mut total: u64 = files.iter().map(|(_, len, _)| *len).sum();
    if files.len() <= CACHE_MAX_FILES && total <= CACHE_MAX_BYTES {
        return;
    }
    files.sort_by_key(|(time, _, _)| *time);
    let mut remaining = files.len();
    for (_, len, path) in files {
        if remaining <= CACHE_MAX_FILES && total <= CACHE_MAX_BYTES {
            break;
        }
        if std::fs::remove_file(&path).is_ok() {
            remaining -= 1;
            total = total.saturating_sub(len);
        }
    }
}

/// Writes the photo as the program should see it: decoded, rotated as the viewer shows it, 8-bit RGB PNG.
fn prepare_input(file_path: &str, target: &Path) -> Result<(), String> {
    let img = image::ImageReader::open(file_path)
        .map_err(|e| format!("open: {e}"))?
        .with_guessed_format()
        .map_err(|e| format!("format: {e}"))?
        .decode()
        .map_err(|e| format!("decode: {e}"))?;
    if img.color().has_alpha() {
        return Err("transparent images are not upscaled".to_string());
    }
    if (img.width() as u64) * (img.height() as u64) > MAX_INPUT_PIXELS {
        return Err("photo is too large to upscale".to_string());
    }
    let orientation = crate::t_image::get_image_orientation(file_path);
    let img = crate::t_image::apply_orientation(img, orientation);
    img.to_rgb8().save_with_format(target, image::ImageFormat::Png).map_err(|e| format!("write input: {e}"))
}

/// Reads the program's output and stores it as a JPEG (a 4x PNG of a few megapixels is tens of MB, too heavy
/// for the viewer).
fn store_output(output: &Path, target: &Path) -> Result<(), String> {
    store_output_with_quality(output, target, OUTPUT_JPEG_QUALITY).map(|_| ())
}

/// Same, with the given JPEG quality; returns the size of the stored picture.
fn store_output_with_quality(output: &Path, target: &Path, quality: u8) -> Result<(u32, u32), String> {
    let mut img = image::open(output).map_err(|e| format!("read output: {e}"))?;
    let longest = img.width().max(img.height());
    if longest > MAX_OUTPUT_EDGE {
        let ratio = MAX_OUTPUT_EDGE as f64 / longest as f64;
        let w = ((img.width() as f64 * ratio).round() as u32).max(1);
        let h = ((img.height() as f64 * ratio).round() as u32).max(1);
        img = img.resize_exact(w, h, image::imageops::FilterType::Lanczos3);
    }
    let rgb = img.to_rgb8();
    let temp = target.with_extension("tmp");
    {
        let file = std::fs::File::create(&temp).map_err(|e| format!("write result: {e}"))?;
        let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(std::io::BufWriter::new(file), quality);
        encoder.encode_image(&rgb).map_err(|e| format!("encode result: {e}"))?;
    }
    std::fs::rename(&temp, target).map_err(|e| format!("store result: {e}"))?;
    Ok((rgb.width(), rgb.height()))
}

fn cleanup(input: &Path, output: &Path) {
    let _ = std::fs::remove_file(input);
    let _ = std::fs::remove_file(output);
}

/// The program kept running between photos, and the pipes to talk to it.
struct ServerProcess {
    child: tokio::process::Child,
    stdin: tokio::process::ChildStdin,
    stdout: BufReader<tokio::process::ChildStdout>,
    program: String,
    prefix: Vec<String>,
    idle_minutes: u32,
    stderr_tail: Arc<Mutex<Vec<String>>>,
    next_id: u64,
}

enum ServerFailure {
    /// The program could not be started or does not answer like a server (e.g. an old script): the caller
    /// falls back to running it once per photo.
    Unavailable(String),
    /// The server ran the job and the job failed.
    Job(String),
    /// The job took too long; the server is stopped.
    Hung(String),
}

/// The arguments in front of the first option are the script (`python.exe C:\...\lap_upscale.py -i ...`):
/// the server is started with them plus `--server`, and every photo then gets the rest of the arguments.
fn server_prefix(template: &str) -> Vec<String> {
    let prefix: Vec<String> = split_args(template).into_iter().take_while(|token| !token.starts_with('-')).collect();
    if prefix.is_empty() || prefix.iter().any(|token| token.contains('{')) {
        Vec::new()
    } else {
        prefix
    }
}

/// The Python script of the command template (lap_upscale.py), used to find the folders next to it.
pub fn script_of(template: &str) -> Option<PathBuf> {
    server_prefix(template).into_iter().find(|token| token.to_ascii_lowercase().ends_with(".py")).map(PathBuf::from)
}

/// The value of an option in the command template (`--seedvr2-dir "E:\x"` -> `E:\x`); None when it is missing or
/// still a placeholder.
pub fn option_value(template: &str, option: &str) -> Option<String> {
    let tokens = split_args(template);
    let at = tokens.iter().position(|token| token == option)?;
    let value = tokens.get(at + 1)?;
    if value.is_empty() || value.starts_with('-') || value.contains('{') {
        None
    } else {
        Some(value.clone())
    }
}

/// Ends the kept-running upscaler (and its models in the graphics card), e.g. before the Upscale studio loads SUPIR.
pub async fn stop_resident() {
    let mut guard = SERVER.lock().await;
    *guard = None;
}

fn tail_text(tail: &Arc<Mutex<Vec<String>>>, count: usize) -> String {
    match tail.lock() {
        Ok(lines) => lines[lines.len().saturating_sub(count)..].join(" | "),
        Err(_) => String::new(),
    }
}

async fn start_server(settings: &UpscaleSettings, prefix: &[String]) -> Result<ServerProcess, String> {
    let mut cmd = tokio::process::Command::new(&settings.program);
    cmd.args(prefix)
        .arg("--server")
        .arg("--idle-minutes")
        .arg(settings.idle_minutes.to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    if let Some(parent) = Path::new(&settings.program).parent() {
        if parent.is_dir() {
            cmd.current_dir(parent);
        }
    }
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let mut child = cmd.spawn().map_err(|e| format!("cannot start the upscaler: {e}"))?;
    let stdin = child.stdin.take().ok_or_else(|| "the upscaler has no input pipe".to_string())?;
    let stdout = child.stdout.take().ok_or_else(|| "the upscaler has no output pipe".to_string())?;
    // stderr must be read all the time, or a program that writes a lot of warnings would block.
    let stderr_tail: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    if let Some(stderr) = child.stderr.take() {
        let tail = stderr_tail.clone();
        tauri::async_runtime::spawn(async move {
            let mut lines = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                if line.trim().is_empty() {
                    continue;
                }
                if let Ok(mut kept) = tail.lock() {
                    kept.push(line);
                    if kept.len() > 20 {
                        kept.remove(0);
                    }
                }
            }
        });
    }
    Ok(ServerProcess {
        child,
        stdin,
        stdout: BufReader::new(stdout),
        program: settings.program.clone(),
        prefix: prefix.to_vec(),
        idle_minutes: settings.idle_minutes,
        stderr_tail,
        next_id: 0,
    })
}

/// Sends one photo to the server and waits for its answer.
async fn exchange(server: &mut ServerProcess, args: &[String]) -> Result<(), ServerFailure> {
    server.next_id += 1;
    let id = server.next_id;
    let line = format!("{}\n", serde_json::json!({ "id": id, "args": args }));
    if let Err(e) = server.stdin.write_all(line.as_bytes()).await {
        return Err(ServerFailure::Unavailable(format!("cannot talk to the upscaler: {e}")));
    }
    if let Err(e) = server.stdin.flush().await {
        return Err(ServerFailure::Unavailable(format!("cannot talk to the upscaler: {e}")));
    }
    let mut reply = String::new();
    let read = tokio::time::timeout(Duration::from_secs(JOB_TIMEOUT_SECS), server.stdout.read_line(&mut reply)).await;
    match read {
        Err(_) => Err(ServerFailure::Hung("the upscaler did not finish in time".to_string())),
        Ok(Err(e)) => Err(ServerFailure::Unavailable(format!("cannot read from the upscaler: {e}"))),
        Ok(Ok(0)) => Err(ServerFailure::Unavailable(format!("the upscaler ended: {}", tail_text(&server.stderr_tail, 3)))),
        Ok(Ok(_)) => match serde_json::from_str::<serde_json::Value>(reply.trim()) {
            Err(_) => Err(ServerFailure::Unavailable(format!("unexpected answer of the upscaler: {}", reply.trim()))),
            Ok(value) => {
                if value.get("ok").and_then(|v| v.as_bool()) == Some(true) {
                    Ok(())
                } else {
                    let message = value.get("error").and_then(|v| v.as_str()).unwrap_or("unknown error");
                    Err(ServerFailure::Job(format!("the upscaler failed: {message}")))
                }
            }
        },
    }
}

/// Runs one photo on the kept-running program, starting it when needed. A server that ended (idle time) or
/// was started with other settings is replaced; if a reused server turns out to be gone, one new start is tried.
async fn server_job(settings: &UpscaleSettings, prefix: &[String], job_args: &[String]) -> Result<(), ServerFailure> {
    let mut guard = SERVER.lock().await;
    let mut attempts = 0;
    loop {
        attempts += 1;
        let reusable = match guard.as_mut() {
            Some(server) => {
                server.program == settings.program
                    && server.prefix == prefix
                    && server.idle_minutes == settings.idle_minutes
                    && matches!(server.child.try_wait(), Ok(None))
            }
            None => false,
        };
        if !reusable {
            *guard = None; // drops (kills) the old one
            let started = start_server(settings, prefix).await.map_err(ServerFailure::Unavailable)?;
            *guard = Some(started);
        }
        let Some(server) = guard.as_mut() else {
            return Err(ServerFailure::Unavailable("the upscaler is not running".to_string()));
        };
        match exchange(server, job_args).await {
            Ok(()) => return Ok(()),
            Err(ServerFailure::Job(message)) => return Err(ServerFailure::Job(message)),
            Err(ServerFailure::Hung(message)) => {
                *guard = None;
                return Err(ServerFailure::Hung(message));
            }
            Err(ServerFailure::Unavailable(message)) => {
                *guard = None;
                if reusable && attempts < 2 {
                    continue; // the old server probably ended just now (idle time)
                }
                return Err(ServerFailure::Unavailable(message));
            }
        }
    }
}

/// Runs the program once for this photo (the program starts, works and ends).
async fn run_once(settings: &UpscaleSettings, args: &[String]) -> Result<(), String> {
    let mut cmd = tokio::process::Command::new(&settings.program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    if let Some(parent) = Path::new(&settings.program).parent() {
        if parent.is_dir() {
            cmd.current_dir(parent);
        }
    }
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    match tokio::time::timeout(Duration::from_secs(JOB_TIMEOUT_SECS), cmd.output()).await {
        Err(_) => Err("the upscaler did not finish in time".to_string()),
        Ok(Err(e)) => Err(format!("cannot start the upscaler: {e}")),
        Ok(Ok(out)) => {
            if out.status.success() {
                Ok(())
            } else {
                let text = String::from_utf8_lossy(&out.stderr);
                let tail: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
                let tail = tail[tail.len().saturating_sub(3)..].join(" | ");
                Err(format!("the upscaler failed ({}): {}", out.status, tail))
            }
        }
    }
}

/// Converts the prepared input into the output file, on the kept-running program when the settings ask for it
/// (and it works), otherwise with a program started for this photo.
async fn run_conversion(settings: &UpscaleSettings, args: &[String], prefix: &[String]) -> Result<(), String> {
    if settings.server && !prefix.is_empty() && args.len() >= prefix.len() {
        match server_job(settings, prefix, &args[prefix.len()..]).await {
            Ok(()) => return Ok(()),
            Err(ServerFailure::Job(message)) | Err(ServerFailure::Hung(message)) => return Err(message),
            Err(ServerFailure::Unavailable(_)) => {} // fall back below
        }
    }
    run_once(settings, args).await
}

async fn run_program(file_path: &str, settings: &UpscaleSettings, target: &Path, dir: &Path) -> Result<(), String> {
    let work = dir.join("work");
    std::fs::create_dir_all(&work).map_err(|e| format!("work folder: {e}"))?;
    // Plain characters only (a result next to the photo has the photo's name and the model in its name).
    let stem: String = target.file_stem().and_then(|s| s.to_str()).unwrap_or("job")
        .chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).take(80).collect();
    let input = work.join(format!("{stem}-in.png"));
    let output = work.join(format!("{stem}-out.png"));

    let source = file_path.to_string();
    let input_copy = input.clone();
    let prepared = tauri::async_runtime::spawn_blocking(move || prepare_input(&source, &input_copy))
        .await
        .map_err(|e| e.to_string())?;
    if let Err(e) = prepared {
        cleanup(&input, &output);
        return Err(e);
    }

    let args = build_args(&settings.args, &input.to_string_lossy(), &output.to_string_lossy(), settings);
    let prefix = server_prefix(&settings.args);
    crate::t_supir::shutdown().await;   // SUPIR of the Upscale studio would leave no video memory
    let outcome = match run_conversion(settings, &args, &prefix).await {
        Err(e) => Err(e),
        Ok(()) => {
            if !output.is_file() {
                Err("the upscaler did not create the output file".to_string())
            } else {
                let from = output.clone();
                let to = target.to_path_buf();
                tauri::async_runtime::spawn_blocking(move || store_output(&from, &to))
                    .await
                    .map_err(|e| e.to_string())?
            }
        }
    };
    cleanup(&input, &output);
    outcome
}

fn register_job(file_path: &str) -> Arc<AtomicBool> {
    let flag = Arc::new(AtomicBool::new(false));
    if let Ok(mut jobs) = JOB_FLAGS.lock() {
        jobs.entry(file_path.to_string()).or_default().push(flag.clone());
    }
    flag
}

fn unregister_job(file_path: &str, flag: &Arc<AtomicBool>) {
    if let Ok(mut jobs) = JOB_FLAGS.lock() {
        if let Some(list) = jobs.get_mut(file_path) {
            list.retain(|f| !Arc::ptr_eq(f, flag));
            if list.is_empty() {
                jobs.remove(file_path);
            }
        }
    }
}

/// The cached result under either name. A manual job that finds the plain file (the same model made it for an
/// automatic job) turns it into a kept one.
async fn read_cached(plain: &Path, kept: &Path, manual: bool) -> Option<Vec<u8>> {
    for (candidate, is_plain) in [(kept, false), (plain, true)] {
        if let Ok(bytes) = tokio::fs::read(candidate).await {
            if bytes.len() > 1024 {
                if manual && is_plain && std::fs::rename(candidate, kept).is_ok() {
                    touch(kept);
                } else {
                    touch(candidate);
                }
                return Some(bytes);
            }
        }
    }
    None
}

/// Returns the upscaled photo (JPEG bytes). With `cached_only` it never starts the program. A `manual` job
/// (asked for by the user) goes before the automatic ones that are still waiting.
pub async fn upscale(file_path: &str, settings: &UpscaleSettings, cached_only: bool, manual: bool, fast: Option<&UpscaleSettings>) -> Result<Vec<u8>, String> {
    let result = upscale_cached_or_run(file_path, settings, cached_only, manual).await;
    // The better result makes the one of the fast model worthless: it is deleted from the disk.
    if let (Ok(_), true, Some(fast)) = (&result, manual, fast) {
        drop_fast_result(file_path, settings, fast);
    }
    result
}

/// Deletes the cached result of the fast model of a photo (a different file than the one of `quality`).
fn drop_fast_result(file_path: &str, quality: &UpscaleSettings, fast: &UpscaleSettings) {
    let (Some(quality_key), Some(fast_key)) = (cache_key(file_path, quality), cache_key(file_path, fast)) else { return };
    if quality_key == fast_key {
        return;
    }
    if let Ok(dir) = cache_dir() {
        let _ = std::fs::remove_file(dir.join(format!("{fast_key}.jpg")));
        if let Some(legacy) = cache_key_with(file_path, fast, true) {
            let _ = std::fs::remove_file(dir.join(format!("{legacy}.jpg")));
        }
    }
}

async fn upscale_cached_or_run(file_path: &str, settings: &UpscaleSettings, cached_only: bool, manual: bool) -> Result<Vec<u8>, String> {
    if settings.program.trim().is_empty() {
        return Err("no upscaler program is set".to_string());
    }
    let key = cache_key(file_path, settings).ok_or_else(|| "file not found".to_string())?;
    let dir = cache_dir()?;
    let _ = resolve_in_cache(&dir, file_path, settings);   // brings a result with the older name to the current one
    let plain = dir.join(format!("{key}.jpg"));
    let kept = dir.join(format!("{key}{KEPT_SUFFIX}.jpg"));
    let side = side_model_path(file_path, settings);
    // The result next to the photo is read first.
    if let Some(side) = side.as_ref() {
        if let Ok(bytes) = tokio::fs::read(side).await {
            if bytes.len() > 1024 {
                return Ok(bytes);
            }
        }
    }
    // Manual jobs write the file that is never pruned (next to the photo when the setting says so, the cache folder
    // when that folder cannot be written); a result is looked for under both names.
    let side_target = if manual && side_storage() { side.clone() } else { None };
    if let Some(bytes) = read_cached(&plain, &kept, manual).await {
        // A kept result of the cache folder moves next to the photo when the photo is shown with this model.
        if let Some(side) = side_target.as_ref() {
            if usable_result(&kept) {
                let (from, to) = (kept.clone(), side.clone());
                let _ = tauri::async_runtime::spawn_blocking(move || move_to_side(&from, &to)).await;
            }
        }
        return Ok(bytes);
    }
    if cached_only {
        return Err("not cached".to_string());
    }
    if !Path::new(&settings.program).is_file() {
        return Err("the upscaler program was not found".to_string());
    }
    std::fs::create_dir_all(&dir).map_err(|e| format!("cache folder: {e}"))?;

    let flag = register_job(file_path);
    let outcome = async {
        let _guard = if manual {
            MANUAL_WAITING.fetch_add(1, Ordering::SeqCst);
            let guard = JOB_LOCK.lock().await;
            MANUAL_WAITING.fetch_sub(1, Ordering::SeqCst);
            guard
        } else {
            loop {
                let guard = JOB_LOCK.lock().await;
                if MANUAL_WAITING.load(Ordering::SeqCst) == 0 {
                    break guard;
                }
                drop(guard); // a manual job is waiting: let it go first
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        };
        if flag.load(Ordering::SeqCst) {
            return Err("cancelled".to_string());
        }
        // Another job may have produced the same result while this one waited.
        if let Some(side) = side.as_ref() {
            if let Ok(bytes) = tokio::fs::read(side).await {
                if bytes.len() > 1024 {
                    return Ok(bytes);
                }
            }
        }
        if let Some(bytes) = read_cached(&plain, &kept, manual).await {
            return Ok(bytes);
        }
        // The hidden folder is made only when a result is really written into it.
        let target = match side_target.as_ref().filter(|p| p.parent().is_some_and(|d| ensure_side_dir(d).is_ok())) {
            Some(path) => path.clone(),
            None if manual => kept.clone(),
            None => plain.clone(),
        };
        run_program(file_path, settings, &target, &dir).await?;
        let bytes = tokio::fs::read(&target).await.map_err(|e| format!("read result: {e}"))?;
        let _ = tauri::async_runtime::spawn_blocking(prune_cache).await;
        Ok(bytes)
    }
    .await;
    unregister_job(file_path, &flag);
    outcome
}

/// Drops the jobs of a photo that are still waiting for their turn.
pub fn cancel(file_path: &str) {
    if let Ok(jobs) = JOB_FLAGS.lock() {
        if let Some(list) = jobs.get(file_path) {
            for flag in list {
                flag.store(true, Ordering::SeqCst);
            }
        }
    }
}

/// Deletes all upscaled results; returns the number of removed files.
pub fn clear_cache() -> usize {
    let Ok(dir) = cache_dir() else { return 0 };
    let Ok(read) = std::fs::read_dir(&dir) else { return 0 };
    let mut removed = 0;
    for entry in read.flatten() {
        let path = entry.path();
        if path.is_file() && std::fs::remove_file(&path).is_ok() {
            removed += 1;
        }
    }
    removed
}

#[tauri::command]
pub async fn upscale_image(
    file_path: String,
    settings: UpscaleSettings,
    cached_only: bool,
    manual: Option<bool>,
    fast_settings: Option<UpscaleSettings>,
) -> Result<tauri::ipc::Response, String> {
    upscale(&file_path, &settings, cached_only, manual.unwrap_or(false), fast_settings.as_ref()).await.map(tauri::ipc::Response::new)
}

/// Deletes the saved result of one model for one photo (the viewer menu); returns whether a file was removed.
#[tauri::command]
pub fn upscale_delete_result(file_path: String, settings: UpscaleSettings) -> bool {
    let mut removed = side_model_path(&file_path, &settings).is_some_and(|p| std::fs::remove_file(p).is_ok());
    let (Ok(dir), Some(key)) = (cache_dir(), cache_key(&file_path, &settings)) else { return removed };
    let mut keys = vec![key];
    keys.extend(cache_key_with(&file_path, &settings, true));
    for key in keys {
        for name in [format!("{key}{KEPT_SUFFIX}.jpg"), format!("{key}.jpg")] {
            removed |= std::fs::remove_file(dir.join(name)).is_ok();
        }
    }
    removed
}

#[tauri::command]
pub fn upscale_cancel(file_path: String) {
    cancel(&file_path);
}

#[tauri::command]
pub fn upscale_clear_cache() -> usize {
    let removed = clear_cache();
    // No photo has a result any more.
    let _ = crate::t_sqlite::AFile::clear_upscaled_flags();
    removed
}

/// Path of an existing upscaled result of the photo in the cache folder, so it can be shown in the file explorer.
/// The better (manual) models are tried first, in the given order (a kept result before a plain one), the fast
/// model last. `None` when the photo has no result.
#[tauri::command]
pub async fn upscale_result_path(file_path: String, fast: UpscaleSettings, quality: Option<Vec<UpscaleSettings>>, custom_label: Option<String>) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let dir = cache_dir()?;
        let find = |settings: &UpscaleSettings| -> Option<String> {
            resolve_cached(&dir, &file_path, settings).map(|path| path.to_string_lossy().into_owned())
        };
        // The custom result the photo shows last (the viewer remembers it per photo) comes first.
        if let Some(label) = custom_label.as_deref().filter(|l| !l.is_empty()) {
            if let Some(path) = find_custom(&dir, &file_path, label) {
                return Ok(Some(path.to_string_lossy().into_owned()));
            }
        }
        let better: Vec<&UpscaleSettings> = quality.iter().flatten().collect();
        if let Some(found) = better.into_iter().find_map(find) {
            return Ok(Some(found));
        }
        // A custom result (added by the user) is better than the one of the fast model.
        if let Some(path) = custom_labels(&dir, &file_path).first().and_then(|label| find_custom(&dir, &file_path, label)) {
            return Ok(Some(path.to_string_lossy().into_owned()));
        }
        Ok(find(&fast))
    })
    .await
    .map_err(|e| e.to_string())?
}

// ---------------------------------------------------------------------------------------------------------------
// Custom results: pictures made by a program outside of Lap (for example a test script of another model) that the
// user adds to the upscale cache of a photo. They are kept for good, have the label of their file name and are
// shown and deleted in the viewer menu like the results of the models.
// ---------------------------------------------------------------------------------------------------------------

/// The key of a photo alone (path, modification time, size): the prefix of its custom results.
fn photo_key(file_path: &str) -> Option<String> {
    let meta = std::fs::metadata(file_path).ok()?;
    let mtime = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos();
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"custom");
    hasher.update(&[0]);
    hasher.update(file_path.as_bytes());
    hasher.update(&[0]);
    hasher.update(&mtime.to_le_bytes());
    hasher.update(&meta.len().to_le_bytes());
    Some(hasher.finalize().to_hex()[..32].to_string())
}

/// The label of a result is made of its file name without the extension and without the name of the photo
/// (`photo_SUPIR-v0F#42@3.91.png` of `photo.jpg` is `SUPIR-v0F#42@3.91`). Characters a file name cannot hold are replaced.
fn custom_label(source: &Path, photo: &Path) -> String {
    let stem = source.file_stem().and_then(|s| s.to_str()).unwrap_or("").trim().to_string();
    let photo_stem = photo.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
    let mut label = stem.clone();
    if !photo_stem.is_empty() && stem.to_lowercase().starts_with(&photo_stem.to_lowercase()) {
        let rest: String = stem.chars().skip(photo_stem.chars().count()).collect();
        label = rest.trim_start_matches(|c: char| c == '_' || c == '-' || c == ' ' || c == '.').to_string();
    }
    let cleaned: String = label
        .chars()
        .map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '_' } else { c })
        .collect();
    let cleaned: String = cleaned.trim().trim_matches('.').chars().take(80).collect();
    if cleaned.is_empty() { "custom".to_string() } else { cleaned }
}

fn custom_path(dir: &Path, key: &str, label: &str) -> PathBuf {
    dir.join(format!("{key}{CUSTOM_INFIX}{label}{KEPT_SUFFIX}.jpg"))
}

/// The labels of the custom results of a photo (next to the photo and in the cache folder), sorted.
fn custom_labels(dir: &Path, file_path: &str) -> Vec<String> {
    let mut labels: Vec<String> = Vec::new();
    if let (Some(side), Some(prefix)) = (side_dir(file_path), side_custom_prefix(file_path)) {
        if let Ok(read) = std::fs::read_dir(&side) {
            for entry in read.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                let label = strip_prefix_ci(&name, &prefix).and_then(|rest| rest.strip_suffix(".jpg").or_else(|| rest.strip_suffix(".JPG")));
                if let Some(label) = label.filter(|l| !l.is_empty()) {
                    if usable_result(&entry.path()) {
                        labels.push(label.to_string());
                    }
                }
            }
        }
    }
    if let Some(key) = photo_key(file_path) {
        let prefix = format!("{key}{CUSTOM_INFIX}");
        if let Ok(read) = std::fs::read_dir(dir) {
            for entry in read.flatten().filter(|e| usable_result(&e.path())) {
                let name = entry.file_name().to_string_lossy().into_owned();
                if let Some(label) = name.strip_prefix(&prefix).and_then(|rest| rest.strip_suffix(&format!("{KEPT_SUFFIX}.jpg"))) {
                    if !labels.iter().any(|l| l.eq_ignore_ascii_case(label)) {
                        labels.push(label.to_string());
                    }
                }
            }
        }
    }
    labels.sort_by_key(|l| l.to_lowercase());
    labels
}

/// The file of one custom result: next to the photo first, then the cache folder.
fn find_custom(dir: &Path, file_path: &str, label: &str) -> Option<PathBuf> {
    if let Some(side) = side_custom_path(file_path, label).filter(|p| usable_result(p)) {
        return Some(side);
    }
    let path = custom_path(dir, &photo_key(file_path)?, label);
    usable_result(&path).then_some(path)
}

/// Photo keys that have a custom result in the cache folder (read once for many photos).
fn cache_custom_keys(dir: &Path) -> std::collections::HashSet<String> {
    std::fs::read_dir(dir)
        .map(|read| {
            read.flatten()
                .filter_map(|e| {
                    let name = e.file_name().to_string_lossy().into_owned();
                    let at = name.find(CUSTOM_INFIX)?;
                    Some(name[..at].to_string())
                })
                .collect()
        })
        .unwrap_or_default()
}

fn has_custom_in_cache(keys: &std::collections::HashSet<String>, file_path: &str) -> bool {
    !keys.is_empty() && photo_key(file_path).is_some_and(|key| keys.contains(&key))
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomAddResult {
    pub label: String,
    pub ok: bool,
    /// Why the file was not added (empty when it was).
    pub error: String,
}

/// Size of the photo as the viewer shows it (rotated by the orientation).
fn viewed_size(file_path: &str) -> Result<(u32, u32), String> {
    let (w, h) = image::ImageReader::open(file_path)
        .map_err(|e| format!("open: {e}"))?
        .with_guessed_format()
        .map_err(|e| format!("format: {e}"))?
        .into_dimensions()
        .map_err(|e| format!("size: {e}"))?;
    Ok(if (5..=8).contains(&crate::t_image::get_image_orientation(file_path)) { (h, w) } else { (w, h) })
}

fn add_custom_one(dir: &Path, key: &str, file_path: &str, source: &str, photo_size: (u32, u32)) -> CustomAddResult {
    let label = custom_label(Path::new(source), Path::new(file_path));
    let fail = |error: String| CustomAddResult { label: label.clone(), ok: false, error };
    let size = match image::ImageReader::open(source).and_then(|r| r.with_guessed_format()).map_err(|e| e.to_string()).and_then(|r| r.into_dimensions().map_err(|e| e.to_string())) {
        Ok(size) => size,
        Err(e) => return fail(format!("not a picture: {e}")),
    };
    let ratio = |(w, h): (u32, u32)| w as f64 / h.max(1) as f64;
    if (ratio(size) / ratio(photo_size) - 1.0).abs() > CUSTOM_ASPECT_TOLERANCE {
        return fail(format!("aspect ratio differs: {}x{} vs {}x{}", size.0, size.1, photo_size.0, photo_size.1));
    }
    let side = if side_storage() {
        side_custom_path(file_path, &label).filter(|p| p.parent().is_some_and(|d| ensure_side_dir(d).is_ok()))
    } else {
        None
    };
    let target = side.unwrap_or_else(|| custom_path(dir, key, &label));
    match store_output_with_quality(Path::new(source), &target, CUSTOM_JPEG_QUALITY) {
        Ok(_) => CustomAddResult { label: label.clone(), ok: true, error: String::new() },
        Err(e) => fail(e),
    }
}

/// Adds the given pictures to the upscale cache of the photo as custom results (converted to a JPEG).
#[tauri::command]
pub async fn upscale_add_custom(file_path: String, sources: Vec<String>) -> Result<Vec<CustomAddResult>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let key = photo_key(&file_path).ok_or_else(|| "file not found".to_string())?;
        let photo_size = viewed_size(&file_path)?;
        let dir = cache_dir()?;
        std::fs::create_dir_all(&dir).map_err(|e| format!("cache folder: {e}"))?;
        Ok(sources.iter().map(|source| add_custom_one(&dir, &key, &file_path, source, photo_size)).collect())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The upscaled result shown by the viewer (its bytes as the raw body) reduced to the size on screen with the filter and
/// sharpening of the fit previews: headers x-max-edge (long side), x-sharp (0-100), x-filter (0-2). A big result
/// scaled down by the GPU makes moire on fine patterns.
#[tauri::command]
pub async fn upscale_fit_bytes(request: tauri::ipc::Request<'_>) -> Result<tauri::ipc::Response, String> {
    let tauri::ipc::InvokeBody::Raw(bytes) = request.body() else {
        return Err("expected the image bytes".to_string());
    };
    let header = |name: &str| -> u32 {
        request.headers().get(name).and_then(|v| v.to_str().ok()).and_then(|v| v.trim().parse().ok()).unwrap_or(0)
    };
    let (max_edge, sharp, filter) = (header("x-max-edge"), header("x-sharp"), header("x-filter"));
    let bytes = bytes.clone();
    let jpeg = tauri::async_runtime::spawn_blocking(move || crate::t_image::fit_jpeg_from_bytes(&bytes, max_edge, sharp, filter))
        .await
        .map_err(|e| e.to_string())??;
    Ok(tauri::ipc::Response::new(jpeg))
}

/// The labels of the custom results of the photo.
#[tauri::command]
pub async fn upscale_list_custom(file_path: String) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || Ok(custom_labels(&cache_dir()?, &file_path))).await.map_err(|e| e.to_string())?
}

/// One custom result (JPEG bytes).
#[tauri::command]
pub async fn upscale_custom_bytes(file_path: String, label: String) -> Result<tauri::ipc::Response, String> {
    let path = find_custom(&cache_dir()?, &file_path, &label).ok_or_else(|| "not cached".to_string())?;
    let bytes = tokio::fs::read(&path).await.map_err(|_| "not cached".to_string())?;
    if bytes.len() <= 1024 {
        return Err("not cached".to_string());
    }
    touch(&path);
    Ok(tauri::ipc::Response::new(bytes))
}

#[tauri::command]
pub fn upscale_delete_custom(file_path: String, label: String) -> bool {
    let mut removed = side_custom_path(&file_path, &label).is_some_and(|p| std::fs::remove_file(p).is_ok());
    if let (Ok(dir), Some(key)) = (cache_dir(), photo_key(&file_path)) {
        removed |= std::fs::remove_file(custom_path(&dir, &key, &label)).is_ok();
    }
    removed
}

/// Whether the cache folder holds any usable result at all (then the photos have to be looked at one by one).
fn cache_has_results(dir: &Path) -> bool {
    std::fs::read_dir(dir)
        .map(|read| {
            read.flatten().any(|e| {
                e.path().extension().and_then(|x| x.to_str()) == Some("jpg") && e.metadata().map(|m| m.len() > 1024).unwrap_or(false)
            })
        })
        .unwrap_or(false)
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrateResult {
    pub moved: usize,
    pub failed: usize,
}

/// Moves the HQ results (manual models, custom results) of the cache folder next to the photos of the catalog
/// (the hidden subfolder, see `SIDE_FOLDER`). Results of photos that are not in the catalog stay in the cache folder
/// (still shown; one moves when its photo is shown with that model).
#[tauri::command]
pub async fn upscale_migrate_to_photos(quality: Option<Vec<UpscaleSettings>>) -> Result<MigrateResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let dir = cache_dir()?;
        let kept_suffix = format!("{KEPT_SUFFIX}.jpg");
        let names: std::collections::HashSet<String> = std::fs::read_dir(&dir)
            .map(|read| {
                read.flatten()
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .filter(|n| n.ends_with(&kept_suffix))
                    .collect()
            })
            .unwrap_or_default();
        let mut result = MigrateResult { moved: 0, failed: 0 };
        if names.is_empty() {
            return Ok(result);
        }
        // Custom results by photo key.
        let mut custom: HashMap<String, Vec<(String, String)>> = HashMap::new();
        for name in &names {
            if let Some(at) = name.find(CUSTOM_INFIX) {
                let label = name[at + CUSTOM_INFIX.len()..name.len() - kept_suffix.len()].to_string();
                custom.entry(name[..at].to_string()).or_default().push((name.clone(), label));
            }
        }
        let models = quality.unwrap_or_default();
        let mut seen = std::collections::HashSet::new();
        let mut count = |ok: bool| if ok { result.moved += 1 } else { result.failed += 1 };
        for path in crate::t_sqlite::AFile::get_all_file_paths()? {
            if !seen.insert(path.to_lowercase()) || !Path::new(&path).is_file() {
                continue;
            }
            for model in &models {
                let Some(side) = side_model_path(&path, model) else { continue };
                for key in [cache_key(&path, model), cache_key_with(&path, model, true)].into_iter().flatten() {
                    let name = format!("{key}{kept_suffix}");
                    if names.contains(&name) {
                        count(move_to_side(&dir.join(&name), &side).is_some());
                        break;
                    }
                }
            }
            if !custom.is_empty() {
                if let Some(list) = photo_key(&path).and_then(|key| custom.get(&key)) {
                    for (name, label) in list {
                        if let Some(side) = side_custom_path(&path, label) {
                            count(move_to_side(&dir.join(name), &side).is_some());
                        }
                    }
                }
            }
        }
        Ok(result)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// A photo was moved or renamed (by Lap): its results next to it go with it.
pub fn photo_moved(old: &Path, new: &Path) {
    let (Some(old_s), Some(new_s)) = (old.to_str(), new.to_str()) else { return };
    let (Some(old_dir), Some(new_dir)) = (side_dir(old_s), side_dir(new_s)) else { return };
    let (Some(old_name), Some(new_name)) = (photo_file_name(old_s), photo_file_name(new_s)) else { return };
    let Ok(read) = std::fs::read_dir(&old_dir) else { return };
    let prefix = format!("{old_name}_");
    for entry in read.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(rest) = strip_prefix_ci(&name, &prefix) else { continue };
        let target = new_dir.join(format!("{new_name}_{rest}"));
        if ensure_side_dir(&new_dir).is_ok() {
            if let Err(e) = move_any(&entry.path(), &target) {
                eprintln!("upscale: could not move {}: {e}", entry.path().display());
            }
        }
    }
    remove_side_dir_if_empty(&old_dir);
}

/// A photo was deleted (by Lap): its results next to it are deleted the same way (to the recycle bin or for good).
pub fn photo_deleted(path: &Path, permanently: bool) {
    if path.exists() {
        return;
    }
    let Some(path_s) = path.to_str() else { return };
    let (Some(dir), Some(name)) = (side_dir(path_s), photo_file_name(path_s)) else { return };
    let Ok(read) = std::fs::read_dir(&dir) else { return };
    let prefix = format!("{name}_");
    for entry in read.flatten() {
        if strip_prefix_ci(&entry.file_name().to_string_lossy(), &prefix).is_some() {
            let file = entry.path().to_string_lossy().into_owned();
            let _ = if permanently { std::fs::remove_file(&file).map_err(|e| e.to_string()) } else { crate::t_utils::trash_path(&file) };
        }
    }
    remove_side_dir_if_empty(&dir);
}

fn remove_side_dir_if_empty(dir: &Path) {
    if std::fs::read_dir(dir).map(|mut read| read.next().is_none()).unwrap_or(false) {
        let _ = std::fs::remove_dir(dir);
    }
}

/// Brings the `upscaled` flag of the photos of the current view (the same query as the file list, without the
/// upscaled filter) in line with the upscaler cache, so the "upscaled" filter and grouping can be done by the
/// database. A photo counts as upscaled when the fast model or any of the better models has a result for it.
/// Returns the number of photos that have a result.
#[tauri::command]
pub async fn upscale_sync_flags(params: crate::t_sqlite::QueryParams, fast: UpscaleSettings, quality: Option<Vec<UpscaleSettings>>) -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let files = crate::t_sqlite::AFile::get_query_file_paths(&params)?;
        let dir = cache_dir()?;
        let mut models: Vec<UpscaleSettings> = quality.unwrap_or_default();
        models.push(fast);
        let in_cache = cache_has_results(&dir);
        let custom_keys = if in_cache { cache_custom_keys(&dir) } else { Default::default() };
        let upscaled: Vec<bool> = if files.is_empty() {
            vec![false; files.len()]
        } else {
            // One stat per photo; spread over a few threads for big views.
            let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 8);
            let chunk = ((files.len() + threads - 1) / threads).max(1);
            let mut result = vec![false; files.len()];
            std::thread::scope(|scope| {
                for (part, out) in files.chunks(chunk).zip(result.chunks_mut(chunk)) {
                    let dir = &dir;
                    let models = &models;
                    let custom_keys = &custom_keys;
                    scope.spawn(move || {
                        let mut side = SideIndex::default();
                        for ((_, path), flag) in part.iter().zip(out.iter_mut()) {
                            *flag = side.has_custom(path)
                                || models.iter().any(|m| side.has_model(path, m))
                                || (in_cache && (models.iter().any(|m| resolve_in_cache(dir, path, m).is_some()) || has_custom_in_cache(custom_keys, path)));
                        }
                    });
                }
            });
            result
        };
        let on: Vec<i64> = files.iter().zip(&upscaled).filter(|(_, u)| **u).map(|((id, _), _)| *id).collect();
        let off: Vec<i64> = files.iter().zip(&upscaled).filter(|(_, u)| !**u).map(|((id, _), _)| *id).collect();
        crate::t_sqlite::AFile::set_upscaled_flags(&on, &off)?;
        Ok(on.len())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Which of the photos already have an upscaled result in the disk cache: 2 = one of the better (manual) models
/// (or the only model), 1 = one of the fast model, 0 = none. Nothing is started; only the cache folder is looked at.
/// `quality` lists the settings of every better model (there can be more than one, each has its own result).
#[tauri::command]
pub async fn upscale_cache_levels(file_paths: Vec<String>, fast: UpscaleSettings, quality: Option<Vec<UpscaleSettings>>, include_custom: Option<bool>) -> Result<Vec<u8>, String> {
    let include_custom = include_custom.unwrap_or(true);
    tauri::async_runtime::spawn_blocking(move || {
        let dir = cache_dir()?;
        let in_cache = cache_has_results(&dir);
        let custom_keys = if in_cache { cache_custom_keys(&dir) } else { Default::default() };
        let side = std::cell::RefCell::new(SideIndex::default());
        let exists = |path: &str, settings: &UpscaleSettings| {
            side.borrow_mut().has_model(path, settings) || (in_cache && resolve_in_cache(&dir, path, settings).is_some())
        };
        Ok(file_paths
            .iter()
            .map(|path| match &quality {
                _ if include_custom && (side.borrow_mut().has_custom(path) || has_custom_in_cache(&custom_keys, path)) => 2,
                Some(models) if models.iter().any(|q| exists(path, q)) => 2,
                Some(_) => u8::from(exists(path, &fast)),
                None => if exists(path, &fast) { 2 } else { 0 },
            })
            .collect())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> UpscaleSettings {
        UpscaleSettings {
            program: "up.exe".into(),
            args: String::new(),
            scale: 4,
            model: "realesrgan-x4plus".into(),
            model_dir: String::new(),
            gpu: String::new(),
            server: false,
            idle_minutes: 0,
        }
    }

    #[test]
    fn splits_quoted_arguments() {
        assert_eq!(split_args(r#"-i "C:\a b\x.png" -s 4"#), vec!["-i", r"C:\a b\x.png", "-s", "4"]);
        assert_eq!(split_args("  a   b  "), vec!["a", "b"]);
    }

    #[test]
    fn drops_options_with_an_empty_placeholder() {
        let args = build_args("-i {input} -o {output} -n {model} -s {scale} -g {gpu} -f png", "in.png", "out.png", &settings());
        assert_eq!(args, vec!["-i", "in.png", "-o", "out.png", "-n", "realesrgan-x4plus", "-s", "4", "-f", "png"]);
        let mut with_gpu = settings();
        with_gpu.gpu = "1".into();
        let args = build_args("-i {input} -g {gpu}", "in.png", "out.png", &with_gpu);
        assert_eq!(args, vec!["-i", "in.png", "-g", "1"]);
    }

    #[test]
    fn finds_the_script_in_front_of_the_options() {
        assert_eq!(
            server_prefix(r#""C:\Lap Upscaler\lap_upscale.py" -i {input} -o {output}"#),
            vec![r"C:\Lap Upscaler\lap_upscale.py"]
        );
        assert_eq!(server_prefix("-i {input} -o {output}"), Vec::<String>::new());
        assert_eq!(server_prefix("{input} -o {output}"), Vec::<String>::new());
        // the job gets what follows the script
        let args = build_args(r"C:\x\lap_upscale.py -i {input} -m {model}", "in.png", "out.png", &settings());
        assert_eq!(&args[server_prefix(r"C:\x\lap_upscale.py -i {input} -m {model}").len()..], ["-i", "in.png", "-m", "realesrgan-x4plus"]);
    }

    #[test]
    fn manual_results_are_kept_by_name() {
        assert!(is_kept(Path::new("cache/0123abcd-hq.jpg")));
        assert!(!is_kept(Path::new("cache/0123abcd.jpg")));
    }

    #[test]
    fn replaces_placeholders_inside_a_token() {
        let args = build_args("--model={model} {input}", "in.png", "out.png", &settings());
        assert_eq!(args, vec!["--model=realesrgan-x4plus", "in.png"]);
    }
}
