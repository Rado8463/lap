import { emit } from '@tauri-apps/api/event';

/** Toggle "keep the viewport lock when changing photos", tell the other windows, return the new value. */
export function toggleViewportLockCarry(config: any): boolean {
  const next = config.settings.viewportLockCarry !== true;
  config.settings.viewportLockCarry = next;
  void emit('settings-viewportLockCarry-changed', next);
  return next;
}
