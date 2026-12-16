"""SeedVR2 worker of Lap's Upscale studio: keeps SeedVR2 loaded and runs one job after another.

Lap starts it with the Python of the upscaler (LapUpscaler\\venv, the one that runs lap_upscale.py) and talks to it through
the pipes, with the same events as supir_studio.py, so the studio window handles both engines in one way:

    python seedvr2_studio.py [<gpu index>] [<folder with repo\\ and models\\ of SeedVR2>]

    stdin   one JSON line per command
            {"cmd": "run", "id": 1, "photo": "in.png", "out": "out.png", "crop": [x, y, w, h] or null,
             "model": "seedvr2-7b-fp8", "scale": 2, "seed": 42, "max_mp": 26, "color_correction": "lab",
             "input_noise": 0, "latent_noise": 0, "grain": 0, "grain_size": 0.8,
             "blocks_to_swap": 0, "swap_io": false, "dit_offload": "cpu", "vae_offload": "cpu", "tensor_offload": "cpu",
             "memory": 0.9, "vae_encode_tiled": true, "vae_encode_tile_size": 1024, "vae_encode_tile_overlap": 128,
             "vae_decode_tiled": true, "vae_decode_tile_size": 1024, "vae_decode_tile_overlap": 128, "tile_debug": "false",
             "attention_mode": "sdpa", "compile_dit": false, "compile_vae": false, "compile_backend": "inductor",
             "compile_mode": "default", "compile_fullgraph": false, "compile_dynamic": false,
             "compile_cache_limit": 64, "compile_recompile_limit": 128, "info": "text written next to the result"}
            {"cmd": "stop"}   stops the running job at the next step of SeedVR2 (the models are loaded again after it)
            end of input       the worker ends (Lap quit or the studio was closed)
    stdout  events, one JSON line each after the marker "@@LAP " (everything else is output of the libraries):
            {"event": "ready"}
            {"id": 1, "event": "phase", "phase": "loading" | "preparing" | "encoding" | "upscaling" | "decoding" | "saving"}
            {"id": 1, "event": "progress", "phase": "encoding" | "decoding", "step": 3, "total": 12}   (tiles of the VAE)
            {"id": 1, "event": "done", "path": "out.png", "width": 3072, "height": 3072, "seconds": 41.5}
            {"id": 1, "event": "cancelled"}
            {"id": 1, "event": "error", "error": "..."}

"crop" makes a preview: only that part of the photo (in pixels of the photo) is enlarged, with a margin around it that
is cut off again, at exactly the scale of the whole photo. SeedVR2 takes one step, so a preview is quick; the colour
correction and the noise are computed for the part only, so a preview can differ a little from the same place of the
whole result.

The models (DiT and VAE) stay loaded between jobs while their settings stay the same; another model, another
BlockSwap / offload / attention / compile setting loads them again.
"""
import gc
import json
import math
import os
import queue
import re
import sys
import threading
import time
import traceback
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUT = sys.stdout
sys.stdout = sys.stderr          # prints of the libraries must not mix with the events

for _stream in (sys.stdin, sys.stderr):
    try:
        _stream.reconfigure(encoding="utf-8", errors="replace" if _stream is sys.stderr else "strict")
    except Exception:  # noqa: BLE001
        pass

GPU = sys.argv[1].strip() if len(sys.argv) > 1 else ""
BASE = Path(sys.argv[2]) if len(sys.argv) > 2 and sys.argv[2].strip() else HERE / "seedvr2"
REPO, MODELS = BASE / "repo", BASE / "models"
SEEDVR2_MODELS = {
    "seedvr2-3b": "seedvr2_ema_3b_fp16.safetensors",
    "seedvr2-7b": "seedvr2_ema_7b_fp16.safetensors",
    "seedvr2-7b-sharp": "seedvr2_ema_7b_sharp_fp16.safetensors",
    "seedvr2-7b-fp8": "seedvr2_ema_7b_fp8_e4m3fn_mixed_block35_fp16.safetensors",
    "seedvr2-7b-sharp-fp8": "seedvr2_ema_7b_sharp_fp8_e4m3fn_mixed_block35_fp16.safetensors",
}
CANCEL = threading.Event()
CURRENT = {"id": 0}
MARGIN_OUT = 96                  # margin of a preview around the part, in pixels of the result (cut off again)


