"""Starts the command line program of SeedVR2 (inference_cli.py) with a guard against filling the video memory.

    python seedvr2_run.py <folder of SeedVR2 repository> <fraction of video memory> <inference_cli arguments...>

Without the guard a photo that needs more video memory than the card has makes the driver swap and the whole PC
can freeze. With torch.cuda.set_per_process_memory_fraction the program gets an ordinary "out of memory" error
instead, long before that. lap_upscale.py starts this file as a subprocess for every SeedVR2 photo.
"""
import os
import runpy
import sys


def main() -> int:
    if len(sys.argv) < 4:
        print("usage: seedvr2_run.py <repo folder> <memory fraction> <inference_cli arguments...>", file=sys.stderr)
        return 2
    repo = os.path.abspath(sys.argv[1])
    fraction = float(sys.argv[2])
    arguments = sys.argv[3:]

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


if __name__ == "__main__":
    sys.exit(main())
