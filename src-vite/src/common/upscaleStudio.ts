// Upscale studio: SUPIR with a preview of a part of the photo (window /upscale-studio, backend t_supir.rs, worker
// tools/upscaler/supir_studio.py).
import { WebviewWindow } from '@tauri-apps/api/webviewWindow';
import { emit as tauriEmit } from '@tauri-apps/api/event';
import { isMac } from '@/common/utils';

export const UPSCALE_STUDIO_LABEL = 'upscale-studio';

// Photos the studio can open (decoded by the image crate in the backend).
const STUDIO_EXTENSIONS = ['jpg', 'jpeg', 'jpe', 'png', 'webp', 'bmp', 'tif', 'tiff'];
export function isUpscaleStudioPath(path: string): boolean {
  const match = /\.([^.\\/]+)$/.exec(path || '');
  return !!match && STUDIO_EXTENSIONS.includes(match[1].toLowerCase());
}

// The prompts of the SUPIR authors (options/SUPIR_v0.yaml), also used by supir_run.py.
export const SUPIR_DEFAULT_A_PROMPT = 'Cinematic, High Contrast, highly detailed, taken using a Canon EOS R camera, hyper detailed photo - '
  + 'realistic maximum detail, 32k, Color Grading, ultra HD, extreme meticulous detailing, skin pore detailing, hyper sharpness, '
  + 'perfect without deformations.';
export const SUPIR_DEFAULT_N_PROMPT = 'painting, oil painting, illustration, drawing, art, sketch, oil painting, cartoon, CG Style, 3D render, '
  + 'unreal engine, blurring, dirty, messy, worst quality, low quality, frames, watermark, signature, jpeg artifacts, deformed, lowres, '
  + 'over-smooth';

// Defaults of the authors: Q = quality, F = fidelity.
export const SUPIR_VARIANT_DEFAULTS: Record<'Q' | 'F', { cfg: number; cfgStart: number }> = {
  Q: { cfg: 7.5, cfgStart: 4.0 },
  F: { cfg: 4.0, cfgStart: 1.0 },
};

/** Opens the studio with the photo (an open studio switches to it). */
export async function openUpscaleStudio(filePath: string) {
  if (!filePath) return;
  const existing = await WebviewWindow.getByLabel(UPSCALE_STUDIO_LABEL);
  if (existing) {
    await tauriEmit('upscale-studio-open', { filePath });
    try { await existing.unminimize(); } catch { /* not minimized */ }
    try { await existing.setFocus(); } catch { /* closed meanwhile */ }
    return;
  }
  const studio = new WebviewWindow(UPSCALE_STUDIO_LABEL, {
    url: `/upscale-studio?filePath=${encodeURIComponent(filePath)}`,
    title: 'Lap Upscale Studio',
    width: 1500,
    height: 950,
    minWidth: 1000,
    minHeight: 650,
    resizable: true,
    maximized: true,
    visible: false,
    transparent: true,
    decorations: isMac,
    ...(isMac && { titleBarStyle: 'overlay' as const, hiddenTitle: true }),
  });
  studio.once('tauri://error', (e) => console.error('Error creating the Upscale studio window:', e));
}
