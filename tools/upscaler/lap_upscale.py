"""Upscaler for Lap: enlarges one photo with a PyTorch model through spandrel (Real-ESRGAN, DAT, HAT, SwinIR, ...).

Lap runs it once per photo, so the command line is the whole interface:

    python lap_upscale.py -i input.png -o output.png -m 4xRealWebPhoto_v4_dat2 --model-dir C:\\LapUpscaler\\models -s 4 -g 0

-m  model file (full path) or a name; a name is looked up in --model-dir (and in the "models" folder next to
    this script) with the extensions .safetensors, .pth, .pt, .ckpt
-s  wanted scale; when the model has another scale the result is resized to it
-g  index of the CUDA card (nvidia-smi numbers them); empty / "cpu" = processor
Needs: torch (CUDA build), spandrel, pillow, numpy. See README.md in this folder.

The model name "seedvr2-3b" does not use spandrel: it runs SeedVR2 (a diffusion model that also invents detail,
much better for people, plastic-looking on some graphics) through seedvr2_run.py as a subprocess, once per photo,
with a limit of output pixels and a guard that makes a lack of video memory an error instead of a frozen PC.
Its files are looked up in --seedvr2-dir (default "seedvr2" next to this script): "repo" (the SeedVR2 program,
numz/ComfyUI-SeedVR2_VideoUpscaler) and "models" (downloaded by it on the first use, about 8 GB).

Server mode (what Lap uses when "Keep the upscaler running" is on):

    python lap_upscale.py --server --idle-minutes 10

reads one JSON line per photo from stdin, {"id": 1, "args": ["-i", "in.png", "-o", "out.png", "-m", ...]} (the same
arguments as above), and answers with one JSON line, {"id": 1, "ok": true} or {"id": 1, "ok": false, "error": "..."}.
The models stay loaded between photos (at most MAX_LOADED_MODELS), so a photo does not pay for the start of
Python and the loading of the model; the video memory used for the work itself is released after every photo.
The program ends when stdin is closed (Lap quit) or after --idle-minutes without a job (0 = never).
"""
from __future__ import annotations

import argparse
import atexit
import gc
import json
import math
import os
import re
import subprocess
import sys
import tempfile
import threading
from pathlib import Path

import numpy as np

MODEL_EXTENSIONS = (".safetensors", ".pth", ".pt", ".ckpt")
MAX_LOADED_MODELS = 3
SEEDVR2_MODELS = {
    "seedvr2-3b": "seedvr2_ema_3b_fp16.safetensors",
    # 7B: about 2.5x bigger (16.5 GB in fp16), more detail; "sharp" is the variant with a sharper result,
    # "fp8" the same model in half the size (and video memory) for a small loss
    "seedvr2-7b": "seedvr2_ema_7b_fp16.safetensors",
    "seedvr2-7b-sharp": "seedvr2_ema_7b_sharp_fp16.safetensors",
    "seedvr2-7b-fp8": "seedvr2_ema_7b_fp8_e4m3fn_mixed_block35_fp16.safetensors",
    "seedvr2-7b-sharp-fp8": "seedvr2_ema_7b_sharp_fp8_e4m3fn_mixed_block35_fp16.safetensors",
}
SERVER_MODE = False          # set by serve(): SeedVR2 then keeps a worker process (and its models) between photos
SEEDVR2_WORKER: dict = {}   # "proc" and "key" of the running worker
SEEDVR2_TIMEOUT_SECONDS = 540   # a little less than the limit of Lap (600 s), so that the error comes from here


def split_seedvr2(model: str, default_seed: int = 42, default_swap: int = 0):
    """"seedvr2-7b#7~16g3" -> ("seedvr2-7b", 7, 16, 3.0): a SeedVR2 model name may carry its own seed (#, a different
    seed gives a different, equally valid result), the number of transformer blocks kept in the system memory (~,
    saves video memory, costs time) and film grain added to the result (g, standard deviation in 8-bit levels), in any
    order. Every name has its own cached result in Lap, so they can be compared.
    Returns (None, 0, 0, 0.0) when the name is not a SeedVR2 model."""
    text = model.strip().lower()
    for name in sorted(SEEDVR2_MODELS, key=len, reverse=True):
        if not text.startswith(name):
            continue
        rest = text[len(name):]
        if not re.fullmatch(r"(?:[#~]\d+|g\d+(?:\.\d+)?)*", rest):
            continue
        seed = re.search(r"#(\d+)", rest)
        swap = re.search(r"~(\d+)", rest)
        grain = re.search(r"g(\d+(?:\.\d+)?)", rest)
        return (name, int(seed.group(1)) if seed else default_seed, int(swap.group(1)) if swap else default_swap,
                float(grain.group(1)) if grain else 0.0)
    return None, 0, 0, 0.0


