// External upscaler for small photos (the program itself is run by the backend, see t_upscale.rs).

export const UPSCALER_DEFAULT_ARGS = '-i {input} -o {output} -n {model} -s {scale} -g {gpu} -f png';
export const UPSCALER_DEFAULT_MODEL = 'realesrgan-x4plus';
// Settings keys that change what the program produces (a change drops the shown result).
export const UPSCALER_SETTING_KEYS = ['upscalerProgram', 'upscalerArgs', 'upscalerModel', 'upscalerModelManual', 'upscalerModelManual2', 'upscalerModelDir', 'upscalerGpu', 'upscalerScale', 'upscalerAuto', 'upscalerServer', 'upscalerIdleMinutes'] as const;
export const UPSCALER_DEFAULT_IDLE_MINUTES = 10;
// Settings of the Upscale studio, sent to the other windows like the ones above (they do not drop shown results).
export const UPSCALE_STUDIO_SETTING_KEYS = ['upscaleStudioOutDir', 'upscaleSupirDir'] as const;

const UPSCALABLE_EXTENSIONS = ['jpg', 'jpeg', 'jpe', 'png', 'webp', 'bmp'];

export function isUpscalablePath(path: string): boolean {
  const match = /\.([^.\\/]+)$/.exec(path || '');
  return !!match && UPSCALABLE_EXTENSIONS.includes(match[1].toLowerCase());
}

export function upscalerConfigured(settings: any): boolean {
  return String(settings?.upscalerProgram ?? '').trim() !== '';
}

// A model may carry its own scale: "seedvr2-3b@3" is the model seedvr2-3b enlarging 3 times (the scale of the
// settings applies without the "@"). Every combination makes its own cached result.
export function parseUpscalerModel(spec: string): { model: string; scale: number } {
  const match = /^(.*?)\s*@\s*(\d)$/.exec(String(spec ?? '').trim());
  const scale = match ? Number(match[2]) : 0;
  return { model: (match ? match[1] : String(spec ?? '')).trim(), scale: scale >= 2 && scale <= 8 ? scale : 0 };
}

// The object the backend command `upscale_image` expects. `manual` picks the model for photos upscaled on request
// (shortcut, toolbar button); an empty "manual" model means the same model as the automatic one. `model` forces
// one of the manual models (see upscalerQualityModels), possibly with its own scale ("name@3").
export function getUpscalerSettings(settings: any, manual = false, model?: string) {
  const own = model ? parseUpscalerModel(model) : null;
  const scale = own?.scale || Math.round(Number(settings?.upscalerScale));
  const autoModel = String(settings?.upscalerModel ?? '').trim();
  const manualModel = String(settings?.upscalerModelManual ?? '').split(/[,;]/)[0].trim();
  const idle = Math.round(Number(settings?.upscalerIdleMinutes));
  return {
    program: String(settings?.upscalerProgram ?? '').trim(),
    args: String(settings?.upscalerArgs ?? '').trim() || UPSCALER_DEFAULT_ARGS,
    scale: scale >= 2 && scale <= 8 ? scale : 4,
    model: (manual ? (own?.model || parseUpscalerModel(manualModel).model || autoModel) : autoModel) || UPSCALER_DEFAULT_MODEL,
    modelDir: String(settings?.upscalerModelDir ?? '').trim(),
    gpu: String(settings?.upscalerGpu ?? '').trim(),
    server: settings?.upscalerServer !== false,
    idleMinutes: idle >= 0 && idle <= 1440 ? idle : UPSCALER_DEFAULT_IDLE_MINUTES,
  };
}

// The better (manual) models: each makes its own cached result. Both manual fields may hold several entries
// separated by commas ("seedvr2-3b@3, seedvr2-3b@4"). Entries equal to the automatic model are left out (their
// result is the plain automatic one). Empty = there is only the automatic model.
export function upscalerQualityModels(settings: any): string[] {
  const autoModel = String(settings?.upscalerModel ?? '').trim() || UPSCALER_DEFAULT_MODEL;
  const list: string[] = [];
  for (const key of ['upscalerModelManual', 'upscalerModelManual2']) {
    for (const part of String(settings?.[key] ?? '').split(/[,;]/)) {
      const model = part.trim();
      if (model !== '' && model !== autoModel && !list.includes(model)) list.push(model);
    }
  }
  return list;
}

// True when there is a manual (quality) model different from the automatic one, i.e. a manual run can improve on an automatic result.
export function upscalerHasQualityModel(settings: any): boolean {
  return upscalerQualityModels(settings).length > 0;
}

// Name of a model as shown to the user (menu, tooltip).
export function upscalerModelLabel(model: string): string {
  const { model: name, scale } = parseUpscalerModel(model);
  const seedvr = /^seedvr2[-_]?(3b|7b)((?:[-_](?:sharp|fp8))*)((?:[#~]\d+|g\d+(?:\.\d+)?)*)$/i.exec(name);
  const variant = seedvr ? seedvr[2].replace(/^[-_]/, '').replace(/[-_]/g, ' ') : '';
  const extras = seedvr
    ? [...seedvr[3].matchAll(/([#~g])(\d+(?:\.\d+)?)/gi)].map(m => ({ '#': '#', '~': 'swap ', g: 'grain ' } as Record<string, string>)[m[1].toLowerCase()] + m[2]).join(' ')
    : '';
  const label = seedvr ? `SeedVR2 ${seedvr[1].toUpperCase()}${variant ? ' ' + variant : ''}${extras ? ' ' + extras : ''}` : name;
  return scale ? `${label} ${scale}×` : label;
}

// The model last chosen for a manual upscale (the button and the shortcut use it when there is no result yet).
const LAST_MODEL_KEY = 'lap.upscaler.lastModel';
export function getLastUpscalerModel(): string {
  try { return localStorage.getItem(LAST_MODEL_KEY) || ''; } catch { return ''; }
}
export function setLastUpscalerModel(model: string) {
  try { localStorage.setItem(LAST_MODEL_KEY, model); } catch { /* not kept */ }
}

// The better model shown last for each photo (kept between runs and shared by all windows). A photo shows the result
// of its own model again when it is opened; the model used last (above) only decides for photos without a choice.
const PHOTO_MODEL_KEY = 'lap.upscaler.photoModels';
const PHOTO_MODEL_LIMIT = 2000;
function readPhotoModels(): Record<string, string> {
  try {
    const data = JSON.parse(localStorage.getItem(PHOTO_MODEL_KEY) || '{}');
    return data && typeof data === 'object' && !Array.isArray(data) ? data : {};
  } catch { return {}; }
}
function writePhotoModels(data: Record<string, string>) {
  try { localStorage.setItem(PHOTO_MODEL_KEY, JSON.stringify(data)); } catch { /* not kept */ }
}
export function getUpscaleChoice(path: string): string {
  const model = readPhotoModels()[path];
  return typeof model === 'string' ? model : '';
}
export function setUpscaleChoice(path: string, model: string) {
  if (!path || !model) return;
  const data = readPhotoModels();
  if (data[path] === model) return;
  delete data[path];   // the newest entry goes last
  data[path] = model;
  const keys = Object.keys(data);
  for (const key of keys.slice(0, Math.max(0, keys.length - PHOTO_MODEL_LIMIT))) delete data[key];
  writePhotoModels(data);
}
export function forgetUpscaleChoice(path: string, model?: string) {
  const data = readPhotoModels();
  if (!(path in data) || (model && data[path] !== model)) return;
  delete data[path];
  writePhotoModels(data);
}
