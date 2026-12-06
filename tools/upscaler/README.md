# Upscaler pre Lap (PyTorch + spandrel)

Skript `lap_upscale.py` zväčší jednu fotku modelom z OpenModelDB (DAT, HAT, SwinIR, Real-ESRGAN…) na grafickej karte NVIDIA.
Lap ho spúšťa sám pre každú malú fotku; výsledok uloží do cache, takže sa fotka zväčšuje len raz.

## Inštalácia (jednorazovo)

1. **Ovládač NVIDIA** – aktuálny. Kontrola: `nvidia-smi` v príkazovom riadku vypíše kartu.
2. **uv** – správca Pythonu (https://docs.astral.sh/uv/getting-started/installation/). Kontrola: `uv --version`.
3. Spusti `install.bat` z tohto priečinka. Vytvorí `C:\LapUpscaler` s vlastným prostredím Pythonu 3.12, nainštaluje PyTorch
   (CUDA) a spandrel (stiahne približne 3 GB) a skopíruje tam skript. Na konci vypíše karty, ktoré vidí CUDA, napr.
   `0 NVIDIA GeForce RTX 3090`. Radeon 780M sa tam neobjaví (CUDA vidí len NVIDIA), takže číslo 3090 je spravidla `0`.
4. **Model** – stiahni `4xRealWebPhoto_v4_dat2.safetensors` (asi 140 MB, DAT, 4×, licencia CC-BY-4.0) z
   https://huggingface.co/Phips/4xRealWebPhoto_v4_dat2 (záložka Files, vetva main) alebo cez
   https://openmodeldb.info/models/4x-RealWebPhoto-v4-dat2 a ulož ho do `C:\LapUpscaler\models`.
   Je trénovaný na fotkách z webu (kompresia JPEG, šum), teda presne na stiahnuté fotky. `.safetensors` je lepší ako `.pth`.

## Skúška z príkazového riadku

```
C:\LapUpscaler\venv\Scripts\python.exe C:\LapUpscaler\lap_upscale.py -i C:\cesta\mala.jpg -o C:\TEMP\vysledok.png -m 4xRealWebPhoto_v4_dat2 --model-dir C:\LapUpscaler\models -s 4 -g 0
```

Pri chybe vypíše posledný riadok na stderr (rovnaký text potom ukáže Lap v hlásení). Skús ju najprv s fotkou okolo 1000 × 1500 px.
Ak dôjde pamäť karty, pridaj `--tile 256`; na rýchlejší (menej presný) výpočet `--half`.

## Nastavenie v Lape (Settings > Image Viewer)

| Položka | Hodnota |
|---|---|
| Program | `C:\LapUpscaler\venv\Scripts\python.exe` |
| Argumenty | `C:\LapUpscaler\lap_upscale.py -i {input} -o {output} -m {model} --model-dir {model_dir} -s {scale} -g {gpu}` |
| Model | `4xRealWebPhoto_v4_dat2` |
| Priečinok s modelmi | `C:\LapUpscaler\models` |
| Grafická karta | `0` (číslo z konca inštalácie) |
| Mierka | `4×` |

Ručné zväčšenie: **Alt+U** alebo tlačidlo s iskrami v hornej lište (rovnaká skratka výsledok zase vypne).

## Čo čakať

- Každé spustenie načíta PyTorch a model znova (zhruba 10–20 s navyše). Hotová fotka je v cache a otvorí sa okamžite.
- DAT je ťažký model (kvalita na úkor rýchlosti). Ak je zväčšovanie príliš pomalé, skús `--half` alebo ľahší model
  (napr. Real-ESRGAN x4plus; stačí zmeniť súbor a názov modelu).
- Zväčšujú sa len JPEG, PNG, WebP a BMP do 8 Mpx; výsledok je obmedzený na 8192 px na dlhšej strane.