def emit(event: dict) -> None:
    OUT.write("@@LAP " + json.dumps(event, ensure_ascii=False) + "\n")
    OUT.flush()


class Cancelled(Exception):
    pass


if GPU.isdigit():
    os.environ["CUDA_VISIBLE_DEVICES"] = GPU          # the chosen card is the only one, with the index 0, from here on
os.environ.setdefault("PYTORCH_CUDA_ALLOC_CONF", "expandable_segments:True")
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(REPO))
os.chdir(REPO)

import numpy as np  # noqa: E402
import torch  # noqa: E402
from PIL import Image  # noqa: E402

sys.argv = ["inference_cli.py", "--cuda_device", "0"]
import inference_cli  # noqa: E402  (heavy imports happen once, here)

RUNNER_CACHE: dict = {}
LOADED_KEY: list = [None]
KEEP = {"dit_device", "vae_device", "dit_offload_device", "vae_offload_device", "tensor_offload_device", "compute_dtype"}


# ---- progress and stopping: SeedVR2 reports its phases and VAE tiles through its logger ------------------------------
PHASES = (("Phase 1", "encoding"), ("Phase 2", "upscaling"), ("Phase 3", "decoding"), ("Phase 4", "postprocess"))
TILES = re.compile(r"(Encoding|Decoding) tiles? (\d+)(?:-\d+)? / (\d+)")


def _patch_logger() -> None:
    logger = type(inference_cli.debug)
    original = logger.log

    def log(self, message, *args, **kwargs):
        if CANCEL.is_set():
            raise Cancelled()
        try:
            text = str(message)
            for marker, phase in PHASES:
                if marker in text:
                    emit({"id": CURRENT["id"], "event": "phase", "phase": phase})
                    break
            else:
                found = TILES.search(text)
                if found:
                    emit({"id": CURRENT["id"], "event": "progress", "phase": found.group(1).lower()[:-3] + "ing",
                          "step": int(found.group(2)) - 1, "total": int(found.group(3))})
        except Exception:  # noqa: BLE001 - reporting must never break the work
            pass
        return original(self, message, *args, **kwargs)

    logger.log = log


_patch_logger()


def clean() -> None:
    ctx = RUNNER_CACHE.get("ctx")
    if isinstance(ctx, dict):
        for key in list(ctx.keys()):
            if key not in KEEP:
                del ctx[key]
    gc.collect()
    if torch.cuda.is_available():
        torch.cuda.empty_cache()


def forget_models() -> None:
    RUNNER_CACHE.clear()
    LOADED_KEY[0] = None
    gc.collect()
    if torch.cuda.is_available():
        torch.cuda.empty_cache()


def flag(job: dict, key: str, default: bool = False) -> bool:
    value = job.get(key, default)
    return value if isinstance(value, bool) else str(value).lower() in ("1", "true", "yes", "on")


def number(job: dict, key: str, default, cast=float, low=None, high=None):
    try:
        value = cast(job.get(key, default))
    except (TypeError, ValueError):
        value = default
    if low is not None:
        value = max(low, value)
    if high is not None:
        value = min(high, value)
    return value


def choice(job: dict, key: str, options, default: str) -> str:
    value = str(job.get(key, default))
    return value if value in options else default


