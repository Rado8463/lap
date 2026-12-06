// External upscaler for small photos (the program itself is run by the backend, see t_upscale.rs).

export const UPSCALER_DEFAULT_ARGS = '-i {input} -o {output} -n {model} -s {scale} -g {gpu} -f png';
export const UPSCALER_DEFAULT_MODEL = 'realesrgan-x4plus';
// Settings keys that change what the program produces (a change drops the shown result).
export const UPSCALER_SETTING_KEYS = ['upscalerProgram', 'upscalerArgs', 'upscalerModel', 'upscalerModelDir', 'upscalerGpu', 'upscalerScale', 'upscalerAuto'] as const;

const UPSCALABLE_EXTENSIONS = ['jpg', 'jpeg', 'jpe', 'png', 'webp', 'bmp'];

export function isUpscalablePath(path: string): boolean {
  const match = /\.([^.\\/]+)$/.exec(path || '');
  return !!match && UPSCALABLE_EXTENSIONS.includes(match[1].toLowerCase());
}

export function upscalerConfigured(settings: any): boolean {
  return String(settings?.upscalerProgram ?? '').trim() !== '';
}

// The object the backend command `upscale_image` expects.
export function getUpscalerSettings(settings: any) {
  const scale = Math.round(Number(settings?.upscalerScale));
  return {
    program: String(settings?.upscalerProgram ?? '').trim(),
    args: String(settings?.upscalerArgs ?? '').trim() || UPSCALER_DEFAULT_ARGS,
    scale: scale >= 2 && scale <= 8 ? scale : 4,
    model: String(settings?.upscalerModel ?? '').trim() || UPSCALER_DEFAULT_MODEL,
    modelDir: String(settings?.upscalerModelDir ?? '').trim(),
    gpu: String(settings?.upscalerGpu ?? '').trim(),
  };
}
