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

## Nastavenie v Lape (Settings > Upscaling)

| Položka | Hodnota |
|---|---|
| Program | `C:\LapUpscaler\venv\Scripts\python.exe` |
| Argumenty | `C:\LapUpscaler\lap_upscale.py -i {input} -o {output} -m {model} --model-dir {model_dir} -s {scale} -g {gpu} --sharpen 20 --grain 4` |
| Model (automatický) | `4xNomos2_realplksr_dysample` (rýchly, ~3 s na fotku, keď je program spustený) |
| Model (ručný) | `4xNomos8kDAT` (kvalita, ~20–40 s); viď „Modely“ nižšie |
| Priečinok s modelmi | `C:\LapUpscaler\models` |
| Grafická karta | `0` (číslo z konca inštalácie) |
| Mierka | `4×` |
| Nechať program bežať | zapnuté (modely zostanú v pamäti grafickej karty) |
| Ukončiť po nečinnosti | `10` minút (0 = až pri zatvorení Lapu) |

Automatické zväčšenie malých fotiek používa rýchly model, ručné zväčšenie (**Alt+U** alebo tlačidlo s iskrami v hornej lište) kvalitný.
Ak je na obrazovke rýchly výsledok, Alt+U ho nahradí kvalitným; ďalšie stlačenie zväčšenie vypne a ukáže originál.
Výsledky sa ukladajú do cache zvlášť pre každý model. Pri otvorení fotky sa najprv hľadá kvalitný výsledok a až ak neexistuje, rýchly,
takže fotka, ktorú si už raz zväčšil kvalitným modelom, sa otvorí hneď s ním.

## Beh na pozadí (server)

So zapnutým „Nechať program bežať“ Lap spustí skript raz ako `--server` (argumenty pred prvou voľbou, teda cesta k skriptu,
sa použijú aj na jeho spustenie) a posiela mu fotky po jednej cez stdin; modely zostávajú v pamäti grafickej karty, takže fotka
nečaká na štart Pythonu a načítanie modelu (~4 s). Po každej fotke sa uvoľní pamäť potrebná na samotný výpočet, načítané modely
(najviac 3) zostanú. Program sa ukončí, keď sa Lap zatvorí, alebo po zadanom čase bez fotky. Manuálne úlohy majú prednosť pred
čakajúcimi automatickými; už bežiaca automatická úloha (~8 s) sa dokončí. Ak server nejde (iný program, starý skript), Lap
spustí program pri každej fotke zvlášť ako predtým.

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

## SeedVR2 3B (druhý ručný model)

