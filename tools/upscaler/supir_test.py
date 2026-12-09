"""Stand-alone SUPIR test outside Lap: enlarges the one photo that lies next to this script with SUPIR-v0Q and/or v0F.

Put supir_test.py and supir_test.bat into a folder with exactly one photo and start the .bat. The script asks for the
variant, the scale, the seeds and a few settings, then writes one PNG per variant and seed into the subfolder
"supir_test". It only starts supir_run.py with the Python of the SUPIR environment (all in SUPIR_DIR).
"""
import os
import re
import subprocess
import sys
import time
from pathlib import Path

SUPIR_DIR = Path(os.environ.get("LAP_SUPIR_DIR", r"E:\INSTALL\SOFTWARE - NEW\LapUpscaler\supir"))
PHOTO_TYPES = {".jpg", ".jpeg", ".png", ".tif", ".tiff", ".webp", ".bmp"}
OUT_NAME = "supir_test"
VARIANTS = [("Q", "SUPIR-v0Q: kvalita, výraznejšie dokresľuje detaily (cfg 7.5)"),
            ("F", "SUPIR-v0F: vernosť, drží sa originálu, pre mierne poškodené fotky (cfg 4.0)"),
            ("QF", "obe varianty (každá sa nahrá zvlášť)")]


def ask(question: str, default: str) -> str:
    answer = input(f"{question} [{default}]: ").strip()
    return answer if answer else default


def lap_workers():
    """Python processes of Lap's upscaler (lap_upscale.py --server, seedvr2_run.py --worker): they keep a model in memory."""
    if os.name != "nt":
        return []
    script = ("Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -match 'lap_upscale\\.py|seedvr2_run\\.py' } | "
              "ForEach-Object { '{0}|{1:N1}' -f $_.ProcessId, ($_.WorkingSetSize / 1GB) }")
    try:
        text = subprocess.run(["powershell", "-NoProfile", "-Command", script], capture_output=True, text=True, timeout=30).stdout
    except Exception:
        return []
    found = []
    for line in text.splitlines():
        pid, _, gb = line.partition("|")
        if pid.strip().isdigit():
            found.append((int(pid), gb.strip()))
    return found


def free_memory_from_lap():
    """SUPIR needs tens of GB of RAM / swap file and most of the video memory while it loads: Lap's upscaler that is
    still resident (it waits for the next photo) can make it die without a message."""
    workers = lap_workers()
    if not workers:
        return
    total = sum(float(gb.replace(",", ".") or 0) for _, gb in workers)
    print(f"V pozadí beží upscaler z Lap ({len(workers)} proces(y), spolu asi {total:.1f} GB RAM + pamäť grafiky).")
    print("SUPIR sa pri nahrávaní modelu môže pre nedostatok pamäte potichu ukončiť.")
    if ask("Ukončiť ho (Lap ho pri ďalšej fotke spustí sám)? a/n", "a").lower().startswith("a"):
        for pid, _ in workers:
            subprocess.run(["taskkill", "/PID", str(pid), "/T", "/F"], capture_output=True)
        time.sleep(3)
        print("Ukončené.\n")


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


def main() -> int:
    script = Path(__file__).resolve()
    folder = script.parent
    runner = SUPIR_DIR / "supir_run.py"
    python = SUPIR_DIR / "venv" / "Scripts" / "python.exe"
    if not runner.exists() or not python.exists():
        raise SystemExit(f"Nenašiel som SUPIR v {SUPIR_DIR}. Upravte SUPIR_DIR na začiatku skriptu.")

    photo = find_photo(folder, script)
    out_dir = folder / OUT_NAME
    print(f"Fotka: {photo.name}")
    print("Enter = predvolená hodnota v zátvorke.\n")

    print("Varianty:")
    for number, (_, text) in enumerate(VARIANTS, 1):
        print(f"  {number}  {text}")
    variants = VARIANTS[ask_number("Číslo variantu", 3, int, 1, len(VARIANTS)) - 1][0]
    scale = ask_number("Zväčšenie (1-4; väčšie výstupy sa obmedzia na limit Mpx)", 2, float, 1, 4)
    while True:
        try:
            seeds = parse_seeds(ask("Seed-y (napr. 1 2 3 alebo 1-5)", "1234"))
            break
        except ValueError as error:
            print(f"  Zlý zápis: {error}.")
    steps = ask_number("Počet krokov (50 = predvolené; menej je rýchlejšie)", 50, int, 5, 200)
    cfg = ask("CFG (prázdne = predvolené: Q 7.5, F 4.0)", "-")
    control = ask_number("Sila vedenia fotkou (s_stage2, 1 = predvolené, nižšie = voľnejšie dokresľovanie)", 1.0, float, 0, 2)
    max_mp = ask_number("Najviac Mpx výstupu (nad 16,5 SUPIR padá, väčšie zväčšenie sa zníži)", 16, float, 0.5, 16.5)
    caption = ask("Popis fotky anglicky (napr. a young woman with long hair; prázdne = bez)", "-")
    extra = ask("Ďalšie argumenty pre supir_run.py (napr. --color-fix AdaIn; prázdne = žiadne)", "-")

    command = [str(python), "-u", str(runner), "--photo", str(photo), "--out", str(out_dir), "--variants", variants,
               "--scale", f"{scale:g}", "--seeds", ",".join(str(s) for s in seeds), "--steps", str(steps),
               "--control", f"{control:g}", "--max-mp", f"{max_mp:g}"]
    if cfg != "-":
        command += ["--cfg", cfg.replace(",", ".")]
    if caption != "-":
        command += ["--caption", caption]
    if extra != "-":
        command += extra.split()

    free_memory_from_lap()
    print(f"\nVýsledky: {out_dir}\n(prvý beh po spustení trvá dlhšie: nahráva sa model)\n")
    started = time.time()
    env = dict(os.environ, PYTHONUTF8="1", PYTHONIOENCODING="utf-8")
    out_dir.mkdir(exist_ok=True)
    log_path = out_dir / "run.log"
    shown = re.compile(r"^(SUPIR-v0|Photo |The output |Finished|Traceback|\w*Error|RuntimeError|CUDA|torch\.)")
    tail = []
    with open(log_path, "w", encoding="utf-8") as log:
        process = subprocess.Popen(command, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                                   stderr=subprocess.STDOUT, text=True, encoding="utf-8", errors="replace")
        for line in process.stdout:
            log.write(line)
            line = line.rstrip()
            tail = (tail + [line])[-12:]
            if shown.match(line):
                print(line, flush=True)
        process.wait()
    result = process
    if result.returncode != 0:
        print("\nChyba. Posledné riadky výstupu (celý je v " + str(log_path) + "):")
        print("\n".join(tail))
        if not any(re.match(r"Traceback|\w*Error", line) for line in tail):
            print(f"\nBez chybovej správy (kód {result.returncode & 0xFFFFFFFF:#x}): proces spadol, najčastejšie pre nedostatok pamäte "
                  "(RAM / swap súbor alebo pamäť grafiky). Zatvorte programy, ktoré ich držia (napr. upscaler z Lap), a skúste znova.")
    print(f"\nHotovo za {(time.time() - started) / 60:.1f} min (kód {result.returncode}).")
    if any(p.suffix == ".png" for p in out_dir.iterdir()) and hasattr(os, "startfile"):
        os.startfile(out_dir)  # type: ignore[attr-defined]
    return result.returncode


if __name__ == "__main__":
    try:
        sys.exit(main())
    except KeyboardInterrupt:
        print("\nPrerušené.")
        sys.exit(130)
