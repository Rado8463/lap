import { ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';

// True in the viewer process started from Windows Explorer ("Open with"): it shows files that are
// not in a library, and has no zoom lock and no saved viewports.
export const standaloneViewer = ref(false);

// Path of the file the viewer was started with (set at startup, so the viewer need not ask again).
export const standaloneLaunchFile = ref('');

// Startup timestamp: Rust writes it with its own clock to %TEMP%\lap-standalone-startup.log.
export function standaloneMark(stage: string) {
  if (!standaloneViewer.value) return;
  void invoke('standalone_mark', { stage }).catch(() => {});
}