`-m seedvr2-3b` nespustí spandrel, ale SeedVR2 (difúzny model, https://github.com/numz/ComfyUI-SeedVR2_VideoUpscaler, Apache 2.0)
cez `seedvr2_run.py` ako podproces. V režime servera ostáva tento pracovný proces (worker) bežať medzi fotkami: modely SeedVR2 sú v systémovej
pamäti (RAM, asi 8 GB) a pamäť grafickej karty sa po každej fotke uvoľní (v kľude ~1 GB), takže ďalšia fotka nečaká na načítanie
modelu (31 s namiesto 40 s). Bez servera sa spustí podproces pre každú fotku zvlášť. Výsledok je pri rovnakej fotke a mierke
bit po bite rovnaký (seed 42). Detail si „domyslí“, preto je u fotiek
s ľuďmi (tváre, vlasy) o triedu lepší než Nomos; na grafike a fotkách z Pinterestu pôsobí plasticky, tam ostáva lepší 4xNomos8kDAT.
V Lape ho zadaj v Settings > Upscaling ako „Model (ruční, druhý)“ = `seedvr2-3b`; tlačidlo v lište potom ponúkne oba modely
a výsledok každého sa uloží zvlášť (môžeš ich porovnať). Automatický rýchly model ostáva Nomos.

Súbory (predvolene priečinok `seedvr2` vedľa skriptu, alebo `--seedvr2-dir`):

- `repo` – rozbalený zdrojový kód SeedVR2 (`inference_cli.py` a ďalšie), nainštalované závislosti musia byť v rovnakom venv
- `models` – váhy (`seedvr2_ema_3b_fp16.safetensors` 6,8 GB a `ema_vae_fp16.safetensors`), stiahne ich program pri prvom použití

Obmedzenia a ochrana:

- `--seedvr2-max-mp 16` – najviac 16 Mpx výstupu (spotreba VRAM je asi 0,6 GB na Mpx; pri 4× zväčšení veľkej fotky sa mierka
  automaticky zníži). Fotka, ktorú by to zmenšilo pod 1,25×, skončí chybou. Dlaždicovanie sa nepoužíva.
- `--seedvr2-memory 0.9` – podiel VRAM, ktorý smie podproces zabrať (`torch.cuda.set_per_process_memory_fraction`). Pri
  nedostatku pamäte vznikne obyčajná chyba „out of memory“ namiesto zaseknutia ovládača a celého PC.
- V režime servera sa pred spustením SeedVR2 uvoľnia modely načítané v procese (Nomos sa potom načíta znova, ~4 s). Worker sa ukončí s
  serverom (zatvorenie Lapu alebo čas bez fotky) a pri každej chybe (napr. nedostatok pamäte) sa spustí nový.
- `--sharpen`, `--grain`, `--blend`, `--limit` sa pri SeedVR2 ignorujú. Trvá ~40 s na fotku (RTX 3090), limit Lapu je 10 minút.

## Čo čakať

- Bez servera každé spustenie načíta PyTorch a model znova (asi 4 s navyše). Hotová fotka je v cache a otvorí sa okamžite.
- DAT je ťažký model (kvalita na úkor rýchlosti). Ak je zväčšovanie príliš pomalé, skús `--half` alebo ľahší model
  (napr. Real-ESRGAN x4plus; stačí zmeniť súbor a názov modelu).
- Zväčšujú sa len JPEG, PNG, WebP a BMP do 8 Mpx; výsledok je obmedzený na 8192 px na dlhšej strane.

## SeedVR2 7B

Ďalšie modely SeedVR2 (väčší DiT, viac detailov, ale viac VRAM): `seedvr2-7b` (fp16, 16,5 GB), `seedvr2-7b-sharp` (ostrejší
variant), `seedvr2-7b-fp8` a `seedvr2-7b-sharp-fp8` (polovičná veľkosť a VRAM). V Settings > Upscaling ich zadaj medzi ručné modely
(napr. `seedvr2-7b@3`). Váhy sa sťahujú do `seedvr2/models` (pri prvom použití Lap čaká na stiahnutie, preto ich stiahni vopred).
Seed: predvolene 42; vlastný seed sa zadá v názve modelu, napr. `seedvr2-7b#7@3` (každý názov má vlastný uložený výsledok, takže ich možno porovnať), alebo globálne `--seedvr2-seed 7` v argumentoch.
Ak 7B na tvojej karte nestačí na pamäť (typicky fp16 pri výstupe nad ~10 Mpx), pridaj do názvu modelu `~16` (časť blokov ostane v RAM), napr. `seedvr2-7b~16@4`, alebo globálne `--seedvr2-swap 16` v argumentoch, alebo použi `-fp8`. Seed (`#7`) a swap (`~16`) sa dajú spojiť: `seedvr2-7b#7~16@4`.

Zrno (film grain) sa pridá k hotovému výsledku SeedVR2 písmenom `g` v názve modelu: `seedvr2-7b~16g3@4` (3 = smerodajná odchýlka v 8-bitových
úrovniach, 2–5 je jemné; veľkosť zrna určuje `--grain-size`). Zápis môže spájať `#seed`, `~swap` a `gzrno` v ľubovoľnom poradí
(`seedvr2-7b#7~16g3@4`). Globálne `--grain` sa na SeedVR2 neuplatní, len zrno v názve.

## Upscale studio (SUPIR a SeedVR2 s náhľadom výrezu)

Okno Lapu „Upscale studio“ (menu tlačidla Upscale v Image Vieweri, položka „Upscale studio (SUPIR)…“) zväčšuje
fotku SUPIR-om a pred zväčšením celej fotky dovolí urobiť náhľad vybraného miesta. Potrebuje:

- priečinok SUPIR (`LapUpscaler\supir`: `venv`, `SUPIR-master`, `models`, `hf`) a v ňom **`supir_studio.py`**
  (z tohto priečinka; nahrať ho tam ručne),
- v Settings > Upscaling: „Upscale studio: SUPIR folder“ (prázdne = `supir` vedľa `lap_upscale.py`) a výstupný
  priečinok (predvolene `V:\upscale-test\supir_test`).

`supir_studio.py` beží ako proces, ktorý drží SUPIR v grafickej karte medzi náhľadmi (prvé nahratie asi minútu).
Pri jeho štarte Lap ukončí svoj upscaler na pozadí; pri zatvorení okna studia sa SUPIR ukončí a pamäť grafiky sa
uvoľní. Výsledky celej fotky sú PNG s parametrami v názve (`foto_SUPIR-v0Q#1234@3_s0.85_c1.5.png`) a vedľa nich `.txt`
so všetkými nastaveniami; do zväčšení fotky v Lape sa nepridávajú (dajú sa pridať ručne cez „Add custom result…“).

### SeedVR2 v Upscale studiu

Vo vrchu okna je prepínač motora SUPIR / SeedVR2. SeedVR2 používa rovnaké náhľady výrezu a rovnaké ukladanie výsledkov, ale
ide o iný model: bez textových popisov a bez Describe. Potrebuje:

- **`seedvr2_studio.py`** (z tohto priečinka) nahraný ručne vedľa `lap_upscale.py`; používa jeho `venv` (alebo program zo
  Settings > Upscaling) a priečinok `seedvr2` (`repo`, `models`), prípadne `--seedvr2-dir` z argumentov upscalera.
- Modely: 7B fp8 (predvolený), 7B, 7B sharp a 3B. Všetky parametre SeedVR2 sú v paneli (kvalita, pamäť, VAE, rýchlosť).
- Limit veľkosti výstupu je samostatný (predvolene 26 Mpx, najviac 40 Mpx); VAE beží po dlaždiciach, takže 2^31 limit SUPIR-u
  sa neuplatňuje. Obmedzením je pamäť grafiky: pri 3840x1600 na 2x (24,6 Mpx) na RTX 3090 s fp8 bez BlockSwap pamäť nestačí,
  worker preto pri nedostatku pamäte sám zopakuje beh s BlockSwap 16 (s ním to trvá asi 90 s).
- BlockSwap Auto (predvolené, voľba „Zvolit BlockSwap automaticky“): worker si počet odsúvaných blokov zvolí sám z veľkosti
  výsledku (Mpx), modelu a voľnej video pamäte (`torch.cuda.mem_get_info`, počíta sa aj Photoshop). Odmerané na RTX 3090 pri
  7B fp16: 25 Mpx potrebuje 28 blokov (24 padne), 14 Mpx asi 8, 4 Mpx žiadne; vyšší swap nie je pomalší (DiT robí jeden krok,
  každý blok sa prenesie raz), preto sa volí s rezervou (25 Mpx = 31 blokov). Ak pamäť napriek tomu nestačí, beh sa
  opakuje s 16, 24, 32 a 36 blokmi. Ručná hodnota ostáva po vypnutí Auto.
- Spustený môže byť len jeden motor naraz; pri prepnutí motora sa druhý ukončí a pamäť grafiky sa uvoľní.
