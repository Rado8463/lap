import { emit } from '@tauri-apps/api/event';

/** Toggle "keep the viewport lock when changing photos", tell the other windows, return the new value. */
export function toggleViewportLockCarry(config: any): boolean {
  const next = config.settings.viewportLockCarry !== true;
  config.settings.viewportLockCarry = next;
  void emit('settings-viewportLockCarry-changed', next);
  return next;
}

/** Switch the viewport lock mode (0 = block zoom / pan input, 1 = input stays free), tell the other windows, return the new mode. */
export function toggleViewportLockMode(config: any): number {
  const next = config.settings.viewportLockMode === 1 ? 0 : 1;
  config.settings.viewportLockMode = next;
  void emit('settings-viewportLockMode-changed', next);
  return next;
}