def build_arguments(job: dict, source: Path, result: Path, short_side: int, long_side: int) -> list:
    model = str(job.get("model", "seedvr2-7b-fp8"))
    if model not in SEEDVR2_MODELS:
        raise ValueError(f"unknown SeedVR2 model {model}")
    argv = [
        str(source), "--output", str(result), "--output_format", "png",
        "--dit_model", SEEDVR2_MODELS[model], "--model_dir", str(MODELS),
        "--resolution", str(short_side), "--max_resolution", str(long_side),
        "--batch_size", "1", "--cuda_device", "0",
        "--seed", str(number(job, "seed", 42, int, 0, 2147483647)),
        "--color_correction", choice(job, "color_correction", ("lab", "wavelet", "wavelet_adaptive", "hsv", "adain", "none"), "lab"),
        "--input_noise_scale", str(number(job, "input_noise", 0.0, float, 0.0, 1.0)),
        "--latent_noise_scale", str(number(job, "latent_noise", 0.0, float, 0.0, 1.0)),
        "--dit_offload_device", choice(job, "dit_offload", ("none", "cpu"), "cpu"),
        "--vae_offload_device", choice(job, "vae_offload", ("none", "cpu"), "cpu"),
        "--tensor_offload_device", choice(job, "tensor_offload", ("none", "cpu"), "cpu"),
        "--attention_mode", choice(job, "attention_mode", ("sdpa", "flash_attn_2", "flash_attn_3", "sageattn_2", "sageattn_3"), "sdpa"),
        "--tile_debug", choice(job, "tile_debug", ("false", "encode", "decode"), "false"),
    ]
    swap = number(job, "blocks_to_swap", 0, int, 0, 36 if "7b" in model else 32)
    if swap > 0:
        if "--dit_offload_device" in argv and argv[argv.index("--dit_offload_device") + 1] == "none":
            argv[argv.index("--dit_offload_device") + 1] = "cpu"          # BlockSwap needs the DiT offloaded
        argv += ["--blocks_to_swap", str(swap)]
        if flag(job, "swap_io"):
            argv += ["--swap_io_components"]
    if flag(job, "vae_encode_tiled", True):
        argv += ["--vae_encode_tiled", "--vae_encode_tile_size", str(number(job, "vae_encode_tile_size", 1024, int, 64, 8192)),
                 "--vae_encode_tile_overlap", str(number(job, "vae_encode_tile_overlap", 128, int, 0, 2048))]
    if flag(job, "vae_decode_tiled", True):
        argv += ["--vae_decode_tiled", "--vae_decode_tile_size", str(number(job, "vae_decode_tile_size", 1024, int, 64, 8192)),
                 "--vae_decode_tile_overlap", str(number(job, "vae_decode_tile_overlap", 128, int, 0, 2048))]
    if flag(job, "compile_dit"):
        argv += ["--compile_dit"]
    if flag(job, "compile_vae"):
        argv += ["--compile_vae"]
    if flag(job, "compile_dit") or flag(job, "compile_vae"):
        argv += ["--compile_backend", choice(job, "compile_backend", ("inductor", "cudagraphs"), "inductor"),
                 "--compile_mode", choice(job, "compile_mode", ("default", "reduce-overhead", "max-autotune", "max-autotune-no-cudagraphs"), "default"),
                 "--compile_dynamo_cache_size_limit", str(number(job, "compile_cache_limit", 64, int, 1, 4096)),
                 "--compile_dynamo_recompile_limit", str(number(job, "compile_recompile_limit", 128, int, 1, 4096))]
        if flag(job, "compile_fullgraph"):
            argv += ["--compile_fullgraph"]
        if flag(job, "compile_dynamic"):
            argv += ["--compile_dynamic"]
    return argv


def models_key(argv: list) -> tuple:
    # what the loaded models depend on: another value loads them again
    wanted = ("--dit_model", "--blocks_to_swap", "--dit_offload_device", "--vae_offload_device", "--tensor_offload_device",
              "--attention_mode", "--compile_backend", "--compile_mode", "--compile_dynamo_cache_size_limit",
              "--compile_dynamo_recompile_limit")
    values = tuple(argv[argv.index(name) + 1] if name in argv else "" for name in wanted)
    flags = tuple(name in argv for name in ("--swap_io_components", "--compile_dit", "--compile_vae", "--compile_fullgraph", "--compile_dynamic"))
    return values + flags


