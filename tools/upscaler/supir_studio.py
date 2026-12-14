"""SUPIR worker of Lap's Upscale studio: keeps SUPIR loaded in the graphics card and runs one job after another.

Lap starts it with the Python of the SUPIR environment (LapUpscaler\\supir\\venv) and talks to it through the pipes:

    stdin   one JSON line per command
            {"cmd": "run", "id": 1, "photo": "in.png", "out": "out.png", "crop": [x, y, w, h] or null, "variant": "Q",
             "scale": 3, "seed": 1234, "steps": 50, "cfg": 7.5, "cfg_start": 4.0, "control": 1.0, "stage1": -1,
             "churn": 5, "noise": 1.003, "color_fix": "Wavelet", "caption": "", "a_prompt": "...", "n_prompt": "...",
             "tiled": "auto", "max_mp": 16, "min_size": 1024, "info": "text written next to the result (optional)"}
            {"cmd": "stop"}   stops the running job between two steps
            end of input       the worker ends (Lap quit or the studio was closed)
    stdout  events, one JSON line each after the marker "@@LAP " (everything else is output of the libraries):
            {"event": "ready"}
            {"id": 1, "event": "phase", "phase": "loading" | "variant" | "preparing" | "decoding" | "saving"}
            {"id": 1, "event": "progress", "step": 3, "total": 50}
            {"id": 1, "event": "done", "path": "out.png", "width": 3072, "height": 3072, "seconds": 41.5}
            {"id": 1, "event": "cancelled"}
            {"id": 1, "event": "error", "error": "..."}

"crop" makes a preview: only that part of the photo (in pixels of the photo) is enlarged, with a margin around it that
is cut off again, at exactly the scale (and the working size, see min_size) of the whole photo, so it looks like the
same place of the whole result. The noise of the seed is different for a part, so small details can differ.
"""
import copy
import json
import os
import queue
import sys
import threading
import time
import traceback
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE / "SUPIR-master"
os.environ.setdefault("HF_HOME", str(HERE / "hf"))
os.environ.setdefault("PYTORCH_CUDA_ALLOC_CONF", "expandable_segments:True")
sys.path.insert(0, str(REPO))
os.chdir(REPO)

OUT = sys.stdout
sys.stdout = sys.stderr          # prints of the libraries must not mix with the events


def emit(event: dict) -> None:
    OUT.write("@@LAP " + json.dumps(event, ensure_ascii=False) + "\n")
    OUT.flush()


import torch  # noqa: E402
from omegaconf import OmegaConf  # noqa: E402
from PIL import Image  # noqa: E402

from SUPIR.util import PIL2Tensor, Tensor2PIL, convert_dtype, create_SUPIR_model, load_state_dict  # noqa: E402
from sgm.modules.diffusionmodules import sampling as sampling_module  # noqa: E402

CONFIG = "options/SUPIR_v0.yaml"
HARD_MAX_MP = 16.5
TILED_FROM_MP = 4.0
PREVIEW_WHOLE_EDGE = 2304         # a preview up to this working edge is sampled whole (fits 24 GB)
TILE_LATENT = 128                 # tiles of the tiled sampler (in latent pixels, x8 in the picture)
CANCEL = threading.Event()
CURRENT = {"id": 0}


class Cancelled(Exception):
    pass


# Progress and stopping: every sampler walks the steps through get_sigma_gen.
def _patch_progress() -> None:
    for cls in vars(sampling_module).values():
        if isinstance(cls, type) and "get_sigma_gen" in cls.__dict__:
            original = cls.__dict__["get_sigma_gen"]

            def counted(self, num_sigmas, _original=original):
                total = num_sigmas - 1
                for step, index in enumerate(_original(self, num_sigmas)):
                    if CANCEL.is_set():
                        raise Cancelled()
                    emit({"id": CURRENT["id"], "event": "progress", "step": step, "total": total})
                    yield index
                emit({"id": CURRENT["id"], "event": "phase", "phase": "decoding"})
            cls.get_sigma_gen = counted


_patch_progress()


class Supir:
    def __init__(self) -> None:
        self.model = None
        self.sign = ""
        self.plain = None
        self.tiled = None
        self.checkpoints = {}
        self.config = OmegaConf.load(CONFIG)

    def ensure(self, sign: str, job_id: int) -> None:
        if self.model is None:
            emit({"id": job_id, "event": "phase", "phase": "loading"})
            model = create_SUPIR_model(CONFIG, SUPIR_sign=sign)
            model = model.half()
            model.init_tile_vae(encoder_tile_size=512, decoder_tile_size=64)
            model.ae_dtype = convert_dtype("bf16")
            model.model.dtype = convert_dtype("fp16")
            self.model = model.to("cuda:0")
            self.sign = sign
            self.plain = copy.deepcopy(self.model.sampler_config)
            tiled = copy.deepcopy(self.model.sampler_config)
            tiled.target = "sgm.modules.diffusionmodules.sampling.TiledRestoreEDMSampler"
            tiled.params.tile_size = TILE_LATENT
            tiled.params.tile_stride = TILE_LATENT // 2
            self.tiled = tiled
        elif sign != self.sign:
            # Q and F differ only in the SUPIR weights: they are loaded over the model (kept in the RAM for the next switch).
            emit({"id": job_id, "event": "phase", "phase": "variant"})
            if sign not in self.checkpoints:
                path = self.config.SUPIR_CKPT_Q if sign == "Q" else self.config.SUPIR_CKPT_F
                self.checkpoints[sign] = load_state_dict(path)
            self.model.load_state_dict(self.checkpoints[sign], strict=False)
            self.sign = sign
            torch.cuda.empty_cache()

    def use_sampler(self, tiled: bool) -> None:
        self.model.sampler_config = copy.deepcopy(self.tiled if tiled else self.plain)


