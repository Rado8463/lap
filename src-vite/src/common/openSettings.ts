import { WebviewWindow } from '@tauri-apps/api/webviewWindow';
import { currentMonitor, availableMonitors } from '@tauri-apps/api/window';
import { standaloneViewer } from '@/common/standalone';
import { config } from '@/common/config';
import { isWin, isMac, SCALE_VALUES } from '@/common/utils';
import { SETTINGS_BASE_WIDTH, SETTINGS_BASE_HEIGHT } from '@/common/constants';

// Size of the Settings window of the standalone viewer when nothing is saved yet (logical pixels), centred on the screen.
const STANDALONE_SETTINGS_WIDTH = 1000;
const STANDALONE_SETTINGS_HEIGHT = 1100;

// Size and position for the Settings window of the standalone viewer: the saved ones (kept between launches) when they
// still fit a connected monitor, otherwise the default size centred. Never bigger than the screen.
async function standaloneSettingsGeometry(scale: number): Promise<Record<string, unknown>> {
  const saved = (config.settings as any).standaloneSettingsWindow;
  let maxW = Infinity;
  let maxH = Infinity;
  try {
    const monitor = await currentMonitor();
    if (monitor) {
      maxW = Math.max(400, monitor.size.width / monitor.scaleFactor - 40);
      maxH = Math.max(400, monitor.size.height / monitor.scaleFactor - 80);
    }
  } catch {
    // no monitor information: the default size is used as it is
  }
  const minW = Math.round(SETTINGS_BASE_WIDTH * scale);
  const minH = Math.round(SETTINGS_BASE_HEIGHT * scale);
  const clamp = (value: number, min: number, max: number) => Math.round(Math.min(max, Math.max(min, value)));
  const hasSaved = saved && Number.isFinite(saved.width) && Number.isFinite(saved.height);
  const width = clamp(hasSaved ? saved.width : STANDALONE_SETTINGS_WIDTH * scale, minW, Math.max(minW, maxW));
  const height = clamp(hasSaved ? saved.height : STANDALONE_SETTINGS_HEIGHT * scale, minH, Math.max(minH, maxH));
  if (hasSaved && Number.isFinite(saved.x) && Number.isFinite(saved.y)) {
    try {
      // The saved corner must still lie on a connected monitor (a monitor may have been unplugged since).
      const monitors = await availableMonitors();
      const visible = monitors.some((m) => {
        const f = m.scaleFactor || 1;
        const left = m.position.x / f;
        const top = m.position.y / f;
        return saved.x + 100 >= left && saved.x + 100 < left + m.size.width / f && saved.y + 30 >= top && saved.y + 30 < top + m.size.height / f;
      });
      if (visible) return { width, height, x: Math.round(saved.x), y: Math.round(saved.y) };
    } catch {
      // fall through to centring
    }
  }
  return { width, height, center: true };
}

// Open (or bring to the front) the Settings window from a viewer window (the standalone viewer has no Home view).
// Same window options as the Home view uses.
export async function openSettingsWindow() {
  let existing: WebviewWindow | null = null;
  try {
    existing = await WebviewWindow.getByLabel('settings');
  } catch (error) {
    console.error('Failed to look up settings window:', error);
  }

  if (existing) {
    try {
      if (isWin && await existing.isMinimized()) await existing.unminimize();
      await existing.show();
      if (isWin) await existing.setFocus();
      return;
    } catch (error) {
      console.error('Failed to show existing settings window, recreating:', error);
      try {
        await existing.destroy();
      } catch (destroyError) {
        console.error('Failed to destroy stale settings window:', destroyError);
      }
    }
  }

  const scale = SCALE_VALUES.find((item) => item === Number(config.settings.scale)) ?? 1;
  const options: any = {
    url: '/settings',
    title: 'Settings',
    width: Math.round(SETTINGS_BASE_WIDTH * scale),
    height: Math.round(SETTINGS_BASE_HEIGHT * scale),
    ...(standaloneViewer.value ? await standaloneSettingsGeometry(scale) : {}),
    minWidth: Math.round(SETTINGS_BASE_WIDTH * scale),
    minHeight: Math.round(SETTINGS_BASE_HEIGHT * scale),
    resizable: true,
    maximizable: false,
    visible: false, // shown by the Settings view after it has mounted
    transparent: true,
    decorations: isMac,
    ...(isMac && {
      titleBarStyle: 'Overlay',
      hiddenTitle: true,
      minimizable: false,
    }),
  };
  new WebviewWindow('settings', options);
}