def find_model(name: str, model_dir: str) -> Path:
    direct = Path(name)
    if direct.is_file():
        return direct
    folders = [Path(model_dir)] if model_dir else []
    folders.append(Path(__file__).resolve().parent / "models")
    for folder in folders:
        for extension in ("",) + MODEL_EXTENSIONS:
            candidate = folder / (name + extension)
            if candidate.is_file():
                return candidate
    raise FileNotFoundError(f"model '{name}' not found (looked in: {', '.join(str(f) for f in folders)})")


def upscale_tiled(image: np.ndarray, run_tile, scale: int, tile: int, pad: int) -> np.ndarray:
    """image: H x W x 3 float32 in 0..1. run_tile(patch) returns the patch enlarged `scale` times.
    The photo is cut into tiles; every tile is processed with `pad` extra pixels around it, which are cut off
    again, so the seams between tiles do not show."""
    height, width = image.shape[:2]
    out = np.empty((height * scale, width * scale, 3), dtype=np.float32)
    for top in range(0, height, tile):
        for left in range(0, width, tile):
            bottom = min(top + tile, height)
            right = min(left + tile, width)
            y0, y1 = max(top - pad, 0), min(bottom + pad, height)
            x0, x1 = max(left - pad, 0), min(right + pad, width)
            result = run_tile(image[y0:y1, x0:x1])
            cy, cx = (top - y0) * scale, (left - x0) * scale
            out[top * scale:bottom * scale, left * scale:right * scale] = \
                result[cy:cy + (bottom - top) * scale, cx:cx + (right - left) * scale]
    return out


def blur_separable(plane: np.ndarray, sigma: float) -> np.ndarray:
    """Gaussian blur of a 2-D float array without scipy (separable, edges replicated)."""
    radius = max(int(sigma * 3 + 0.5), 1)
    offsets = np.arange(-radius, radius + 1, dtype=np.float32)
    kernel = np.exp(-(offsets ** 2) / (2 * sigma * sigma))
    kernel /= kernel.sum()
    for axis in (0, 1):
        padded = np.pad(plane, [(radius, radius) if a == axis else (0, 0) for a in (0, 1)], mode="edge")
        size = plane.shape[axis]
        total = np.zeros_like(plane)
        for k, weight in enumerate(kernel):
            total += weight * (padded[k:k + size, :] if axis == 0 else padded[:, k:k + size])
        plane = total
    return plane


def _running_extreme(image: np.ndarray, radius: int, combine) -> np.ndarray:
    """Minimum / maximum of every pixel's (2*radius+1)^2 neighbourhood (separable, edges replicated)."""
    for axis in (0, 1):
        pad = [(radius, radius) if a == axis else (0, 0) for a in (0, 1, 2)]
        padded = np.pad(image, pad, mode="edge")
        size = image.shape[axis]
        take = (lambda k: padded[k:k + size]) if axis == 0 else (lambda k: padded[:, k:k + size])
        image = take(0)
        for k in range(1, 2 * radius + 1):
            image = combine(image, take(k))
    return image


def limit_overshoot(result: np.ndarray, plain: np.ndarray, radius: int, margin: int) -> np.ndarray:
    """result, plain: H x W x 3 uint8 (the model output and the plainly enlarged original of the same size).
    The model draws edges with a halo (a bright line on the bright side, a dark one on the dark side). Nothing
    in the result may be brighter / darker than the plain enlargement is anywhere within `radius` pixels, plus
    `margin` levels. Halos are cut off; texture inside the surfaces stays untouched."""
    low = _running_extreme(plain, radius, np.minimum).astype(np.int16) - margin
    high = _running_extreme(plain, radius, np.maximum).astype(np.int16) + margin
    return np.clip(result.astype(np.int16), low, high).astype(np.uint8)


