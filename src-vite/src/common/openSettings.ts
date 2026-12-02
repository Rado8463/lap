import { WebviewWindow } from '@tauri-apps/api/webviewWindow';
import { config } from '@/common/config';
import { isWin, isMac, SCALE_VALUES } from '@/common/utils';
import { SETTINGS_BASE_WIDTH, SETTINGS_BASE_HEIGHT } from '@/common/constants';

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
