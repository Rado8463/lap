import { invoke } from '@tauri-apps/api/core';
import { config } from '@/common/config';
import { standaloneMark } from '@/common/standalone';
import { getAssetSrc, getFileExtension, shouldUseBackendPreview } from '@/common/utils';

// What Rust says at startup about the opened file (`standalone_boot`).
interface LaunchInfo { file: string; file_type: number; modified_at: number; width: number; height: number }

// Kept until the viewer has the photo: the browser then takes the loaded picture for the same address.
let launchImage: HTMLImageElement | null = null;
let launchRegistration: { path: string; id: Promise<number> } | null = null;

// Standalone viewer: the opened photo is registered and loaded while the code of the viewer is still being loaded
// (one waited for the other, although neither needs it).
export function preloadLaunchFile(info: LaunchInfo, mediaServerReady: Promise<unknown>) {
  const id = invoke('standalone_register', { filePath: info.file }).then(Number);
  id.catch(() => {});   // the viewer asks again and reports a failure
  launchRegistration = { path: info.file, id };
  if (!isShownDirectly(info)) return;
  void mediaServerReady.then(() => {
    // The same address as in Image.vue (loadImageResource).
    const src = getAssetSrc(info.file, info.modified_at);
    if (!src) return;
    const img = new Image();
    img.decoding = 'async';
    launchImage = img;
    img.src = src;
    img.decode().then(() => standaloneMark('photo loaded ahead')).catch(() => {});
    setTimeout(() => { launchImage = null; }, 15000);
  });
}

// The registration started above; only once, a repeated attempt must be a new one.
export function takeLaunchRegistration(path: string): Promise<number> | null {
  const started = launchRegistration;
  launchRegistration = null;
  return started && started.path === path ? started.id : null;
}

// Photos that the viewer shows from the original file. Big ones are shown as a screen-sized preview made by the
// backend, which starts it by itself (`prewarm_fit` in t_standalone.rs).
function isShownDirectly({ file, file_type, width, height }: LaunchInfo): boolean {
  const pixels = width * height;
  if (Number(file_type) !== 1 || !(pixels > 0) || shouldUseBackendPreview(file, file_type)) return false;
  const ext = getFileExtension(file).toLowerCase();
  if (pixels >= 12_000_000 && config.settings.hybridPreview !== false && ['jpg', 'jpeg', 'jpe', 'png', 'bmp'].includes(ext)) return false;
  if ((ext === 'png' || ext === 'bmp') && config.settings.pngBackendPreview !== false) {
    return pixels < Math.max(0.5, Number(config.settings.pngBackendMinMp) || 4) * 1_000_000;
  }
  return true;
}
