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
| Argumenty | `C:\LapUpscaler\lap_upscale.py -i {input} -o {output} -m {model} --model-dir {model_dir} -s {scale} -g {gpu} --sharpen 20 --grain 4` |
| Model | `4xNomos8kDAT` (kvalita) alebo `4xNomos2_realplksr_dysample` (rýchly); viď „Modely“ nižšie |
| Priečinok s modelmi | `C:\LapUpscaler\models` |
| Grafická karta | `0` (číslo z konca inštalácie) |
| Mierka | `4×` |

Ručné zväčšenie: **Alt+U** alebo tlačidlo s iskrami v hornej lište (rovnaká skratka výsledok zase vypne).

## Modely a dopracovanie obrazu

Odporúčané (kvalita): `4xNomos8kDAT` (https://huggingface.co/Phips/4xNomos8kDAT, 154 MB, licencia CC BY 4.0) s `--sharpen 20 --grain 4`
(`--sharpen 60` spolu so zrnom bolo príliš ostré). Pri porovnaní na štyroch fotkách vyšiel lepšie ako HAT-L, najmä na zeleni (stromy, listy, tráva),
a je o tretinu rýchlejší (20–40 s). Rýchla alternatíva: `4xNomos2_realplksr_dysample` (30 MB, ~8 s) s `--sharpen 20 --grain 4`
(`--limit` odstráni preostrenie hrán, ale obraz potom pôsobí menej ostro).
`4xNomos8k_atd_jpg` dopadol v teste najhoršie.
Pri teste na jednej fotke 1024 × 1536 (3×) vyšiel takto:

| Model | Čas | Poznámka |
|---|---|---|
| 4xNomos2_realplksr_dysample | ~8 s | najlepší z rýchlych; hrany kreslí s lemom (pomáha `--limit`) |
| 4xNomosWebPhoto_RealPLKSR, 4xNomosUni_span_multijpg | 6–8 s | rýchle |
| RealESRGAN_x4plus | 7–12 s | menej preostruje hrany, ale celkový dojem horší než dysample |
| 4xNomos2_hq_mosr | ~6 s | veľmi dobrý, ale kreslí mozaikový vzor (artefakty) |
| 4xRealWebPhoto_v4_dat2, 4xNomos2_hq_dat2, 4xLexicaDAT2_otf | ~32 s | ťažké DAT modely |
| **4xNomos8kDAT** | 19–38 s | víťaz porovnania na štyroch fotkách |
| **4xNomos8kSCHAT-L** (https://huggingface.co/Phips/4xNomos8kSCHAT-L, 165 MB) | ~55–58 s | najlepšia kvalita v teste, lepšia než Topaz Gigapixel Standard v1; `--half` ho takmer nezrýchli |

Voliteľné parametre skriptu (dopracovanie po zväčšení, v tomto poradí):

- `--blend 0.25` – primieša 25 % obyčajne zväčšeného originálu (vracia prirodzenú textúru, trochu znižuje ostrosť)
- `--limit 10` – odreže svetlé a tmavé okraje (halá) pri hranách, ktoré model vykreslí (najmä dysample): nič vo výsledku nemôže byť jasnejšie ani tmavšie než okolie v obyčajne zväčšenom origináli plus 10 úrovní. `0` je prísne, 8–20 miernejšie, `--limit-radius` mení dosah (predvolene mierka). Textúra vo vnútri plôch ostáva
- `--sharpen 60` – doostrenie (unsharp mask, v percentách), `--sharpen-radius 1.2`
- `--grain 4` – jemné filmové zrno (smerodajná odchýlka v 8-bitových úrovniach; 2–5 je nenápadné), `--grain-size 0.8`.
  Zrno sa pridáva len do jasu a menej v tmavých a presvetlených miestach. Nepridáva detail, ale oko ho vníma ako detailnejší obraz.

## Čo čakať

- Každé spustenie načíta PyTorch a model znova (zhruba 10–20 s navyše). Hotová fotka je v cache a otvorí sa okamžite.
- DAT je ťažký model (kvalita na úkor rýchlosti). Ak je zväčšovanie príliš pomalé, skús `--half` alebo ľahší model
  (napr. Real-ESRGAN x4plus; stačí zmeniť súbor a názov modelu).
- Zväčšujú sa len JPEG, PNG, WebP a BMP do 8 Mpx; výsledok je obmedzený na 8192 px na dlhšej strane.
