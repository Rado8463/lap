import { ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';

// True in the viewer process started from Windows Explorer ("Open with"): it shows files that are
// not in a library, and has no zoom lock and no saved viewports.
export const standaloneViewer = ref(false);

// True in every window of the standalone viewer process (also its Settings window, which hides the library sections).
export const standaloneProcess = ref(false);

// Path of the file the viewer was started with (set at startup, so the viewer need not ask again).
export const standaloneLaunchFile = ref('');
// Started with `--grid`: the thumbnails of the folder are shown first.
export const standaloneStartGrid = ref(false);
// Path of the archive (zip, rar, 7z ...) the viewer was started with: its photos are unpacked into the temp folder and
// shown read-only (rename and delete are off, changes live only in the temp copies that are removed on exit).
export const standaloneArchive = ref('');

// Work of the start that main.js begins early; App.vue and ImageViewer.vue only wait for it.
// `photo`: only in a viewer prepared in advance (t_standby.rs), which is complete but hidden: resolves when the photo to
// open has come (and the backend is showing the window). `listening`: the event that brings it will not be missed.
export const standaloneStart: {
  library: Promise<unknown> | null; windowShown: Promise<unknown> | null;
  photo: Promise<unknown> | null; listening: Promise<unknown> | null;
} = { library: null, windowShown: null, photo: null, listening: null };

// Path of the photo whose pixels are on screen now (set by Image.vue once a photo is switched in).
// The thumbnail grid stays over the viewer until the chosen photo is shown, so the previous photo never flashes.
export const standaloneImageShown = ref('');

// Startup timestamp: Rust writes it with its own clock to %TEMP%\lap-standalone-startup.log.
export function standaloneMark(stage: string) {
  if (!standaloneViewer.value) return;
  // (With the time of the event: a busy window delivers the message up to 0.1 s later.)
  void invoke('standalone_mark', { stage, at: Date.now() }).catch(() => {});
}

// Settings the standalone viewer remembers between launches (`standalone-settings.json` in the Lap data folder).
// Everything else starts from the defaults coded in main.js on every launch.
export const STANDALONE_SAVED_KEYS = [
  'zoomStepAtCursor', 'clickToZoom', 'clickToZoomDelayMs', 'panKeyStepPct', 'panBeyondEdges', 'mouseWheelMode', 'fitNoUpscale',
  'viewportLockCarry', 'viewportLockMode', 'hybridFilter', 'hybridSharpness', 'hybridTileSharpness', 'zoomPixelated', 'hideCursorIdle', 'toolbarIconsOnlyPinned', 'toolbarHideOnLoupe', 'toolbarIconsShadow', 'toolbarIconsAdaptive', 'toolbarSelectedNoBackground', 'toolbarToneThemeBelow', 'toolbarToneBlackFrom', 'toolbarToneDarkGreyFrom', 'toolbarToneDarkGreyColor', 'standaloneSettingsWindow',
  'externalApps',
  'upscaleStudioOutDir', 'upscaleSupirDir',
  'upscalerProgram', 'upscalerArgs', 'upscalerModel', 'upscalerModelManual', 'upscalerModelManual2', 'upscalerModelDir', 'upscalerGpu', 'upscalerScale', 'upscalerAuto', 'upscalerServer', 'upscalerIdleMinutes',
  'infoTipEnabled', 'infoTipLine1', 'infoTipLine2', 'infoTipLine3', 'infoTipSeparateBoxes', 'infoTipZoomDecimal',
  'flickPan', 'flickStrengthPct', 'flickSpeedPct', 'flickPower', 'flickWindowMs', 'flickHalfLifeMs', 'flickStaleMs', 'flickMinSpeed',
  'transparencyChecker', 'transparencyCheckerA', 'transparencyCheckerB', 'transparencyCheckerSize', 'transparencyColor',
  'viewerTitleInfo', 'shortcutOverrides', 'standaloneGridSize', 'statusBarFields',
  'navigatorViewMode', 'navigatorZoomThreshold', 'navigatorPortraitVisibleThreshold', 'navigatorViewSize', 'navigatorAdaptiveSize', 'navigatorSharpnessGrid', 'slideShowTransition', 'loadingBackgroundColor',
  'hybridPreview', 'hybridTileMegapixels', 'hybridTilePrefetch', 'hybridTileProgressive', 'hybridTileQuality', 'hybridTileCenter',
  'hybridTileHoverMs', 'hybridTileHoverRadius', 'jpegRam', 'jpegRamMaxMp', 'jpegRamBudgetMb',
  'pngBackendPreview', 'pngBackendMinMp', 'rasterWarm', 'stageBeforeShow', 'showLoadTiming', 'loadTimingFields', 'autoPlayVideo', 'loopVideo',
] as const;

// Saved next to them: the last used settings of the Upscale studio (they live in `config.upscaleStudio`, not in `config.settings`).
export const STANDALONE_STUDIO_KEY = 'upscaleStudio';

// Parse the saved JSON text: only known keys survive (a damaged or foreign file never breaks the start).
export function parseStandaloneSettings(text: string | null | undefined): Record<string, unknown> {
  if (!text) return {};
  try {
    const data = JSON.parse(text);
    if (!data || typeof data !== 'object' || Array.isArray(data)) return {};
    const out: Record<string, unknown> = {};
    for (const key of STANDALONE_SAVED_KEYS) {
      if (data[key] !== undefined && data[key] !== null) out[key] = data[key];
    }
    const studio = data[STANDALONE_STUDIO_KEY];
    if (studio && typeof studio === 'object' && !Array.isArray(studio)) out[STANDALONE_STUDIO_KEY] = studio;
    return out;
  } catch {
    return {};
  }
}

// Current values of the remembered settings, as JSON text (also used to detect a change).
export function snapshotStandaloneSettings(settings: Record<string, any>, studio?: Record<string, any>): string {
  const out: Record<string, unknown> = {};
  for (const key of STANDALONE_SAVED_KEYS) {
    if (settings[key] !== undefined) out[key] = settings[key];
  }
  if (studio) out[STANDALONE_STUDIO_KEY] = studio;
  return JSON.stringify(out);
}

// Save the settings a moment after the last change (one small atomic file write, off the startup path).
export function watchStandaloneSettings(settings: Record<string, any>, initialJson: string, studio?: Record<string, any>) {
  let lastSaved = initialJson;
  let timer: ReturnType<typeof setTimeout> | null = null;
  const flush = () => {
    timer = null;
    const json = snapshotStandaloneSettings(settings, studio);
    if (json === lastSaved) return;
    lastSaved = json;
    void invoke('standalone_save_settings', { json }).catch(console.error);
  };
  return () => {
    if (timer) clearTimeout(timer);
    timer = setTimeout(flush, 600);
  };
}