def run(job: dict) -> None:
    job_id = int(job.get("id", 0))
    CURRENT["id"] = job_id
    began = time.time()
    emit({"id": job_id, "event": "phase", "phase": "preparing"})

    image = Image.open(job["photo"]).convert("RGB")
    width, height = image.size
    max_mp = number(job, "max_mp", 26.0, float, 0.5, 64.0)
    scale = number(job, "scale", 2.0, float, 1.0, 8.0)
    if width * height * scale * scale > max_mp * 1e6:
        scale = math.sqrt(max_mp * 1e6 / (width * height))
    if scale < 1.0:
        raise RuntimeError(f"the photo is too large for SeedVR2 (limit {max_mp:g} megapixels of output)")

    crop = job.get("crop")
    if crop:
        x, y, w, h = (int(round(v)) for v in crop)
        x = max(0, min(x, width - 1))
        y = max(0, min(y, height - 1))
        w = max(8, min(w, width - x))
        h = max(8, min(h, height - y))
        margin = max(8, int(math.ceil(MARGIN_OUT / scale)))
        ex0, ey0 = max(0, x - margin), max(0, y - margin)
        ex1, ey1 = min(width, x + w + margin), min(height, y + h + margin)
        part = image.crop((ex0, ey0, ex1, ey1))
    else:
        part = image
        ex0 = ey0 = 0
    out_w, out_h = round(part.width * scale), round(part.height * scale)
    short_side, long_side = min(out_w, out_h), max(out_w, out_h)

    target = Path(job["out"])
    target.parent.mkdir(parents=True, exist_ok=True)
    work = target.with_name(target.stem + ".work")
    work.mkdir(exist_ok=True)
    try:
        source = work / "input.png"
        result = work / "output.png"
        part.save(source, format="PNG", compress_level=1)
        argv = build_arguments(job, source, result, short_side, long_side)
        key = models_key(argv)
        if LOADED_KEY[0] is not None and LOADED_KEY[0] != key:
            forget_models()                               # other models or settings: load them again
        if LOADED_KEY[0] is None:
            emit({"id": job_id, "event": "phase", "phase": "loading"})
        LOADED_KEY[0] = key

        fraction = number(job, "memory", 0.9, float, 0.0, 1.0)
        if torch.cuda.is_available() and 0 < fraction < 1:
            torch.cuda.set_per_process_memory_fraction(fraction, 0)

        sys.argv = ["inference_cli.py"] + argv
        args = inference_cli.parse_arguments()
        # the point of the worker: models stay loaded between jobs (SeedVR2 can keep them only when they are offloaded)
        args.cache_dit = args.dit_offload_device not in (None, "none")
        args.cache_vae = args.vae_offload_device not in (None, "none")
        if not inference_cli.download_weight(dit_model=args.dit_model, vae_model=inference_cli.DEFAULT_VAE,
                                             model_dir=args.model_dir, debug=inference_cli.debug):
            raise RuntimeError("the SeedVR2 models are missing and could not be downloaded")
        inference_cli.process_single_file(args.input, args, ["0"], args.output, format_auto_detected=False,
                                          runner_cache=RUNNER_CACHE)
        if not result.is_file():
            raise RuntimeError("SeedVR2 produced no output")

        emit({"id": job_id, "event": "phase", "phase": "saving"})
        with Image.open(result) as enlarged:
            picture = enlarged.convert("RGB")
        if picture.size != (out_w, out_h):
            picture = picture.resize((out_w, out_h), Image.LANCZOS)   # a pixel or two of rounding
        grain = number(job, "grain", 0.0, float, 0.0, 30.0)
        if grain > 0:
            from lap_upscale import add_grain
            array = add_grain(np.asarray(picture, dtype=np.float32), grain, number(job, "grain_size", 0.8, float, 0.0, 10.0))
            picture = Image.fromarray((np.clip(array, 0, 255) + 0.5).astype(np.uint8))
        if crop:
            left, top = round((x - ex0) * scale), round((y - ey0) * scale)
            picture = picture.crop((left, top, left + round(w * scale), top + round(h * scale)))
        temp = target.with_name(target.stem + ".part.png")
        picture.save(temp, format="PNG", compress_level=1 if crop else 4)
        os.replace(temp, target)
    finally:
        for name in ("input.png", "output.png"):
            try:
                (work / name).unlink()
            except OSError:
                pass
        try:
            work.rmdir()
        except OSError:
            pass
    info = job.get("info")
    if info and not crop:
        target.with_suffix(".txt").write_text(str(info), encoding="utf-8")
    emit({"id": job_id, "event": "done", "path": str(target), "width": picture.width, "height": picture.height,
          "scale": round(scale, 4), "seconds": round(time.time() - began, 1)})


