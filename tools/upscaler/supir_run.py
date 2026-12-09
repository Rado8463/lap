"""SUPIR runner (outside Lap): enlarges one photo with SUPIR-v0Q and/or SUPIR-v0F for several seeds.

It is started by supir_test.py with the Python of the SUPIR environment (LapUpscaler\\supir\\venv). The model is loaded
once per variant and then used for every seed, the results are PNG files named
<photo>_SUPIR-v0Q#<seed>@<scale>.png in the output folder. LLaVA (the automatic caption) is not used; a caption can be
given with --caption.
"""
import argparse
import os
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE / "SUPIR-master"
os.environ.setdefault("HF_HOME", str(HERE / "hf"))            # CLIP models are downloaded here on the first run
os.environ.setdefault("PYTORCH_CUDA_ALLOC_CONF", "expandable_segments:True")
sys.path.insert(0, str(REPO))
os.chdir(REPO)

import torch  # noqa: E402
from PIL import Image  # noqa: E402

from SUPIR.util import PIL2Tensor, Tensor2PIL, convert_dtype, create_SUPIR_model  # noqa: E402

# Defaults of the authors (options/SUPIR_v0.yaml, default_setting): Q = quality, F = fidelity.
HARD_MAX_MP = 16.5
TILED_FROM_MP = 4.0
DEFAULTS = {"Q": {"cfg": 7.5, "cfg_start": 4.0}, "F": {"cfg": 4.0, "cfg_start": 1.0}}
A_PROMPT = ("Cinematic, High Contrast, highly detailed, taken using a Canon EOS R camera, hyper detailed photo - "
            "realistic maximum detail, 32k, Color Grading, ultra HD, extreme meticulous detailing, skin pore "
            "detailing, hyper sharpness, perfect without deformations.")
