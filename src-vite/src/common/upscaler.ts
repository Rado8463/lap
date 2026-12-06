// External upscaler for small photos (the program itself is run by the backend, see t_upscale.rs).

export const UPSCALER_DEFAULT_ARGS = '-i {input} -o {output} -n {model} -s {scale} -g {gpu} -f png';
export const UPSCALER_DEFAULT_MODEL = 'realesrgan-x4plus';
// Settings keys that change what the program produces (a change drops the shown result).
export const UPSCALER_SETTING_KEYS = ['upscalerProgram', 'upscalerArgs', 'upscalerModel', 'upscalerModelManual', 'upscalerModelDir', 'upscalerGpu', 'upscalerScale', 'upscalerAuto', 'upscalerServer', 'upscalerIdleMinutes'] as const;
export const UPSCALER_DEFAULT_IDLE_MINUTES = 10;

const UPSCALABLE_EXTENSIONS = ['jpg', 'jpeg', 'jpe', 'png', 'webp', 'bmp'];

export function isUpscalablePath(path: string): boolean {
  const match = /\.([^.\\/]+)$/.exec(path || '');
  return !!match && UPSCALABLE_EXTENSIONS.includes(match[1].toLowerCase());
}

export function upscalerConfigured(settings: any): boolean {
  return String(settings?.upscalerProgram ?? '').trim() !== '';
}

// The object the backend command `upscale_image` expects. `manual` picks the model for photos upscaled on request
// (shortcut, toolbar button); an empty "manual" model means the same model as the automatic one.
export function getUpscalerSettings(settings: any, manual = false) {
  const scale = Math.round(Number(settings?.upscalerScale));
  const autoModel = String(settings?.upscalerModel ?? '').trim();
  const manualModel = String(settings?.upscalerModelManual ?? '').trim();
  const idle = Math.round(Number(settings?.upscalerIdleMinutes));
  return {
    program: String(settings?.upscalerProgram ?? '').trim(),
    args: String(settings?.upscalerArgs ?? '').trim() || UPSCALER_DEFAULT_ARGS,
    scale: scale >= 2 && scale <= 8 ? scale : 4,
    model: (manual ? manualModel || autoModel : autoModel) || UPSCALER_DEFAULT_MODEL,
    modelDir: String(settings?.upscalerModelDir ?? '').trim(),
    gpu: String(settings?.upscalerGpu ?? '').trim(),
    server: settings?.upscalerServer !== false,
    idleMinutes: idle >= 0 && idle <= 1440 ? idle : UPSCALER_DEFAULT_IDLE_MINUTES,
  };
}

// True when the manual (quality) model differs from the automatic one, i.e. a manual run can improve on an automatic result.
export function upscalerHasQualityModel(settings: any): boolean {
  const autoModel = String(settings?.upscalerModel ?? '').trim() || UPSCALER_DEFAULT_MODEL;
  const manualModel = String(settings?.upscalerModelManual ?? '').trim();
  return manualModel !== '' && manualModel !== autoModel;
}