def read_commands(jobs: "queue.Queue") -> None:
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        try:
            command = json.loads(line)
        except ValueError:
            continue
        if command.get("cmd") == "stop":
            CANCEL.set()
        elif command.get("cmd") == "run":
            jobs.put(command)
    jobs.put(None)


AUTO_SWAP_BLOCKS = 16


def run_with_fallback(job: dict) -> None:
    """Runs a job; when the card runs out of memory with BlockSwap off, tries once more with BlockSwap on."""
    retry = False
    try:
        run(job)
    except Cancelled:
        raise
    except (Exception, SystemExit) as error:  # noqa: BLE001
        text = (str(error) + traceback.format_exc()).lower()
        if CANCEL.is_set() or "out of memory" not in text or int(job.get("blocks_to_swap") or 0) > 0:
            raise
        retry = True
    if retry:
        # outside of the except block: the failed run's tensors are no longer held by the traceback
        forget_models()
        clean()
        emit({"id": int(job.get("id", 0)), "event": "phase", "phase": "loading"})
        run(dict(job, blocks_to_swap=AUTO_SWAP_BLOCKS))


def main() -> int:
    if not torch.cuda.is_available():
        emit({"event": "error", "error": "CUDA is not available"})
        return 1
    if not (REPO / "inference_cli.py").is_file():
        emit({"event": "error", "error": f"SeedVR2 program not found: {REPO / 'inference_cli.py'}"})
        return 1
    jobs: "queue.Queue" = queue.Queue()
    threading.Thread(target=read_commands, args=(jobs,), daemon=True).start()
    emit({"event": "ready"})
    while True:
        job = jobs.get()
        if job is None:
            return 0
        CANCEL.clear()
        job_id = int(job.get("id", 0))
        try:
            run_with_fallback(job)
        except Cancelled:
            forget_models()                               # stopped inside SeedVR2: the models may be half moved
            emit({"id": job_id, "event": "cancelled"})
        except (Exception, SystemExit) as error:  # noqa: BLE001
            cancelled = CANCEL.is_set()
            text = traceback.format_exc()
            forget_models()                               # a failed run may leave the models half moved: start clean
            if cancelled:
                emit({"id": job_id, "event": "cancelled"})
                continue
            traceback.print_exc()
            message = str(error) or error.__class__.__name__
            if "out of memory" in (message + text).lower():
                message = ("not enough video memory (lower the megapixels, raise BlockSwap blocks, or offload the models "
                           "to the CPU): " + message[:200])
            emit({"id": job_id, "event": "error", "error": message[:500]})
        finally:
            try:
                clean()
            except Exception:  # noqa: BLE001
                pass


if __name__ == "__main__":
    sys.exit(main())
