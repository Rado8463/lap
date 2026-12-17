//! Upscale studio: SUPIR or SeedVR2 with a preview of a part of the photo.
//!
//! The studio window sends jobs to a worker that keeps the model in the graphics card between jobs: SUPIR by
//! tools/upscaler/supir_studio.py (started with the Python of the SUPIR environment), SeedVR2 by
//! tools/upscaler/seedvr2_studio.py (the Python and the folder of the upscaler, lap_upscale.py). Both speak the same
//! protocol. Only one worker lives at a time (they would not fit the graphics card together): another engine ends
//! the running one. The worker reports its progress as events, which are passed to the windows as "supir-event".
//! Results are PNG files: previews in a temporary folder, whole photos in the output folder chosen in Settings (not
//! in the upscale cache of Lap).

use once_cell::sync::Lazy;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

const WORKER_SCRIPT: &str = "supir_studio.py";
const SEEDVR2_SCRIPT: &str = "seedvr2_studio.py";
const EVENT_MARKER: &str = "@@LAP ";

struct Worker {
    child: tokio::process::Child,
    stdin: tokio::process::ChildStdin,
    /// Identifies what the worker was started with (engine, script, folders): another one needs another worker.
    key: String,
    /// Set when Lap ends the worker on purpose: its "exit" event is then not reported (it would look like a crash).
    quiet: Arc<AtomicBool>,
    /// The SeedVR2 model of its last job (empty: none yet / SUPIR). A worker that switches the model of the DiT can
    /// crash (torch_cpu.dll, seen after 3B -> 7B), so another model gets a fresh worker.
    model: String,
}

/// What it takes to start a worker.
struct Launch {
    engine: &'static str,
    python: PathBuf,
    script: PathBuf,
    cwd: PathBuf,
    args: Vec<String>,
    key: String,
}

static WORKER: Lazy<tokio::sync::Mutex<Option<Worker>>> = Lazy::new(|| tokio::sync::Mutex::new(None));
static NEXT_ID: AtomicU64 = AtomicU64::new(1);
static STDERR_TAIL: Lazy<Mutex<Vec<String>>> = Lazy::new(|| Mutex::new(Vec::new()));

fn studio_temp() -> PathBuf {
    std::env::temp_dir().join("lap-upscale-studio")
}

/// The SUPIR folder: the one from the settings, else "supir" next to the script of the upscaler (lap_upscale.py).
fn resolve_dir(supir_dir: &str, upscaler_args: &str) -> Result<PathBuf, String> {
    let given = supir_dir.trim().trim_matches('"');
    let dir = if !given.is_empty() {
        PathBuf::from(given)
    } else {
        let script = crate::t_upscale::script_of(upscaler_args)
            .ok_or_else(|| "set the SUPIR folder in Settings > Upscaling".to_string())?;
        script.parent().map(|p| p.join("supir")).ok_or_else(|| "set the SUPIR folder in Settings > Upscaling".to_string())?
    };
    if !dir.join(WORKER_SCRIPT).is_file() {
        return Err(format!("{} was not found in {}", WORKER_SCRIPT, dir.display()));
    }
    if !python_of(&dir).is_file() {
        return Err(format!("the Python of SUPIR was not found ({})", python_of(&dir).display()));
    }
    Ok(dir)
}

fn python_of(dir: &Path) -> PathBuf {
    if cfg!(target_os = "windows") {
        dir.join("venv").join("Scripts").join("python.exe")
    } else {
        dir.join("venv").join("bin").join("python")
    }
}

/// The worker of SUPIR (the folder of Settings > Upscaling, or "supir" next to lap_upscale.py).
fn supir_launch(supir_dir: &str, upscaler_args: &str) -> Result<Launch, String> {
    let dir = resolve_dir(supir_dir, upscaler_args)?;
    Ok(Launch {
        engine: "supir",
        python: python_of(&dir),
        script: dir.join(WORKER_SCRIPT),
        cwd: dir.clone(),
        args: Vec::new(),
        key: format!("supir|{}", dir.display()),
    })
}

