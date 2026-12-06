# Upscaler pro Lap (PyTorch + spandrel)

Skript `lap_upscale.py` zvětší jednu fotku modelem z OpenModelDB (DAT, HAT, SwinIR, Real-ESRGAN…) na grafické kartě NVIDIA.
Lap ho spouští sám pro každou malou fotku; výsledek si uloží do cache, takže se fotka zvětšuje jen jednou.

## Instalace (jednorázově)

1. **Ovladač NVIDIA** – aktuální (RTX 3090 stačí kterýkoli novější). Kontrola: `nvidia-smi` v příkazovém řádku vypíše kartu.
2. **uv** – správce Pythonu (https://docs.astral.sh/uv/getting-started/installation/). Kontrola: `uv --version`.
3. Spusťte `install.bat` z této složky. Vytvoří `C:\LapUpscaler` s vlastním prostředím Pythonu 3.12, nainstaluje PyTorch
   (CUDA) a spandrel (stáhne asi 3 GB) a zkopíruje tam skript. Na konci vypíše karty, které vidí CUDA, např. `0 NVIDIA GeForce RTX 3090`.
   Radeon 780M se tam neobjeví (CUDA vidí jen NVIDIA), takže číslo 3090 je zpravidla `0`.
4. **Model** – stáhněte `4xRealWebPhoto_v4_dat2.safetensors` (asi 140 MB, DAT, 4×, licence CC-BY-4.0) z
   https://huggingface.co/Phips/4xRealWebPhoto_v4_dat2 (záložka Files, větev main) nebo přes
   https://openmodeldb.info/models/4x-RealWebPhoto-v4-dat2 a uložte ho do `C:\LapUpscaler\models`.
   Je trénovaný na fotkách z webu (komprese JPEG, šum), tedy přesně na stažené fotky. Dává se přednost `.safetensors` před `.pth`.

## Zkouška z příkazového řádku

```
C:\LapUpscaler\venv\Scripts\python.exe C:\LapUpscaler\lap_upscale.py -i C:\cesta\mala.jpg -o C:\TEMP\vysledek.png -m 4xRealWebPhoto_v4_dat2 --model-dir C:\LapUpscaler\models -s 4 -g 0
```

Při chybě vypíše poslední řádek na stderr (stejný text pak Lap ukáže v hlášení). Zkuste ji nejdřív s fotkou kolem 1000 × 1500 px.
Pokud dojde paměť karty, přidejte `--tile 256`; pro rychlejší (méně přesný) výpočet `--half`.

## Nastavení v Lapu (Nastavení > Prohlížeč obrázků)

| Položka | Hodnota |
|---|---|
| Program pro zvětšování | `C:\LapUpscaler\venv\Scripts\python.exe` |
| Argumenty | `C:\LapUpscaler\lap_upscale.py -i {input} -o {output} -m {model} --model-dir {model_dir} -s {scale} -g {gpu}` |
| Model | `4xRealWebPhoto_v4_dat2` |
| Složka s modely | `C:\LapUpscaler\models` |
| Grafická karta | `0` (číslo z konce instalace) |
| Měřítko | `4×` |
| Automaticky zvětšovat malé fotky | zapnuto / vypnuto podle chuti |

Ruční zvětšení: **Alt+U** nebo tlačítko s jiskrami v horní liště (stejná zkratka výsledek zase vypne).

## Co čekat

- První fotka po spuštění trvá déle (načtení PyTorch a modelu, zhruba 10–20 s); každé spuštění načítá model znovu.
  Hotová fotka je v cache a otevře se okamžitě.
- DAT je těžký model (kvalita proti rychlosti). Je-li zvětšení příliš pomalé, zkuste `--half` nebo lehčí model
  (např. Real-ESRGAN x4plus, jen změňte soubor a název modelu).
- Zvětšují se jen JPEG, PNG, WebP a BMP do 8 Mpx; výsledek je omezen na 8192 px na delší straně.
