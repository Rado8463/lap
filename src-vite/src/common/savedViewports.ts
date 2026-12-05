// Per-file saved viewport (zoom level + visible position), similar to the
// "save viewport" feature of Pictureflect Photo Viewer.
//
// Stored in localStorage (shared by the main window and the separate viewer
// window, which run on the same origin). Keyed by absolute file path.

import { invoke } from '@tauri-apps/api/core';
import { ref } from 'vue';

const STORAGE_KEY = 'lap.savedViewports.v1';
const MAX_ENTRIES = 20000;

export interface SavedViewport {
  /** Zoom in physical screen pixels per image pixel (1 = 100 %). Independent of devicePixelRatio. */
  displayScale: number;
  /** Image-content point at the viewport centre, normalised 0..1 (unrotated image space). */
  normX: number;
  normY: number;
  /** Layout width of the image the viewport was captured on (guards against dimension changes). */
  sourceWidth: number;
  savedAt: number;
  /** Viewport lock: the viewport is protected against accidental zoom / pan changes. */
  locked?: boolean;
}

type Store = Record<string, SavedViewport>;

// The picture of a locked viewport kept on disk by the backend (big JPEG / PSD / PSB) is dropped
// together with the lock or the viewport.
function dropLockedViewCache(filePath: string) {
  invoke('remove_viewport_cache', { path: filePath }).catch(() => {});
}

let cache: Store | null = null;

// Bumped whenever the saved viewports change (here or in another window), so that thumbnails showing
// the saved / locked viewport badge update.
export const savedViewportsVersion = ref(0);

function load(): Store {
  if (cache) return cache;
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    cache = raw ? (JSON.parse(raw) as Store) : {};
  } catch {
    cache = {};
  }
  return cache;
}

function persist(store: Store) {
  try {
    const keys = Object.keys(store);
    if (keys.length > MAX_ENTRIES) {
      // Drop the oldest entries.
      keys
        .sort((a, b) => (store[a].savedAt || 0) - (store[b].savedAt || 0))
        .slice(0, keys.length - MAX_ENTRIES)
        .forEach((k) => delete store[k]);
    }
    localStorage.setItem(STORAGE_KEY, JSON.stringify(store));
    savedViewportsVersion.value++;
  } catch (e) {
    console.error('Failed to persist saved viewports:', e);
  }
}

// Another window may have written since we cached.
if (typeof window !== 'undefined') {
  window.addEventListener('storage', (event) => {
    if (event.key === STORAGE_KEY) { cache = null; savedViewportsVersion.value++; }
  });
}

export function getSavedViewport(filePath?: string | null): SavedViewport | null {
  if (!filePath) return null;
  const entry = load()[filePath];
  if (!entry || !(entry.displayScale > 0)) return null;
  return entry;
}

export function setSavedViewport(filePath: string, viewport: Omit<SavedViewport, 'savedAt' | 'locked'>) {
  const store = load();
  // Re-saving keeps the lock flag of the entry.
  const locked = store[filePath]?.locked === true ? true : undefined;
  store[filePath] = { ...viewport, savedAt: Date.now(), ...(locked ? { locked } : {}) };
  persist(store);
}

export function isViewportLocked(filePath?: string | null): boolean {
  return getSavedViewport(filePath)?.locked === true;
}

/** Sets or clears the lock of an existing saved viewport. Returns false when the file has none. */
export function setViewportLocked(filePath: string | null | undefined, locked: boolean): boolean {
  if (!filePath) return false;
  const store = load();
  const entry = store[filePath];
  if (!entry) return false;
  if (locked) entry.locked = true; else { delete entry.locked; dropLockedViewCache(filePath); }
  persist(store);
  return true;
}

export function removeSavedViewport(filePath?: string | null): boolean {
  if (!filePath) return false;
  const store = load();
  if (!(filePath in store)) return false;
  const wasLocked = store[filePath]?.locked === true;
  delete store[filePath];
  persist(store);
  if (wasLocked) dropLockedViewCache(filePath);
  return true;
}