/// The worker of SeedVR2: it runs with the Python of the upscaler (the program of Settings > Upscaling) and lives next
/// to lap_upscale.py; SeedVR2 itself is in "seedvr2" there (or in --seedvr2-dir of the arguments).
fn seedvr2_launch(upscaler_program: &str, upscaler_args: &str, gpu: &str) -> Result<Launch, String> {
    let script = crate::t_upscale::script_of(upscaler_args)
        .ok_or_else(|| "set the upscaler program and arguments in Settings > Upscaling (lap_upscale.py)".to_string())?;
    let dir = script.parent().map(Path::to_path_buf).ok_or_else(|| "bad path of lap_upscale.py".to_string())?;
    let worker = dir.join(SEEDVR2_SCRIPT);
    if !worker.is_file() {
        return Err(format!("{} was not found in {}", SEEDVR2_SCRIPT, dir.display()));
    }
    let given = upscaler_program.trim().trim_matches('"');
    let python = if !given.is_empty() && Path::new(given).is_file() { PathBuf::from(given) } else { python_of(&dir) };
    if !python.is_file() {
        return Err(format!("the Python of the upscaler was not found ({})", python.display()));
    }
    let base = crate::t_upscale::option_value(upscaler_args, "--seedvr2-dir")
        .map(PathBuf::from)
        .unwrap_or_else(|| dir.join("seedvr2"));
    if !base.join("repo").join("inference_cli.py").is_file() {
        return Err(format!("SeedVR2 was not found in {}", base.display()));
    }
    let gpu = gpu.trim().to_string();
    Ok(Launch {
        engine: "seedvr2",
        python,
        key: format!("seedvr2|{}|{}|{}", worker.display(), base.display(), gpu),
        script: worker,
        cwd: dir,
        args: vec![gpu, base.to_string_lossy().to_string()],
    })
}

fn push_tail(line: String) {
    if let Ok(mut kept) = STDERR_TAIL.lock() {
        kept.push(line);
        if kept.len() > 30 {
            kept.remove(0);
        }
    }
}

fn tail_text(count: usize) -> String {
    STDERR_TAIL.lock().map(|lines| lines[lines.len().saturating_sub(count)..].join("\n")).unwrap_or_default()
}

async fn start_worker(app: &AppHandle, launch: &Launch) -> Result<Worker, String> {
    // SUPIR and SeedVR2 need most of the video memory (and tens of GB of RAM while they load).
    crate::t_upscale::stop_resident().await;
    if let Ok(mut kept) = STDERR_TAIL.lock() {
        kept.clear();
    }
    let mut cmd = tokio::process::Command::new(&launch.python);
    cmd.arg("-u")
        .arg(&launch.script)
        .args(&launch.args)
        .current_dir(&launch.cwd)
        .env("PYTHONUTF8", "1")
        .env("PYTHONIOENCODING", "utf-8")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let name = if launch.engine == "seedvr2" { "SeedVR2" } else { "SUPIR" };
    let mut child = cmd.spawn().map_err(|e| format!("cannot start {name}: {e}"))?;
    let stdin = child.stdin.take().ok_or_else(|| format!("{name} has no input pipe"))?;
    let stdout = child.stdout.take().ok_or_else(|| format!("{name} has no output pipe"))?;
    if let Some(stderr) = child.stderr.take() {
        tauri::async_runtime::spawn(async move {
            let mut lines = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                if !line.trim().is_empty() {
                    push_tail(line);
                }
            }
        });
    }
    let events = app.clone();
    let quiet = Arc::new(AtomicBool::new(false));
    let quiet_reader = quiet.clone();
    tauri::async_runtime::spawn(async move {
        let mut lines = BufReader::new(stdout).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if let Some(json) = line.strip_prefix(EVENT_MARKER) {
                if let Ok(value) = serde_json::from_str::<serde_json::Value>(json) {
                    let _ = events.emit("supir-event", value);
                }
            } else if !line.trim().is_empty() {
                push_tail(line);
            }
        }
        // The worker ended (closed by Lap, or crashed: the last lines of its output tell why).
        tokio::time::sleep(Duration::from_millis(300)).await;
        if !quiet_reader.load(Ordering::SeqCst) {
            let _ = events.emit("supir-event", serde_json::json!({ "event": "exit", "tail": tail_text(12) }));
        }
    });
    Ok(Worker { child, stdin, key: launch.key.clone(), quiet, model: String::new() })
}

