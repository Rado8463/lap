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
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const CACHE_FOLDER: &str = "upscale-cache";
const CACHE_MAX_FILES: usize = 300;
const CACHE_MAX_BYTES: u64 = 3 * 1024 * 1024 * 1024;
const MAX_INPUT_PIXELS: u64 = 8_000_000;
const MAX_OUTPUT_EDGE: u32 = 8192;
const JOB_TIMEOUT_SECS: u64 = 600;
const OUTPUT_JPEG_QUALITY: u8 = 95;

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
}

// One job at a time: the GPU is the bottleneck, and parallel jobs only compete for its memory.
static JOB_LOCK: Lazy<tokio::sync::Mutex<()>> = Lazy::new(|| tokio::sync::Mutex::new(()));
// Cancel flags of the waiting and running jobs, per photo. A waiting job is dropped; a running one finishes
// (its result is cached for the next time).
static JOB_FLAGS: Lazy<Mutex<HashMap<String, Vec<Arc<AtomicBool>>>>> = Lazy::new(|| Mutex::new(HashMap::new()));

fn cache_dir() -> Result<PathBuf, String> {
    crate::t_config::get_app_data_dir().map(|dir| dir.join(CACHE_FOLDER))
}

fn cache_key(file_path: &str, settings: &UpscaleSettings) -> Option<String> {
    let meta = std::fs::metadata(file_path).ok()?;
    let mtime = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos();
    let mut hasher = blake3::Hasher::new();
    hasher.update(file_path.as_bytes());
    hasher.update(&[0]);
    hasher.update(&mtime.to_le_bytes());
    hasher.update(&meta.len().to_le_bytes());
    for part in [&settings.program, &settings.args, &settings.model, &settings.model_dir] {
        hasher.update(&[0]);
        hasher.update(part.as_bytes());
    }
    hasher.update(&[0]);
    hasher.update(&settings.scale.to_le_bytes());
    Some(hasher.finalize().to_hex()[..32].to_string())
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

fn prune_cache() {
    let Ok(dir) = cache_dir() else { return };
    let Ok(read) = std::fs::read_dir(&dir) else { return };
    let mut files: Vec<(SystemTime, u64, PathBuf)> = read
        .flatten()
        .filter(|e| e.path().extension().and_then(|x| x.to_str()) == Some("jpg"))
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
        let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(std::io::BufWriter::new(file), OUTPUT_JPEG_QUALITY);
        encoder.encode_image(&rgb).map_err(|e| format!("encode result: {e}"))?;
    }
    std::fs::rename(&temp, target).map_err(|e| format!("store result: {e}"))
}

fn cleanup(input: &Path, output: &Path) {
    let _ = std::fs::remove_file(input);
    let _ = std::fs::remove_file(output);
}

async fn run_program(file_path: &str, settings: &UpscaleSettings, target: &Path, dir: &Path) -> Result<(), String> {
    let work = dir.join("work");
    std::fs::create_dir_all(&work).map_err(|e| format!("work folder: {e}"))?;
    let stem = target.file_stem().and_then(|s| s.to_str()).unwrap_or("job");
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
    let mut cmd = tokio::process::Command::new(&settings.program);
    cmd.args(&args)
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

    let result = tokio::time::timeout(Duration::from_secs(JOB_TIMEOUT_SECS), cmd.output()).await;
    let outcome = match result {
        Err(_) => Err("the upscaler did not finish in time".to_string()),
        Ok(Err(e)) => Err(format!("cannot start the upscaler: {e}")),
        Ok(Ok(out)) => {
            if !out.status.success() {
                let text = String::from_utf8_lossy(&out.stderr);
                let tail: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
                let tail = tail[tail.len().saturating_sub(3)..].join(" | ");
                Err(format!("the upscaler failed ({}): {}", out.status, tail))
            } else if !output.is_file() {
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

/// Returns the upscaled photo (JPEG bytes). With `cached_only` it never starts the program.
pub async fn upscale(file_path: &str, settings: &UpscaleSettings, cached_only: bool) -> Result<Vec<u8>, String> {
    if settings.program.trim().is_empty() {
        return Err("no upscaler program is set".to_string());
    }
    let key = cache_key(file_path, settings).ok_or_else(|| "file not found".to_string())?;
    let dir = cache_dir()?;
    let target = dir.join(format!("{key}.jpg"));
    if let Ok(bytes) = tokio::fs::read(&target).await {
        if bytes.len() > 1024 {
            touch(&target);
            return Ok(bytes);
        }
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
        let _guard = JOB_LOCK.lock().await;
        if flag.load(Ordering::SeqCst) {
            return Err("cancelled".to_string());
        }
        // Another job may have produced the same result while this one waited.
        if let Ok(bytes) = tokio::fs::read(&target).await {
            if bytes.len() > 1024 {
                return Ok(bytes);
            }
        }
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
pub async fn upscale_image(file_path: String, settings: UpscaleSettings, cached_only: bool) -> Result<tauri::ipc::Response, String> {
    upscale(&file_path, &settings, cached_only).await.map(tauri::ipc::Response::new)
}

#[tauri::command]
pub fn upscale_cancel(file_path: String) {
    cancel(&file_path);
}

#[tauri::command]
pub fn upscale_clear_cache() -> usize {
    clear_cache()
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
    fn replaces_placeholders_inside_a_token() {
        let args = build_args("--model={model} {input}", "in.png", "out.png", &settings());
        assert_eq!(args, vec!["--model=realesrgan-x4plus", "in.png"]);
    }
}