def add_grain(picture: np.ndarray, strength: float, size: float) -> np.ndarray:
    """picture: H x W x 3 float32 in 0..255. Adds luminance grain with a standard deviation of `strength`
    levels, softened by `size` (pixels) and weaker in deep shadows and highlights, as film grain is.
    The seed is fixed, so the same photo always gets the same grain."""
    rng = np.random.default_rng(12345)
    noise = rng.standard_normal(picture.shape[:2]).astype(np.float32)
    if size > 0.3:
        noise = blur_separable(noise, size)
        noise /= max(float(noise.std()), 1e-6)       # blurring lowers the amplitude; restore it
    luma = picture.mean(axis=2) / 255.0
    weight = 0.35 + 0.65 * 4.0 * luma * (1.0 - luma)
    return picture + (noise * weight * strength)[:, :, None]


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description="Upscale a photo for Lap")
    parser.add_argument("-i", "--input", required=True)
    parser.add_argument("-o", "--output", required=True)
    parser.add_argument("-m", "--model", required=True)
    parser.add_argument("--model-dir", default="")
    parser.add_argument("-s", "--scale", type=int, default=0)
    parser.add_argument("-g", "--gpu", default="0")
    parser.add_argument("--tile", type=int, default=384, help="tile size in input pixels (smaller = less video memory)")
    parser.add_argument("--pad", type=int, default=32, help="overlap around a tile, cut off after processing")
    parser.add_argument("--half", action="store_true", help="16-bit calculation: faster, a little less exact")
    parser.add_argument("--blend", type=float, default=0.0,
                        help="0..1: share of the plainly enlarged original mixed into the result (brings back natural texture)")
    parser.add_argument("--limit", type=int, default=-1,
                        help="cut halos at edges: margin in 8-bit levels over the local range of the plain enlargement "
                             "(-1 = off, 0 = strict, 8-20 = softer)")
    parser.add_argument("--limit-radius", type=int, default=0,
                        help="neighbourhood radius for --limit in output pixels (0 = the scale factor)")
    parser.add_argument("--sharpen", type=float, default=0.0,
                        help="unsharp mask strength in percent (0 = off, 50-100 is moderate)")
    parser.add_argument("--sharpen-radius", type=float, default=1.2, help="unsharp mask radius in output pixels")
    parser.add_argument("--grain", type=float, default=0.0,
                        help="film grain: standard deviation in 8-bit levels (0 = off, 2-5 is subtle)")
    parser.add_argument("--grain-size", type=float, default=0.8, help="softness of the grain in output pixels")
    parser.add_argument("--seedvr2-dir", default="",
                        help="folder with 'repo' and 'models' of SeedVR2 (default: 'seedvr2' next to this script)")
    parser.add_argument("--seedvr2-max-mp", type=float, default=16.0,
                        help="SeedVR2: most output megapixels (about 0.6 GB of video memory per megapixel; 0 = no limit)")
    parser.add_argument("--seedvr2-seed", type=int, default=42,
                        help="SeedVR2: random seed (a model name can carry its own: seedvr2-7b#7)")
    parser.add_argument("--seedvr2-swap", type=int, default=0,
                        help="SeedVR2: transformer blocks kept in the system memory while working (0 = none, up to 36 "
                             "for 7B); saves video memory, costs time")
    parser.add_argument("--seedvr2-memory", type=float, default=0.9,
                        help="SeedVR2: share of the video memory the program may take (0 = no guard)")
    return parser


def load_model(args, torch, device, loaded: dict) -> dict:
    """Returns the model with its properties; `loaded` keeps the recently used ones between photos."""
    from spandrel import ImageModelDescriptor, ModelLoader

    model_path = find_model(args.model, args.model_dir)
    wants_half = bool(args.half) and device.type == "cuda"
    key = (str(model_path.resolve()), str(device), wants_half)
    entry = loaded.pop(key, None)            # re-inserted below: the dict is ordered by last use
    if entry is None:
        model = ModelLoader().load_from_file(str(model_path))
        if not isinstance(model, ImageModelDescriptor):
            raise RuntimeError("the model is not an image-to-image model")
        model.to(device).eval()
        use_half = wants_half and model.supports_half
        if use_half:
            model.half()
        requirements = getattr(model, "size_requirements", None)
        entry = {
            "model": model,
            "dtype": torch.float16 if use_half else torch.float32,
            "scale": int(model.scale),
            "multiple": max(int(getattr(requirements, "multiple_of", 1) or 1), 1),
            "minimum": int(getattr(requirements, "minimum", 0) or 0),
            "square": bool(getattr(requirements, "square", False)),
        }
    loaded[key] = entry
    while len(loaded) > MAX_LOADED_MODELS:
        loaded.pop(next(iter(loaded)))
    return entry


