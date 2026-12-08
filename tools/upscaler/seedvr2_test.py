"""Stand-alone SeedVR2 test outside Lap: enlarges the one photo that lies next to this script with several seeds.

Put seedvr2_test.py and seedvr2_test.bat into a folder with exactly one photo and start the .bat. The script asks for
the model, the scale, the seeds, the swap and the grain, then writes one PNG per seed into the subfolder "seedvr2_test"
(so the folder keeps its single photo and the next run can reuse the results already made).

It only calls lap_upscale.py (the same script Lap uses), so the results are the same as in Lap for the same model name.
"""
import os
import re
import subprocess
import sys
import time
from pathlib import Path

# Folder with lap_upscale.py, venv\ and seedvr2\ (the "Upscaler program" of Lap lives there).
UPSCALER_DIR = Path(os.environ.get("LAP_UPSCALER_DIR", r"E:\INSTALL\SOFTWARE - NEW\LapUpscaler"))
PHOTO_TYPES = {".jpg", ".jpeg", ".png", ".tif", ".tiff", ".webp", ".bmp"}
OUT_NAME = "seedvr2_test"
# Models to choose from by number (the names Lap understands; the first 7B-fp8 is the default).
MODELS = ["seedvr2-7b", "seedvr2-7b-fp8", "seedvr2-7b-sharp", "seedvr2-7b-sharp-fp8", "seedvr2-3b"]
DEFAULT_MODEL = "seedvr2-7b-fp8"


def ask(question: str, default: str) -> str:
    answer = input(f"{question} [{default}]: ").strip()
    return answer if answer else default


def ask_number(question: str, default, cast, minimum=None, maximum=None):
    while True:
        text = ask(question, str(default))
        try:
            value = cast(text.replace(",", "."))
        except ValueError:
            print("  Zadajte číslo.")
            continue
        if (minimum is not None and value < minimum) or (maximum is not None and value > maximum):
            print(f"  Povolený rozsah je {minimum} až {maximum}.")
            continue
        return value


def parse_seeds(text: str) -> list:
    """'1 2 3', '1,2,3', '5-8' or a mix -> [1, 2, 3, 5, 6, 7, 8] (no duplicates, order kept)."""
    seeds = []
    for part in re.split(r"[\s,;]+", text.strip()):
        if not part:
            continue
        match = re.fullmatch(r"(\d+)-(\d+)", part)
        if match:
            first, last = int(match.group(1)), int(match.group(2))
            if last < first or last - first > 500:
                raise ValueError(f"nepovolený rozsah {part}")
            numbers = range(first, last + 1)
        elif part.isdigit():
            numbers = [int(part)]
        else:
            raise ValueError(f"nerozumiem '{part}'")
        for number in numbers:
            if number not in seeds:
                seeds.append(number)
    if not seeds:
        raise ValueError("nič nezadané")
    return seeds


def find_photo(folder: Path, script: Path) -> Path:
    photos = sorted(p for p in folder.iterdir()
                    if p.is_file() and p.suffix.lower() in PHOTO_TYPES and p != script)
    if len(photos) != 1:
        found = ", ".join(p.name for p in photos) if photos else "žiadna"
        raise SystemExit(f"V priečinku musí byť presne jedna fotka (nájdené: {found}).")
    return photos[0]


def model_name(base: str, seed: int, swap: int, grain: float) -> str:
    """The same grammar Lap uses: seedvr2-7b#5~16g3 (the scale goes separately, -s)."""
    name = f"{base}#{seed}"
    if swap > 0:
        name += f"~{swap}"
    if grain > 0:
        name += f"g{grain:g}"
    return name


def main() -> int:
    script = Path(__file__).resolve()
    folder = script.parent
    program = UPSCALER_DIR / "lap_upscale.py"
    python = UPSCALER_DIR / "venv" / "Scripts" / "python.exe"
    if not program.exists():
        raise SystemExit(f"Nenašiel som {program}. Upravte UPSCALER_DIR na začiatku skriptu.")
    if not python.exists():
        python = Path(sys.executable)

    photo = find_photo(folder, script)
    out_dir = folder / OUT_NAME
    print(f"Fotka: {photo.name}")
    print("Enter = predvolená hodnota v zátvorke.\n")

    print("Modely:")
    for number, name in enumerate(MODELS, 1):
        print(f"  {number}  {name}")
    default_number = MODELS.index(DEFAULT_MODEL) + 1
    base = MODELS[ask_number("Číslo modelu", default_number, int, 1, len(MODELS)) - 1]
    scale = ask_number("Zväčšenie (2-4)", 4, int, 1, 8)
    while True:
        try:
            seeds = parse_seeds(ask("Seed-y (napr. 1 2 3 alebo 1-5)", "42"))
            break
        except ValueError as error:
            print(f"  Zlý zápis: {error}.")
    swap = ask_number("Swap blokov (0 = bez, 16 pre 7B pri veľkých výstupoch)", 16, int, 0, 36)
    grain = ask_number("Grain (0 = bez, 2-5 jemný)", 0, float, 0, 30)
    extra = ask("Ďalšie argumenty pre lap_upscale.py (napr. --seedvr2-max-mp 9; prázdne = žiadne)", "").split()

    out_dir.mkdir(exist_ok=True)
    print(f"\nVýsledky: {out_dir}\n")
    done, failed = [], []
    started = time.time()
    for number, seed in enumerate(seeds, 1):
        name = model_name(base, seed, swap, grain)
        output = out_dir / f"{photo.stem}_{name}@{scale}.png"
        label = f"[{number}/{len(seeds)}] {name}@{scale}"
        if output.exists():
            print(f"{label}: už existuje, preskakujem")
            done.append(output)
            continue
        print(f"{label}: počítam ...", flush=True)
        began = time.time()
        command = [str(python), str(program), "-i", str(photo), "-o", str(output), "-m", name, "-s", str(scale),
                   "-g", "0", *extra]
        result = subprocess.run(command, cwd=str(UPSCALER_DIR), stdin=subprocess.DEVNULL,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace")
        if result.returncode == 0 and output.exists():
            print(f"{label}: hotovo za {time.time() - began:.0f} s")
            done.append(output)
        else:
            tail = "\n".join(result.stdout.strip().splitlines()[-6:])
            print(f"{label}: CHYBA\n{tail}\n")
            failed.append(name)
            if output.exists():
                output.unlink()

    print(f"\nHotovo: {len(done)} z {len(seeds)} za {(time.time() - started) / 60:.1f} min."
          + (f" Zlyhalo: {', '.join(failed)}." if failed else ""))
    if done and hasattr(os, "startfile"):
        os.startfile(out_dir)  # type: ignore[attr-defined]
    return 1 if failed and not done else 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except KeyboardInterrupt:
        print("\nPrerušené.")
        sys.exit(130)