async fn send(worker: &mut Worker, value: &serde_json::Value) -> Result<(), String> {
    let mut line = value.to_string();
    line.push('\n');
    worker.stdin.write_all(line.as_bytes()).await.map_err(|e| format!("the worker does not listen: {e}"))?;
    worker.stdin.flush().await.map_err(|e| format!("the worker does not listen: {e}"))
}

#[derive(Serialize)]
pub struct PreparedPhoto {
    pub input: String,
    pub width: u32,
    pub height: u32,
}

/// Writes the photo as SUPIR should see it (decoded, rotated as the viewer shows it, 8-bit RGB PNG) into the temporary
/// folder of the studio; the same photo is prepared once.
#[tauri::command]
pub async fn supir_prepare(file_path: String) -> Result<PreparedPhoto, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let meta = std::fs::metadata(&file_path).map_err(|e| format!("open: {e}"))?;
        let mtime = meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
        let hash = blake3::hash(format!("{file_path}|{mtime}|{}", meta.len()).as_bytes()).to_hex();
        let key = hash.as_str()[..20].to_string();
        let dir = studio_temp();
        std::fs::create_dir_all(&dir).map_err(|e| format!("temporary folder: {e}"))?;
        let target = dir.join(format!("{key}.png"));
        if let Ok((width, height)) = image::image_dimensions(&target) {
            return Ok(PreparedPhoto { input: target.to_string_lossy().to_string(), width, height });
        }
        let img = image::ImageReader::open(&file_path)
            .map_err(|e| format!("open: {e}"))?
            .with_guessed_format()
            .map_err(|e| format!("format: {e}"))?
            .decode()
            .map_err(|e| format!("decode: {e}"))?;
        let orientation = crate::t_image::get_image_orientation(&file_path);
        let rgb = crate::t_image::apply_orientation(img, orientation).to_rgb8();
        let temp = target.with_extension("tmp");
        rgb.save_with_format(&temp, image::ImageFormat::Png).map_err(|e| format!("write: {e}"))?;
        std::fs::rename(&temp, &target).map_err(|e| format!("write: {e}"))?;
        Ok(PreparedPhoto { input: target.to_string_lossy().to_string(), width: rgb.width(), height: rgb.height() })
    })
    .await
    .map_err(|e| e.to_string())?
}