N_PROMPT = ("painting, oil painting, illustration, drawing, art, sketch, oil painting, cartoon, CG Style, 3D render, "
            "unreal engine, blurring, dirty, messy, worst quality, low quality, frames, watermark, signature, "
            "jpeg artifacts, deformed, lowres, over-smooth")


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--photo", required=True)
    parser.add_argument("--out", required=True)
    parser.add_argument("--variants", default="Q", help="Q, F or QF")
    parser.add_argument("--scale", type=float, default=2.0)
    parser.add_argument("--seeds", default="1234", help="comma separated")
    parser.add_argument("--steps", type=int, default=50)
    parser.add_argument("--cfg", type=float, default=None, help="s_cfg (default: 7.5 for Q, 4.0 for F)")
    parser.add_argument("--cfg-start", type=float, default=None, help="spt_linear_CFG (default: 4.0 for Q, 1.0 for F)")
    parser.add_argument("--control", type=float, default=1.0, help="s_stage2: how strongly the photo guides the result")
    parser.add_argument("--stage1", type=int, default=-1, help="s_stage1 (-1 = the full denoising encoder)")
    parser.add_argument("--churn", type=int, default=5)
    parser.add_argument("--noise", type=float, default=1.003)
    parser.add_argument("--color-fix", default="Wavelet", choices=["None", "AdaIn", "Wavelet"])
    parser.add_argument("--min-size", type=int, default=1024, help="the shorter side is worked at this size at least")
    parser.add_argument("--max-mp", type=float, default=16.0,
                        help="most output megapixels (the scale is reduced); above about 16.7 Mpx the VAE decoder "
                             "crashes (a tensor with more than 2^31 values), so the value is limited to %g" % HARD_MAX_MP)
    parser.add_argument("--tiled", default="auto", choices=["auto", "yes", "no"],
                        help="tiled sampling (the diffusion works on 1024 px tiles: much less video memory for big "
                             "outputs); auto = from %g Mpx of output" % TILED_FROM_MP)
    parser.add_argument("--caption", default="")
    parser.add_argument("--tile-vae", action="store_true", default=True)
    parser.add_argument("--no-tile-vae", dest="tile_vae", action="store_false")
    parser.add_argument("--encoder-tile", type=int, default=512)
    parser.add_argument("--decoder-tile", type=int, default=64)
    args = parser.parse_args()

    if not torch.cuda.is_available():
        raise SystemExit("CUDA is not available.")
    device = "cuda:0"
    photo = Path(args.photo)
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    seeds = [int(s) for s in args.seeds.replace(",", " ").split()]

    image = Image.open(photo)
    image = image.convert("RGB")
    width, height = image.size
    scale = args.scale
    max_mp = min(args.max_mp, HARD_MAX_MP)
    if width * height * scale * scale > max_mp * 1e6:
        scale = (max_mp * 1e6 / (width * height)) ** 0.5
        print(f"The output would be bigger than {max_mp:g} Mpx, the scale is reduced to {scale:.2f}.", flush=True)
    print(f"Photo {width}x{height}, scale {scale:.2f} -> {round(width * scale)}x{round(height * scale)}", flush=True)
    scale_name = f"{args.scale:g}" if scale == args.scale else f"{scale:.2f}"
    out_pixels = round(width * scale) * round(height * scale)
    tiled = args.tiled == "yes" or (args.tiled == "auto" and out_pixels > TILED_FROM_MP * 1e6)
    config = "options/SUPIR_v0_tiled.yaml" if tiled else "options/SUPIR_v0.yaml"
    print(f"Sampling: {'tiled' if tiled else 'whole image'}", flush=True)

    low, h0, w0 = PIL2Tensor(image, upsacle=scale, min_size=args.min_size)
    low = low.unsqueeze(0).to(device)[:, :3, :, :]

    done = 0
    for sign in args.variants.upper():
        if sign not in DEFAULTS:
            continue
        pending = [s for s in seeds if not (out / f"{photo.stem}_SUPIR-v0{sign}#{s}@{scale_name}.png").exists()]
        if not pending:
            print(f"SUPIR-v0{sign}: everything exists, skipping", flush=True)
            continue
        began = time.time()
        print(f"SUPIR-v0{sign}: loading the model ...", flush=True)
        model = create_SUPIR_model(config, SUPIR_sign=sign)
        model = model.half()
        if args.tile_vae:
            model.init_tile_vae(encoder_tile_size=args.encoder_tile, decoder_tile_size=args.decoder_tile)
        model.ae_dtype = convert_dtype("bf16")
        model.model.dtype = convert_dtype("fp16")
        model = model.to(device)
        print(f"SUPIR-v0{sign}: loaded in {time.time() - began:.0f} s", flush=True)
        cfg = args.cfg if args.cfg is not None else DEFAULTS[sign]["cfg"]
        cfg_start = args.cfg_start if args.cfg_start is not None else DEFAULTS[sign]["cfg_start"]
        for seed in pending:
            target = out / f"{photo.stem}_SUPIR-v0{sign}#{seed}@{scale_name}.png"
            began = time.time()
            print(f"SUPIR-v0{sign} seed {seed}: working ...", flush=True)
            with torch.no_grad():
                samples = model.batchify_sample(
                    low, [args.caption], num_steps=args.steps, restoration_scale=args.stage1, s_churn=args.churn,
                    s_noise=args.noise, cfg_scale=cfg, control_scale=args.control, seed=seed, num_samples=1,
                    p_p=A_PROMPT, n_p=N_PROMPT, color_fix_type=args.color_fix, use_linear_CFG=True,
                    use_linear_control_scale=False, cfg_scale_start=cfg_start, control_scale_start=0.0)
            Tensor2PIL(samples[0], h0, w0).save(target, format="PNG", compress_level=1)
            done += 1
            print(f"SUPIR-v0{sign} seed {seed}: done in {time.time() - began:.0f} s -> {target.name}", flush=True)
            torch.cuda.empty_cache()
        del model
        torch.cuda.empty_cache()
    print(f"Finished: {done} new result(s).", flush=True)
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception as error:
        import traceback
        traceback.print_exc()
        sys.exit(1)
