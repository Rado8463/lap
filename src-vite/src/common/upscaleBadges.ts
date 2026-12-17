// Which photos already have an upscaled result in the disk cache (badge on thumbnails). The answer comes from the
// backend (it only looks into the cache folder) and is asked for in batches, as the thumbnails appear.
import { invoke } from '@tauri-apps/api/core';
import { emit } from '@tauri-apps/api/event';
import { ref } from 'vue';
import { useConfigStore } from '@/stores/configStore';
import { UPSCALER_SETTING_KEYS, upscalerConfigured, upscalerQualityModels, getUpscalerSettings, getUpscaleChoice } from '@/common/upscaler';

// 0 = no result, 1 = result of the fast (automatic) model, 2 = result of the better (manual) model, or the only model.
export type UpscaleLevel = 0 | 1 | 2;

// Bumped whenever a known level changes, so that the thumbnails update.
export const upscaleBadgesVersion = ref(0);

const levels = new Map<string, UpscaleLevel>();
const queued = new Set<string>();
const asked = new Set<string>();
let timer: ReturnType<typeof setTimeout> | null = null;
let settingsKey = '';

function currentKey(settings: any): string {
  return UPSCALER_SETTING_KEYS.map((key) => String(settings?.[key] ?? '')).join('\u0001');
}

function reset() {
  levels.clear();
  queued.clear();
  asked.clear();
  upscaleBadgesVersion.value++;
}

async function flush() {
  timer = null;
  const settings = useConfigStore().settings as any;
  if (!upscalerConfigured(settings) || queued.size === 0) { queued.clear(); return; }
  const key = settingsKey;
  const paths = Array.from(queued).slice(0, 400);
  paths.forEach((path) => queued.delete(path));
  try {
    const qualityModels = upscalerQualityModels(settings);
    const result = await invoke<number[]>('upscale_cache_levels', {
      filePaths: paths,
      fast: getUpscalerSettings(settings, false),
      quality: qualityModels.length > 0 ? qualityModels.map((model) => getUpscalerSettings(settings, true, model)) : null,
    });
    if (key !== settingsKey) return;   // the settings changed meanwhile: these answers are stale
    paths.forEach((path, index) => levels.set(path, (result[index] === 2 ? 2 : result[index] === 1 ? 1 : 0) as UpscaleLevel));
    upscaleBadgesVersion.value++;
  } catch {
    // no badge
  }
  if (queued.size > 0 && !timer) timer = setTimeout(() => { void flush(); }, 30);
}

// The level of a photo (0 until the backend has answered). Reading it inside a computed makes that follow the answer.
export function upscaleLevel(path: string | undefined | null): UpscaleLevel {
  void upscaleBadgesVersion.value;
  if (!path) return 0;
  const settings = useConfigStore().settings as any;
  if (!upscalerConfigured(settings)) return 0;
  const key = currentKey(settings);
  if (key !== settingsKey) { settingsKey = key; levels.clear(); queued.clear(); asked.clear(); }
  const known = levels.get(path);
  if (known !== undefined) return known;
  if (!asked.has(path)) {
    asked.add(path);
    queued.add(path);
    if (!timer) timer = setTimeout(() => { void flush(); }, 60);
  }
  return 0;
}

// A result was made or shown (the viewer): remember it here and tell the other windows.
export function announceUpscaleLevel(path: string, level: UpscaleLevel) {
  if (levels.get(path) === level) return;
  levels.set(path, level);
  asked.add(path);
  upscaleBadgesVersion.value++;
  void emit('upscale-level-changed', { path, level }).catch(() => {});
}

// Event from another window.
export function setUpscaleLevel(path: string, level: UpscaleLevel) {
  levels.set(path, level);
  asked.add(path);
  upscaleBadgesVersion.value++;
}

// The cache was emptied.
export function resetUpscaleLevels(notify = false) {
  reset();
  if (notify) void emit('upscale-levels-reset').catch(() => {});
}

// Path of the upscaled result of a photo in the cache folder, or null when there is none: the result the viewer
// showed last on this photo (remembered per photo) first, then a better model, the fast model last.
export async function upscaleResultPath(path: string): Promise<string | null> {
  const settings = useConfigStore().settings as any;
  if (!path || !upscalerConfigured(settings)) return null;
  try {
    const choice = getUpscaleChoice(path);
    const customLabel = choice.startsWith('custom:') ? choice.slice('custom:'.length) : null;
    const qualityModels = upscalerQualityModels(settings);
    if (choice && !customLabel && qualityModels.includes(choice)) {
      qualityModels.splice(qualityModels.indexOf(choice), 1);
      qualityModels.unshift(choice);
    }
    return await invoke<string | null>('upscale_result_path', {
      filePath: path,
      fast: getUpscalerSettings(settings, false),
      quality: qualityModels.length > 0 ? qualityModels.map((model) => getUpscalerSettings(settings, true, model)) : null,
      customLabel,
    });
  } catch {
    return null;
  }
}

// Moves the HQ results of the cache folder next to their photos (the hidden .lap-upscaled subfolders).
export async function migrateUpscaledToPhotos(settings: any): Promise<{ moved: number; failed: number }> {
  const qualityModels = upscalerQualityModels(settings);
  return await invoke<{ moved: number; failed: number }>('upscale_migrate_to_photos', {
    quality: qualityModels.length > 0 ? qualityModels.map((model) => getUpscalerSettings(settings, true, model)) : null,
  });
}

// Refreshes the "upscaled" flag of the photos of a view (the query the file list uses) from the cache folder, so the
// upscaled filter and grouping can be done by the database. Resolves to false when it could not be done.
export async function syncUpscaledFlags(params: any): Promise<boolean> {
  return (await syncUpscaledFlagsCount(params)) !== null;
}

// The same, resolving to how many photos of the view have an upscaled result (null when it could not be done), so that
// a caller can tell that a result has appeared since the last time.
export async function syncUpscaledFlagsCount(params: any): Promise<number | null> {
  const settings = useConfigStore().settings as any;
  if (!upscalerConfigured(settings)) return null;
  try {
    const qualityModels = upscalerQualityModels(settings);
    const count = await invoke<number>('upscale_sync_flags', {
      params,
      fast: getUpscalerSettings(settings, false),
      quality: qualityModels.length > 0 ? qualityModels.map((model) => getUpscalerSettings(settings, true, model)) : null,
    });
    return Number.isFinite(Number(count)) ? Number(count) : 0;
  } catch {
    return null;
  }
}
