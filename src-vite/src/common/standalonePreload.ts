import { invoke } from '@tauri-apps/api/core';
import { getFileInfo } from '@/common/api';
import { config } from '@/common/config';
import { fitEdge, fitQuery, fullResolutionSrc, getFfmpegBackedPreviewExtensions, isHybridPhoto, withQuery } from '@/common/hybridPreview';
import { standaloneMark } from '@/common/standalone';
import { getAssetSrc, getFileExtension, getPreviewUrl, shouldUseBackendPreview } from '@/common/utils';

// What Rust says at startup about the opened file (`standalone_boot`).
interface LaunchInfo { file: string; file_id: number; file_type: number; modified_at: number; width: number; height: number }

let registration: { path: string; id: Promise<number> } | null = null;
let fileInfo: { id: number; info: Promise<any> } | null = null;
// The element is kept until the viewer has the photo: the browser then takes the loaded picture for the same address.
let image: { path: string; src: string; element: HTMLImageElement } | null = null;

// Standalone viewer: the opened photo is registered and loaded while the code of the viewer is still being loaded
// (one waited for the other, although neither needs it).
export function preloadLaunchFile(launch: LaunchInfo, mediaServerReady: Promise<unknown>) {
  // (In a prepared viewer the backend has registered it already.)
  const id = launch.file_id > 0 ? Promise.resolve(launch.file_id) : invoke('standalone_register', { filePath: launch.file }).then(Number);
  registration = { path: launch.file, id };
  // A failure is not reported here: the viewer asks again.
  id.then((fileId) => { fileInfo = { id: fileId, info: getFileInfo(fileId) }; }).catch(() => {});
  void getFfmpegBackedPreviewExtensions();   // the viewer needs the list before it loads a photo
  if (Number(launch.file_type) !== 1) return;
  if (usesPreview(launch)) {
    Promise.all([id, mediaServerReady]).then(([fileId]) => loadAhead(launch.file, previewSrc(launch, fileId))).catch(() => {});
  } else {
    // (The media server gives a file out only after the registration has allowed its folder.)
    Promise.all([id, mediaServerReady]).then(() => loadAhead(launch.file, getAssetSrc(launch.file, launch.modified_at))).catch(() => {});
  }
}

function loadAhead(path: string, src: string) {
  if (!src) return;
  const element = new Image();
  element.decoding = 'async';
  image = { path, src, element };
  element.onload = () => standaloneMark('photo loaded ahead');
  element.src = src;
  element.decode().then(() => standaloneMark('photo decoded ahead')).catch(() => {});
  setTimeout(() => { image = null; }, 15000);
}

// The registration started above; only once, a repeated attempt must be a new one.
export function takeLaunchRegistration(path: string): Promise<number> | null {
  const started = registration;
  registration = null;
  return started && started.path === path ? started.id : null;
}

// The file info read ahead, or null (once: later calls want the current state).
export function takeLaunchInfo(fileId: number): Promise<any> | null {
  const started = fileInfo;
  if (!started || started.id !== fileId) return null;
  fileInfo = null;
  return started.info.then((info) => info || getFileInfo(fileId));
}

// The viewer is about to load `src`: the address that was loaded ahead when it is the same picture. The viewer measures
// its own area, which may differ from the screen by a rounding, and it knows whether the photo is rated.
export function launchImageSrc(path: string, src: string): string {
  if (!image || image.path !== path || image.src === src) return src;
  const parts = (url: string) => {
    const edge = Number(/[?&]fit=(\d+)/.exec(url)?.[1] || 0);
    return { edge, rest: url.replace(/([?&]fit=)\d+/, '$1').replace('&keep=1', '') };
  };
  const [ahead, wanted] = [parts(image.src), parts(src)];
  if (ahead.edge > 0 && ahead.rest === wanted.rest && Math.abs(ahead.edge - wanted.edge) <= 2) return image.src;
  standaloneMark(`photo loaded ahead is not used (${ahead.edge} px, wanted ${wanted.edge} px)`);
  return src;
}

// The element in which the address is being loaded (or is loaded already): with it the viewer surely does not ask for the
// same picture a second time.
export function takeLaunchImage(src: string): HTMLImageElement | null {
  return image && image.src === src ? image.element : null;
}

// The same decision and the same addresses as in Image.vue (loadImageResource).
function usesPreview({ file, file_type, width, height }: LaunchInfo): boolean {
  if (shouldUseBackendPreview(file, file_type) || isHybridPhoto(file, width, height)) return true;
  const ext = getFileExtension(file).toLowerCase();
  return (ext === 'png' || ext === 'bmp') && config.settings.pngBackendPreview !== false
    && width * height >= Math.max(0.5, Number(config.settings.pngBackendMinMp) || 4) * 1_000_000;
}

function previewSrc({ file, modified_at, width, height }: LaunchInfo, fileId: number): string {
  if (!isHybridPhoto(file, width, height)) return fullResolutionSrc(fileId, file, modified_at);
  const base = getPreviewUrl(fileId, file, false, modified_at);
  if (!base) return '';
  const dpr = window.devicePixelRatio || 1;
  const edge = fitEdge(width, height, (window.screen?.width || 1920) * dpr, (window.screen?.height || 1080) * dpr);
  return withQuery(base, fitQuery(edge, config.settings.hybridDiskCache !== false, false));
}
