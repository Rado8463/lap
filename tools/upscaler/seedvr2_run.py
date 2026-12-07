"""Starts the command line program of SeedVR2 (inference_cli.py) with a guard against filling the video memory.

One photo (lap_upscale.py without the server, or when the worker cannot be used):

    python seedvr2_run.py <folder of SeedVR2 repository> <fraction of video memory> <inference_cli arguments...>

Worker (lap_upscale.py in server mode keeps it running, so that the model does not have to be loaded for every photo):

    python seedvr2_run.py --worker <folder of SeedVR2 repository> <fraction of video memory> <cuda device>

reads one JSON line per photo from stdin, {"id": 1, "argv": ["input.png", "--output", "out.png", ...]} (the arguments of
inference_cli.py), and answers with one JSON line, {"id": 1, "ok": true} or {"id": 1, "ok": false, "error": "..."}.
The models (the DiT and the VAE) stay loaded in the system memory between photos; the video memory is free again
after every photo. The worker ends when stdin is closed.

Without the guard a photo that needs more video memory than the card has makes the driver swap and the whole PC
can freeze. With torch.cuda.set_per_process_memory_fraction the program gets an ordinary "out of memory" error
instead, long before that.
"""
import json
import os
import runpy
import sys


def run_once(repo: str, fraction: float, arguments: list) -> int:
    import torch
    if torch.cuda.is_available() and 0 < fraction < 1:
        for index in range(torch.cuda.device_count()):
            torch.cuda.set_per_process_memory_fraction(fraction, index)

    sys.argv = ["inference_cli.py"] + arguments
    os.chdir(repo)
    sys.path.insert(0, repo)
    try:
        runpy.run_path("inference_cli.py", run_name="__main__")
    except SystemExit as error:
        code = error.code
        return code if isinstance(code, int) else (0 if code is None else 1)
    return 0


def run_worker(repo: str, fraction: float, gpu: str) -> int:
    import gc
    import traceback

    protocol = sys.stdout
    sys.stdout = sys.stderr                      # nothing the program prints may get into the protocol channel
    for stream, errors in ((sys.stdin, "strict"), (sys.stderr, "replace")):
        try:
            stream.reconfigure(encoding="utf-8", errors=errors)
        except Exception:
            pass

    gpu = gpu.strip()
    if gpu.isdigit():
        os.environ["CUDA_VISIBLE_DEVICES"] = gpu   # the chosen card is the only one, with the index 0, from here on
    import torch
    if torch.cuda.is_available() and 0 < fraction < 1:
        for index in range(torch.cuda.device_count()):
            torch.cuda.set_per_process_memory_fraction(fraction, index)

    repo = os.path.abspath(repo)
    os.chdir(repo)
    sys.path.insert(0, repo)
    sys.argv = ["inference_cli.py", "--cuda_device", "0"]
    import inference_cli                          # heavy imports happen once, here

    runner_cache: dict = {}
    keep = {"dit_device", "vae_device", "dit_offload_device", "vae_offload_device", "tensor_offload_device", "compute_dtype"}

    def clean() -> None:
        ctx = runner_cache.get("ctx")
        if isinstance(ctx, dict):
            for key in list(ctx.keys()):
                if key not in keep:
                    del ctx[key]
        gc.collect()
        if torch.cuda.is_available():
            torch.cuda.empty_cache()

    for line in sys.stdin:
        if not line.strip():
            continue
        job_id = None
        try:
            job = json.loads(line)
            job_id = job.get("id")
            sys.argv = ["inference_cli.py"] + [str(a) for a in job["argv"]] + ["--cuda_device", "0"]
            args = inference_cli.parse_arguments()
            args.cache_dit = True                 # the point of the worker: models stay loaded between photos
            args.cache_vae = True
            if not inference_cli.download_weight(dit_model=args.dit_model, vae_model=inference_cli.DEFAULT_VAE,
                                                 model_dir=args.model_dir, debug=inference_cli.debug):
                raise RuntimeError("the SeedVR2 models are missing and could not be downloaded")
            inference_cli.process_single_file(args.input, args, ["0"], args.output, format_auto_detected=False,
                                              runner_cache=runner_cache)
            if not os.path.isfile(args.output):
                raise RuntimeError("SeedVR2 produced no output")
            reply = {"id": job_id, "ok": True}
        except (Exception, SystemExit) as error:
            text = traceback.format_exc()
            message = str(error) or error.__class__.__name__
            if "out of memory" in (message + text).lower():
                message = "out of memory: " + message
            reply = {"id": job_id, "ok": False, "error": message[-500:], "trace": text[-800:]}
            runner_cache.clear()                  # a failed run may leave the models half moved: start clean
        try:
            clean()
        except Exception:
            pass
        protocol.write(json.dumps(reply) + "\n")
        protocol.flush()
    return 0


def main() -> int:
    if len(sys.argv) >= 2 and sys.argv[1] == "--worker":
        if len(sys.argv) < 5:
            print("usage: seedvr2_run.py --worker <repo folder> <memory fraction> <cuda device>", file=sys.stderr)
            return 2
        return run_worker(sys.argv[2], float(sys.argv[3]), sys.argv[4])
    if len(sys.argv) < 4:
        print("usage: seedvr2_run.py <repo folder> <memory fraction> <inference_cli arguments...>", file=sys.stderr)
        return 2
    return run_once(os.path.abspath(sys.argv[1]), float(sys.argv[2]), sys.argv[3:])


if __name__ == "__main__":
    sys.exit(main())