SUPIR = Supir()


def run(job: dict) -> None:
    job_id = int(job.get("id", 0))
    CURRENT["id"] = job_id
    began = time.time()
    sign = "F" if str(job.get("variant", "Q")).upper() == "F" else "Q"
    SUPIR.ensure(sign, job_id)
    emit({"id": job_id, "event": "phase", "phase": "preparing"})

    image = Image.open(job["photo"]).convert("RGB")
    width, height = image.size
    scale = float(job.get("scale", 2))
    max_mp = min(float(job.get("max_mp", 16)), HARD_MAX_MP)
    if width * height * scale * scale > max_mp * 1e6:
        scale = (max_mp * 1e6 / (width * height)) ** 0.5
    min_size = int(job.get("min_size", 1024))
    # The working size of the whole photo: SUPIR works with the shorter side at min_size at least.
    short = min(width, height) * scale
    work = scale * max(1.0, min_size / short) if short > 0 else scale
    out_pixels = round(width * scale) * round(height * scale)
    tiled_mode = str(job.get("tiled", "auto"))
    tiled = tiled_mode == "yes" or (tiled_mode == "auto" and out_pixels > TILED_FROM_MP * 1e6)

    crop = job.get("crop")
    if crop:
        x, y, w, h = (int(round(v)) for v in crop)
        x = max(0, min(x, width - 1))
        y = max(0, min(y, height - 1))
        w = max(8, min(w, width - x))
        h = max(8, min(h, height - y))
        margin = max(8, int(round(96 / work)))
        ex0, ey0 = max(0, x - margin), max(0, y - margin)
        ex1, ey1 = min(width, x + w + margin), min(height, y + h + margin)
        part = image.crop((ex0, ey0, ex1, ey1))
        low, _, _ = PIL2Tensor(part, upsacle=work, min_size=0)
        out_w, out_h = round((ex1 - ex0) * scale), round((ey1 - ey0) * scale)
        # A preview is sampled whole: tiles of 1024 px overlap by half, so a part of 1.2k px would cost four tiles
        # (about three times the time) for the same look; only a really big part needs them.
        tiled = tiled_mode == "yes" or (tiled_mode == "auto" and max(low.shape[1], low.shape[2]) > PREVIEW_WHOLE_EDGE)
        tiled = tiled and min(low.shape[1], low.shape[2]) >= TILE_LATENT * 8
    else:
        low, out_h, out_w = PIL2Tensor(image, upsacle=scale, min_size=min_size)
    low = low.unsqueeze(0).to("cuda:0")[:, :3, :, :]
    SUPIR.use_sampler(tiled)

    cfg = float(job.get("cfg", 7.5 if sign == "Q" else 4.0))
    cfg_start = float(job.get("cfg_start", 4.0 if sign == "Q" else 1.0))
    with torch.no_grad():
        samples = SUPIR.model.batchify_sample(
            low, [str(job.get("caption", ""))], num_steps=int(job.get("steps", 50)),
            restoration_scale=float(job.get("stage1", -1)), s_churn=float(job.get("churn", 5)),
            s_noise=float(job.get("noise", 1.003)), cfg_scale=cfg, control_scale=float(job.get("control", 1.0)),
            seed=int(job.get("seed", 1234)), num_samples=1, p_p=str(job.get("a_prompt", "")),
            n_p=str(job.get("n_prompt", "")), color_fix_type=str(job.get("color_fix", "Wavelet")),
            use_linear_CFG=True, use_linear_control_scale=False, cfg_scale_start=cfg_start, control_scale_start=0.0)
    emit({"id": job_id, "event": "phase", "phase": "saving"})
    result = Tensor2PIL(samples[0], out_h, out_w)
    del samples, low
    if crop:
        left, top = round((x - ex0) * scale), round((y - ey0) * scale)
        result = result.crop((left, top, left + round(w * scale), top + round(h * scale)))
    target = Path(job["out"])
    target.parent.mkdir(parents=True, exist_ok=True)
    temp = target.with_name(target.stem + ".part.png")
    result.save(temp, format="PNG", compress_level=1 if crop else 4)
    os.replace(temp, target)
    info = job.get("info")
    if info and not crop:
        target.with_suffix(".txt").write_text(str(info), encoding="utf-8")
    emit({"id": job_id, "event": "done", "path": str(target), "width": result.width, "height": result.height,
          "scale": round(scale, 4), "tiled": tiled, "seconds": round(time.time() - began, 1)})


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


def main() -> int:
    if not torch.cuda.is_available():
        emit({"event": "error", "error": "CUDA is not available"})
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
            run(job)
        except Cancelled:
            emit({"id": job_id, "event": "cancelled"})
        except torch.cuda.OutOfMemoryError:
            emit({"id": job_id, "event": "error", "error": "not enough video memory (try a smaller scale or tiled sampling)"})
        except Exception as error:  # noqa: BLE001
            traceback.print_exc()
            emit({"id": job_id, "event": "error", "error": f"{type(error).__name__}: {error}"})
        finally:
            torch.cuda.empty_cache()


if __name__ == "__main__":
    sys.exit(main())