def release_memory() -> None:
    """Gives the video memory of the finished work back (the loaded models stay)."""
    gc.collect()
    if "torch" in sys.modules:
        torch = sys.modules["torch"]
        if torch.cuda.is_available():
            torch.cuda.empty_cache()


def stop_seedvr2_worker() -> None:
    proc = SEEDVR2_WORKER.pop("proc", None)
    SEEDVR2_WORKER.pop("key", None)
    if proc is None:
        return
    try:
        proc.stdin.close()                       # the worker ends when its stdin is closed
        proc.wait(timeout=10)
    except Exception:
        try:
            proc.kill()
        except Exception:
            pass


atexit.register(stop_seedvr2_worker)


def ask_seedvr2_worker(runner: Path, repo: Path, fraction: float, gpu: str, argv: list) -> dict:
    """Sends one photo to the SeedVR2 worker (started on the first use) and returns its reply."""
    # another SeedVR2 model (3B <-> 7B) gets its own worker, so the models of the other one are freed
    dit = argv[argv.index("--dit_model") + 1] if "--dit_model" in argv else ""
    swap = argv[argv.index("--blocks_to_swap") + 1] if "--blocks_to_swap" in argv else ""
    key = (str(repo), fraction, gpu, dit, swap)
    for attempt in (1, 2):
        fresh = False
        proc = SEEDVR2_WORKER.get("proc")
        if proc is None or proc.poll() is not None or SEEDVR2_WORKER.get("key") != key:
            stop_seedvr2_worker()
            proc = subprocess.Popen(
                [sys.executable, str(runner), "--worker", str(repo), str(fraction), gpu],
                cwd=str(repo), stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                text=True, encoding="utf-8", env=dict(os.environ, PYTHONIOENCODING="utf-8", PYTHONUTF8="1"),
                creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
            SEEDVR2_WORKER["proc"], SEEDVR2_WORKER["key"] = proc, key
            fresh = True
        answer: dict = {}

        def read_reply() -> None:
            try:
                answer["line"] = proc.stdout.readline()
            except Exception:
                answer["line"] = ""

        reader = threading.Thread(target=read_reply, daemon=True)
        reader.start()
        try:
            proc.stdin.write(json.dumps({"id": attempt, "argv": argv}) + "\n")
            proc.stdin.flush()
        except Exception:
            answer["line"] = ""
        reader.join(SEEDVR2_TIMEOUT_SECONDS)
        if reader.is_alive():
            stop_seedvr2_worker()
            raise RuntimeError("SeedVR2 did not finish in time")
        line = answer.get("line", "")
        if line:
            reply = json.loads(line)
            if not reply.get("ok"):
                stop_seedvr2_worker()            # a failed run (out of memory, ...) can leave the models in a bad state
            return reply
        stop_seedvr2_worker()
        if fresh:
            return {"ok": False, "error": "the SeedVR2 worker ended unexpectedly"}
        # an old worker had died (e.g. killed): start a new one once
    return {"ok": False, "error": "the SeedVR2 worker ended unexpectedly"}


def run_seedvr2(args, loaded: dict) -> None:
    """Enlarges the photo with SeedVR2 in a subprocess. sharpen / grain / blend / limit do not apply to it."""
    from PIL import Image

    gpu = str(args.gpu).strip().lower()
    if gpu in ("", "cpu"):
        raise RuntimeError("SeedVR2 needs a CUDA video card (set the GPU index in the settings)")
    base = Path(args.seedvr2_dir) if args.seedvr2_dir else Path(__file__).resolve().parent / "seedvr2"
    repo, models = base / "repo", base / "models"
    runner = Path(__file__).resolve().parent / "seedvr2_run.py"
    if not (repo / "inference_cli.py").is_file():
        raise FileNotFoundError(f"SeedVR2 program not found: {repo / 'inference_cli.py'}")
    if not runner.is_file():
        raise FileNotFoundError(f"missing {runner}")

    with Image.open(args.input) as source:
        width, height = source.size
        photo = source.convert("RGB")
        scale = args.scale if args.scale > 0 else 4
        factor = float(scale)
        if args.seedvr2_max_mp > 0:
            pixels = width * height * factor * factor
            if pixels > args.seedvr2_max_mp * 1e6:
                factor = math.sqrt(args.seedvr2_max_mp * 1e6 / (width * height))
        if factor < 1.25:
            raise RuntimeError(f"the photo is too large for SeedVR2 (limit {args.seedvr2_max_mp:g} megapixels of output)")
        short_side = int(round(min(width, height) * factor))
        long_side = int(round(max(width, height) * factor))

        # a model resident in this process (server mode) would take video memory SeedVR2 needs
        loaded.clear()
        release_memory()

        output = Path(args.output)
        output.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(prefix="seedvr2_", dir=str(output.parent)) as work:
            source_png = Path(work) / "input.png"
            photo.save(source_png, format="PNG", compress_level=1)
            result = Path(work) / "output.png"
            cli_args = [
                str(source_png), "--output", str(result), "--output_format", "png",
                "--dit_model", SEEDVR2_MODELS[split_seedvr2(args.model)[0]], "--model_dir", str(models),
                "--resolution", str(short_side), "--max_resolution", str(long_side),
                "--batch_size", "1", "--cuda_device", gpu, "--color_correction", "lab",
                "--seed", str(split_seedvr2(args.model, args.seedvr2_seed, args.seedvr2_swap)[1]),
                "--vae_encode_tiled", "--vae_decode_tiled",
                "--dit_offload_device", "cpu", "--vae_offload_device", "cpu",
            ]
            swap = split_seedvr2(args.model, args.seedvr2_seed, args.seedvr2_swap)[2]
            if swap > 0:
                cli_args += ["--blocks_to_swap", str(swap)]
            failure = ""
            if SERVER_MODE:
                reply = ask_seedvr2_worker(runner, repo, args.seedvr2_memory, gpu, cli_args)
                if not reply.get("ok") or not result.is_file():
                    failure = str(reply.get("error") or "SeedVR2 produced no output")
            else:
                command = [sys.executable, str(runner), str(repo), str(args.seedvr2_memory)] + cli_args
                env = dict(os.environ, PYTHONIOENCODING="utf-8", PYTHONUTF8="1")
                # stdin=DEVNULL: a child that inherits a pipe another thread is reading would block while Windows starts it
                run = subprocess.run(command, cwd=str(repo), env=env, capture_output=True, text=True,
                                     encoding="utf-8", errors="replace", timeout=SEEDVR2_TIMEOUT_SECONDS,
                                     stdin=subprocess.DEVNULL, creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
                if run.returncode != 0 or not result.is_file():
                    text = (run.stderr or "") + "\n" + (run.stdout or "")
                    tail = " | ".join(line.strip() for line in text.strip().splitlines()[-6:] if line.strip())
                    failure = f"code {run.returncode}: {tail[-600:]}"
            if failure:
                if "out of memory" in failure.lower():
                    raise RuntimeError(f"SeedVR2 ran out of video memory ({short_side}x{long_side} px output; "
                                       f"lower --seedvr2-max-mp)")
                raise RuntimeError(f"SeedVR2 failed ({failure})")
            grain = split_seedvr2(args.model)[3]
            if grain > 0:
                with Image.open(result) as enlarged:
                    grained = add_grain(np.asarray(enlarged.convert("RGB"), dtype=np.float32), grain, args.grain_size)
                Image.fromarray((np.clip(grained, 0, 255) + 0.5).astype(np.uint8)).save(output, format="PNG", compress_level=1)
            else:
                os.replace(result, output)


def run_job(args, loaded: dict) -> None:
    if split_seedvr2(args.model)[0]:
        run_seedvr2(args, loaded)
        return

    import torch
    from PIL import Image

    gpu = str(args.gpu).strip().lower()
    if gpu in ("", "cpu") or not torch.cuda.is_available():
        device = torch.device("cpu")
    else:
        device = torch.device(f"cuda:{int(gpu)}")

    entry = load_model(args, torch, device, loaded)
    model = entry["model"]
    dtype = entry["dtype"]
    model_scale = entry["scale"]
    multiple, minimum, square = entry["multiple"], entry["minimum"], entry["square"]

    def run_tile(patch: np.ndarray) -> np.ndarray:
        height, width = patch.shape[:2]
        tensor = torch.from_numpy(np.ascontiguousarray(patch.transpose(2, 0, 1))).unsqueeze(0)
        target_h = max(-(-height // multiple) * multiple, minimum)
        target_w = max(-(-width // multiple) * multiple, minimum)
        if square:
            target_h = target_w = max(target_h, target_w)
        if (target_h, target_w) != (height, width):
            tensor = torch.nn.functional.pad(tensor, (0, target_w - width, 0, target_h - height), mode="replicate")
        with torch.no_grad():   # not inference_mode: DAT updates a cached tensor in place
            result = model(tensor.to(device, dtype))
        result = result[:, :, : height * model_scale, : width * model_scale]
        return result.float().clamp(0, 1).squeeze(0).permute(1, 2, 0).cpu().numpy()

    with Image.open(args.input) as source:
        photo = np.asarray(source.convert("RGB"), dtype=np.float32) / 255.0
    result = upscale_tiled(photo, run_tile, model_scale, max(args.tile, 64), max(args.pad, 0))
    picture = Image.fromarray((result * 255.0 + 0.5).astype(np.uint8))
    wanted = args.scale if args.scale > 0 else model_scale
    if wanted != model_scale:
        picture = picture.resize((photo.shape[1] * wanted, photo.shape[0] * wanted), Image.LANCZOS)
    blend = min(max(args.blend, 0.0), 1.0)
    plain = None
    if blend > 0 or args.limit >= 0:
        with Image.open(args.input) as source:
            plain = source.convert("RGB").resize(picture.size, Image.LANCZOS)
    if args.limit >= 0:
        radius = args.limit_radius if args.limit_radius > 0 else max(wanted, 2)
        picture = Image.fromarray(limit_overshoot(np.asarray(picture), np.asarray(plain), radius, args.limit))
    if blend > 0:
        picture = Image.fromarray(
            (np.asarray(picture, dtype=np.float32) * (1 - blend) + np.asarray(plain, dtype=np.float32) * blend + 0.5)
            .astype(np.uint8))
    if args.sharpen > 0:
        from PIL import ImageFilter
        picture = picture.filter(ImageFilter.UnsharpMask(radius=max(args.sharpen_radius, 0.1),
                                                         percent=int(args.sharpen), threshold=2))
    if args.grain > 0:
        grained = add_grain(np.asarray(picture, dtype=np.float32), args.grain, args.grain_size)
        picture = Image.fromarray((np.clip(grained, 0, 255) + 0.5).astype(np.uint8))
    picture.save(args.output, format="PNG", compress_level=1)


def serve(idle_minutes: float) -> int:
    import queue
    import threading

    global SERVER_MODE
    SERVER_MODE = True
    protocol = sys.stdout
    sys.stdout = sys.stderr                     # nothing a library prints may get into the protocol channel
    for stream, errors in ((sys.stdin, "strict"), (sys.stderr, "replace")):
        try:
            stream.reconfigure(encoding="utf-8", errors=errors)    # paths may contain any letters
        except Exception:
            pass

    lines: queue.Queue = queue.Queue()

    def read_stdin() -> None:
        for line in sys.stdin:
            lines.put(line)
        lines.put(None)                         # stdin closed: Lap is gone

    threading.Thread(target=read_stdin, daemon=True).start()
    parser = build_parser()
    loaded: dict = {}
    timeout = idle_minutes * 60 if idle_minutes > 0 else None
    while True:
        try:
            line = lines.get(timeout=timeout)
        except queue.Empty:
            return 0                            # idle for long enough: ending frees the video memory completely
        if line is None:
            return 0
        if not line.strip():
            continue
        job_id = None
        try:
            job = json.loads(line)
            job_id = job.get("id")
            run_job(parser.parse_args([str(a) for a in job["args"]]), loaded)
            reply = {"id": job_id, "ok": True}
        except (Exception, SystemExit) as error:
            message = str(error)
            if isinstance(error, SystemExit) and message in ("", "2"):
                message = "invalid arguments"   # argparse has written the details to stderr
            reply = {"id": job_id, "ok": False, "error": message or error.__class__.__name__}
        release_memory()
        protocol.write(json.dumps(reply) + "\n")
        protocol.flush()


def main() -> int:
    server = argparse.ArgumentParser(add_help=False)
    server.add_argument("--server", action="store_true")
    server.add_argument("--idle-minutes", type=float, default=0.0)
    known, _ = server.parse_known_args()
    if known.server:
        return serve(known.idle_minutes)
    args = build_parser().parse_args()
    run_job(args, {})
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception as error:  # Lap shows the last lines of stderr
        print(f"lap_upscale: {error}", file=sys.stderr)
        sys.exit(1)