/// A free name for the result in the output folder: "name.png", else "name_2.png", ...
fn free_target(dir: &Path, name: &str) -> PathBuf {
    let clean: String = name
        .chars()
        .map(|c| if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') || c.is_control() { '_' } else { c })
        .collect();
    let stem = clean.trim_end_matches(".png").trim().to_string();
    let stem = if stem.is_empty() { "supir".to_string() } else { stem };
    let mut target = dir.join(format!("{stem}.png"));
    let mut number = 2;
    while target.exists() || target.with_extension("part.png").exists() {
        target = dir.join(format!("{stem}_{number}.png"));
        number += 1;
    }
    target
}

#[derive(Serialize)]
pub struct StartedJob {
    pub id: u64,
    pub out: String,
}

/// Starts a job (a preview when `job.crop` is set, else the whole photo into `out_dir` as `out_name`). The worker is
/// started on the first job. Returns the id of the job; its progress and result come as "supir-event".
#[tauri::command]
pub async fn supir_run(
    app: AppHandle,
    supir_dir: String,
    upscaler_args: String,
    out_dir: String,
    out_name: String,
    mut job: serde_json::Value,
    engine: Option<String>,
    upscaler_program: Option<String>,
    gpu: Option<String>,
) -> Result<StartedJob, String> {
    let launch = if engine.as_deref() == Some("seedvr2") {
        seedvr2_launch(upscaler_program.as_deref().unwrap_or(""), &upscaler_args, gpu.as_deref().unwrap_or(""))?
    } else {
        supir_launch(&supir_dir, &upscaler_args)?
    };
    let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
    let preview = job.get("crop").map(|c| !c.is_null()).unwrap_or(false);
    let out = if preview {
        let folder = studio_temp().join("previews");
        std::fs::create_dir_all(&folder).map_err(|e| format!("temporary folder: {e}"))?;
        folder.join(format!("preview-{id}.png"))
    } else {
        let folder = PathBuf::from(out_dir.trim());
        if out_dir.trim().is_empty() {
            return Err("set the output folder of the studio in Settings > Upscaling".to_string());
        }
        std::fs::create_dir_all(&folder).map_err(|e| format!("output folder {}: {e}", folder.display()))?;
        free_target(&folder, &out_name)
    };
    let Some(fields) = job.as_object_mut() else {
        return Err("bad job".to_string());
    };
    fields.insert("cmd".into(), "run".into());
    fields.insert("id".into(), id.into());
    fields.insert("out".into(), out.to_string_lossy().to_string().into());

    send_to_worker(&app, &launch, &job).await?;
    Ok(StartedJob { id, out: out.to_string_lossy().to_string() })
}

/// Ends a worker on purpose (no "exit" event) and waits for it, so that its graphics card memory is free.
async fn end_worker(mut worker: Worker) {
    worker.quiet.store(true, Ordering::SeqCst);
    drop(worker.stdin);                           // the worker ends at the end of its input
    if tokio::time::timeout(Duration::from_secs(8), worker.child.wait()).await.is_err() {
        let _ = worker.child.kill().await;
    }
}

/// Sends a command, starting the worker first when it does not run (or runs another engine: that one is ended).
async fn send_to_worker(app: &AppHandle, launch: &Launch, job: &serde_json::Value) -> Result<(), String> {
    let mut guard = WORKER.lock().await;
    // the model of a SeedVR2 job (the "caption" command has a model of its own: that one does not count)
    let model = if launch.engine == "seedvr2" && job.get("cmd").and_then(|v| v.as_str()) == Some("run") {
        job.get("model").and_then(|v| v.as_str()).unwrap_or("").to_string()
    } else {
        String::new()
    };
    let alive = match guard.as_mut() {
        Some(worker) => {
            worker.key == launch.key
                && matches!(worker.child.try_wait(), Ok(None))
                && (model.is_empty() || worker.model.is_empty() || worker.model == model)
        }
        None => false,
    };
    if !alive {
        if let Some(old) = guard.take() {
            end_worker(old).await;
        }
        *guard = Some(start_worker(app, launch).await?);
    }
    let worker = guard.as_mut().ok_or_else(|| "the worker is not running".to_string())?;
    if !model.is_empty() {
        worker.model = model;
    }
    if let Err(error) = send(worker, job).await {
        *guard = None;
        return Err(error);
    }
    Ok(())
}

/// A description of the prepared photo (`input` from supir_prepare) by a vision-language model, for the caption.
/// Returns the id of the job; the answer comes as "supir-event" { event: "caption", caption, type, subject }.
#[tauri::command]
pub async fn supir_caption(
    app: AppHandle,
    supir_dir: String,
    upscaler_args: String,
    input: String,
    model: String,
) -> Result<u64, String> {
    let launch = supir_launch(&supir_dir, &upscaler_args)?;
    let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
    let job = serde_json::json!({ "cmd": "caption", "id": id, "photo": input, "model": model.trim() });
    send_to_worker(&app, &launch, &job).await?;
    Ok(id)
}

/// Stops the running job (between two steps of the sampler); the model stays loaded.
#[tauri::command]
pub async fn supir_stop() -> Result<(), String> {
    let mut guard = WORKER.lock().await;
    if let Some(worker) = guard.as_mut() {
        send(worker, &serde_json::json!({ "cmd": "stop" })).await?;
    }
    Ok(())
}

/// Ends the worker (frees the graphics card): the studio window was closed, or another upscaler needs the card.
pub async fn shutdown() {
    let taken = WORKER.lock().await.take();
    if let Some(worker) = taken {
        end_worker(worker).await;
    }
}

#[tauri::command]
pub async fn supir_shutdown() -> Result<(), String> {
    shutdown().await;
    let _ = std::fs::remove_dir_all(studio_temp().join("previews"));
    Ok(())
}

/// The worker is running (its model is loaded or loading).
#[tauri::command]
pub async fn supir_running() -> bool {
    let mut guard = WORKER.lock().await;
    matches!(guard.as_mut().map(|w| w.child.try_wait()), Some(Ok(None)))
}

/// Text of a .txt written next to a result (its settings), to load them again.
#[tauri::command]
pub async fn supir_read_text(path: String) -> Result<String, String> {
    if !path.to_ascii_lowercase().ends_with(".txt") {
        return Err("not a .txt file".to_string());
    }
    let meta = tokio::fs::metadata(&path).await.map_err(|e| format!("read: {e}"))?;
    if meta.len() > 1_000_000 {
        return Err("the file is too big".to_string());
    }
    tokio::fs::read_to_string(&path).await.map_err(|e| format!("read: {e}"))
}

/// The BPE merges of the CLIP tokenizer that splits the prompts for the text encoders of SUPIR (header line + merges),
/// so the studio can count the tokens of the caption and the positive prompt exactly.
#[tauri::command]
pub async fn supir_clip_merges(supir_dir: String, upscaler_args: String) -> Result<String, String> {
    let dir = resolve_dir(&supir_dir, &upscaler_args)?;
    tokio::task::spawn_blocking(move || read_clip_merges(&dir))
        .await
        .map_err(|e| e.to_string())?
}

const CLIP_MERGES: usize = 48894;

fn read_clip_merges(dir: &Path) -> Result<String, String> {
    let first_lines = |text: &str| text.lines().take(CLIP_MERGES + 1).collect::<Vec<_>>().join("\n");
    // the tokenizer of the first text encoder in the Hugging Face cache of the SUPIR folder (or HF_HOME)
    let mut homes = vec![dir.join("hf")];
    if let Ok(home) = std::env::var("HF_HOME") {
        homes.push(PathBuf::from(home));
    }
    for home in homes {
        let snapshots = home.join("hub").join("models--openai--clip-vit-large-patch14").join("snapshots");
        if let Ok(entries) = std::fs::read_dir(&snapshots) {
            for entry in entries.flatten() {
                if let Ok(text) = std::fs::read_to_string(entry.path().join("merges.txt")) {
                    return Ok(first_lines(&text));
                }
            }
        }
    }
    // open_clip (the second text encoder) has the same merges in its package
    let venv = dir.join("venv");
    let mut packages = vec![venv.join("Lib").join("site-packages")];
    if let Ok(entries) = std::fs::read_dir(venv.join("lib")) {
        packages.extend(entries.flatten().map(|entry| entry.path().join("site-packages")));
    }
    for package in packages {
        if let Ok(bytes) = std::fs::read(package.join("open_clip").join("bpe_simple_vocab_16e6.txt.gz")) {
            use std::io::Read;
            let mut text = String::new();
            flate2::read::GzDecoder::new(&bytes[..])
                .read_to_string(&mut text)
                .map_err(|e| format!("read: {e}"))?;
            return Ok(first_lines(&text));
        }
    }
    Err("the CLIP tokenizer was not found in the SUPIR folder".to_string())
}

/// Bytes of a picture made by the studio (a preview or a result): PNG files only.
#[tauri::command]
pub async fn supir_read_png(path: String) -> Result<tauri::ipc::Response, String> {
    if !path.to_ascii_lowercase().ends_with(".png") {
        return Err("not a PNG file".to_string());
    }
    let bytes = tokio::fs::read(&path).await.map_err(|e| format!("read: {e}"))?;
    Ok(tauri::ipc::Response::new(bytes))
}
