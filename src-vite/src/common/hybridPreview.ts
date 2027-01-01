import { getFfmpegBackedImageExtensions } from '@/common/api';
import { config } from '@/common/config';
import { getFileExtension, getFullPictureUrl, getPreviewUrl } from '@/common/utils';

// Photos from this size on are shown as a screen-sized preview made by the backend (the original only when zoomed in).
export const HYBRID_MIN_PIXELS = 12_000_000;
// Full-resolution previews up to this size are uncompressed (BMP), bigger ones are JPEGs (`BMP_PREVIEW_MAX_PIXELS` in t_image.rs).
export const BMP_PREVIEW_MAX_PIXELS = 64_000_000;
const HYBRID_EXTENSIONS = ['jpg', 'jpeg', 'jpe', 'png', 'bmp', 'tif', 'tiff', 'psd', 'psb'];

export function isHybridPhoto(filePath: string, width: number, height: number): boolean {
  return config.settings.hybridPreview !== false
    && HYBRID_EXTENSIONS.includes(getFileExtension(filePath).toLowerCase())
    && width * height >= HYBRID_MIN_PIXELS;
}

// Long side (device pixels) of the photo fitted into an area: exactly the size at fit (shown 1:1, so the backend's
// filter and sharpening are what one sees; a preview a few percent bigger is scaled by the browser and looks soft).
// Both ways round (the stored size may be before the EXIF rotation): the larger of the two.
// `fit_edge` in t_standalone.rs counts the same.
export function fitEdge(w: number, h: number, areaW: number, areaH: number): number {
  const edgeFor = (a: number, b: number) => Math.max(a, b) * Math.min(1, areaW / a, areaH / b);
  return Math.min(8192, Math.max(512, Math.round(Math.max(edgeFor(w, h), edgeFor(h, w)))));
}

// Query of the preview address. `keep`: a favourite or rated photo; its preview on disk is never pruned.
export function fitQuery(edge: number, diskCache: boolean, keep: boolean): string {
  const sharp = Math.min(100, Math.max(0, Number(config.settings.hybridSharpness ?? 40)));
  const filter = Math.min(2, Math.max(0, Number(config.settings.hybridFilter ?? 0)));
  return `fit=${edge}&sharp=${sharp}&filter=${filter}&cache=${diskCache ? 1 : 0}${keep ? '&keep=1' : ''}`;
}

export function withQuery(url: string, query: string): string {
  return `${url}${url.includes('?') ? '&' : '?'}${query}`;
}

// Keep this list in Rust, alongside the preview implementation, so adding a
// new FFmpeg-backed format cannot reintroduce the placeholder/preview race.
let ffmpegBackedPreviewExtensions: Promise<Set<string>> | null = null;

export function getFfmpegBackedPreviewExtensions(): Promise<Set<string>> {
  if (!ffmpegBackedPreviewExtensions) {
    ffmpegBackedPreviewExtensions = getFfmpegBackedImageExtensions()
      .then((extensions: string[]) => new Set(extensions.map((extension) => extension.toLowerCase())));
  }
  return ffmpegBackedPreviewExtensions;
}

// Files whose full resolution the app gives to the browser uncompressed (the browser does not show them by itself, or slowly).
export function isExactPicture(filePath: string): boolean {
  return ['png', 'bmp', 'tif', 'tiff', 'psd', 'psb'].includes(getFileExtension(filePath).toLowerCase());
}

// Address of the full-resolution picture that the backend makes of a file.
export function fullResolutionSrc(fileId: number, filePath: string, fileVersion: number): string {
  return (isExactPicture(filePath) && getFullPictureUrl(filePath, fileVersion)) || getPreviewUrl(fileId, filePath, false, fileVersion);
}
