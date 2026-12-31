<template>
  <!-- Thumbnails of the folder of the opened photo (standalone viewer): Enter / T opens it, T goes back to the photo, Esc quits. -->
  <div
    class="fixed inset-0 z-[200] flex flex-col select-none text-base-content/70"
    style="background-color: #000000;"
    @contextmenu.capture="onContextMenu"
    @wheel.capture="onCtrlWheel"
    @pointermove="onPointerMove"
  >
    <div v-if="!config.settings.autoHideBars" class="absolute top-0 left-0 right-0 h-[2.375rem] z-10 px-3 flex items-center gap-3 text-sm pointer-events-none">
      <span class="truncate text-base-content/80">{{ folderName }}</span>
      <span class="ml-auto shrink-0 text-base-content/40" :title="sizeHint">{{ gridSize }} px</span>
      <span v-if="selectedIdSet.size > 1" class="shrink-0 text-primary/80">{{ selectedIdSet.size }} &#10003;</span>
      <span class="shrink-0 text-base-content/40">{{ position }}</span>
    </div>
    <div class="flex-1 min-h-0">
      <GridView
        ref="gridRef"
        :selected-item-index="selectedIndex"
        :fileList="gridRows"
        :group-by="grouped ? GROUP.ALBUM : 0"
        :content-ready="ready"
        :empty-message="emptyMessage"
        :empty-hint="''"
        :grid-size="gridSize"
        :extra-selected-ids="selectedIdSet"
        @item-clicked="onClicked"
        @item-dblclicked="onOpen"
        @item-drag-start="onItemDragStart"
        @item-drag="onItemDrag"
        @item-drag-end="onItemDragEnd"
        @grid-size-change="onGridSize"
        @scroll="onGridScroll"
      />
    </div>
    <!-- Info of the thumbnail under the keyboard cursor / the mouse (the same status bar as in the viewer). -->
    <div class="shrink-0 h-8 bg-base-300/80" data-grid-statusbar>
      <StatusBar
        :selected-file="infoFile"
        :selected-item-index="infoIndex"
        :total-file-count="fileList.length"
        :total-file-size="totalSize"
        :is-embedded="true"
      />
    </div>
    <!-- F2: rename the file under the keyboard cursor. -->
    <MessageBox
      v-if="showRenameMsgbox"
      :title="$t('msgbox.rename_file.title')"
      :showInput="true"
      :inputText="renamingFileName.name"
      :inputPlaceholder="$t('msgbox.rename_file.placeholder')"
      :inputExtension="renamingFileName.ext"
      :needValidateInput="true"
      :OkText="$t('msgbox.rename_file.ok')"
      :cancelText="$t('msgbox.cancel')"
      :errorMessage="renameErrorMessage"
      @ok="onRenameFile"
      @cancel="showRenameMsgbox = false"
      @reset="renameErrorMessage = ''"
    />
    <!-- Del / Shift+Del: the selected photos (or the one under the cursor) to the trash / deleted permanently. -->
    <MessageBox
      v-if="deleteTargets.length"
      :title="deletePermanently ? $t('msgbox.file_delete.title', deleteTargets.length) : $t('msgbox.move_to_trash.title')"
      :message="deleteMessage"
      :OkText="deletePermanently ? $t('msgbox.file_delete.confirm', deleteTargets.length) : $t('msgbox.move_to_trash.ok')"
      :cancelText="$t('msgbox.cancel')"
      :fixedRedOk="true"
      :isLoading="deleting"
      @ok="onDeleteConfirmed"
      @cancel="deleteTargets = []"
    />
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, shallowRef, toRaw, watch } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { config } from '@/common/config';
import { getThumbUrl, extractFileName, combineFileName, isMac, isLinux } from '@/common/utils';
import { thumbnailProfile } from '@/common/thumbnailProfiles';
import GridView from '@/components/GridView.vue';
import StatusBar from '@/components/StatusBar.vue';
import { getFileInfo, renameFile, openFilesWithApp, deleteFile, deleteFilePermanently } from '@/common/api';
import { matchesShortcut, ShortcutPlatform } from '@/common/shortcuts';
import MessageBox from '@/components/MessageBox.vue';
import { useI18n } from 'vue-i18n';
import { useUIStore } from '@/stores/uiStore';
import { useToast } from '@/common/toast';
import { getAspectRatio } from '@/common/layout';
import { GROUP } from '@/common/constants';
import { standaloneArchive } from '@/common/standalone';
import { MAX_NATIVE_DRAG_FILES, createDragPreview, startNativeFileDrag } from '@/common/nativeDrag';

const props = defineProps<{
  files: string[];
  /** Folder an opened archive was unpacked to: when the files lie in several folders below it, the grid shows a header per folder. */
  root?: string;
  currentIndex: number;
  /** The grid stays loaded when hidden (v-show); only the visible one reacts to keys. */
  active: boolean;
}>();
const emit = defineEmits<{
  (e: 'select', index: number): void;
  (e: 'close'): void;
  (e: 'exit'): void;
  /** A file was renamed: the viewer updates its own list (viewerIndex = position in the viewer's list). */
  (e: 'renamed', payload: { index: number; name: string; path: string }): void;
  /** Files were deleted: `indexes` are their former positions in the viewer's list, `cursor` the new position of the photo under the cursor. */
  (e: 'deleted', payload: { indexes: number[]; cursor: number }): void;
}>();

const uiStore = useUIStore();
const { t } = useI18n();
const gridRef = ref<any>(null);
const fileList = ref<any[]>([]);
const toast = useToast();

// An archive can hold several folders: their photos are shown together, one header row per folder
// (like the "Album" grouping of the library). `fileList` stays the flat list of the photos (cursor, status bar, keys);
// only what the GridView draws gets the header rows, and `file_index` points back into `fileList`.
function relativeDir(filePath: string): string {
  const norm = (s: string) => s.replace(/\\/g, '/');
  const path = norm(filePath);
  const root = norm(props.root || '').replace(/\/+$/, '');
  const dir = path.slice(0, Math.max(0, path.lastIndexOf('/')));
  if (root && dir.toLowerCase().startsWith(root.toLowerCase())) return dir.slice(root.length).replace(/^\/+/, '');
  return dir;
}
const archiveName = computed(() => extractFileName(String(standaloneArchive.value || '').split(/[\\/]/).pop() || '').name || '');
const gridRows = computed<any[]>(() => {
  const list = fileList.value;
  if (!props.root || list.length === 0) return list;
  const dirs = list.map(item => relativeDir(String(item.file_path || '')));
  if (new Set(dirs).size <= 1) return list;
  const rows: any[] = [];
  let start = 0;
  while (start < list.length) {
    let end = start;
    while (end + 1 < list.length && dirs[end + 1] === dirs[start]) end++;
    const groupId = `dir-${start}`;
    rows.push({
      type: 'group',
      id: `group-row-${groupId}`,
      group_id: groupId,
      label: dirs[start] || archiveName.value || '/',
      count: end - start + 1,
    });
    for (let i = start; i <= end; i++) {
      rows.push({ type: 'item', id: `item-row-${list[i].id}`, group_id: groupId, file_index: i, file: list[i] });
    }
    start = end + 1;
  }
  return rows;
});
const grouped = computed(() => gridRows.value !== fileList.value);
const ready = ref(false);
const selectedIndex = ref(Math.max(0, props.currentIndex));
// Size of the thumbnails: the same range as the size slider of Lap (it depends on the thumbnail quality setting).
const sizeRange = computed(() => thumbnailProfile(config.settings.thumbnailSize));
const gridSize = computed({
  get: () => Math.min(sizeRange.value.maxGridSize, Math.max(sizeRange.value.minGridSize, Number((config.settings as any).standaloneGridSize) || 240)),
  set: (value: number) => { (config.settings as any).standaloneGridSize = value; },
});
// The slider of Lap runs 0 - 100 over this range: position = (size - min) / (max - min) * 100.
const sizeHint = computed(() => {
  const { minGridSize, maxGridSize } = sizeRange.value;
  const position = Math.round((gridSize.value - minGridSize) / (maxGridSize - minGridSize) * 100);
  return `Lap slider position ${position} (${minGridSize} - ${maxGridSize} px)`;
});
const emptyMessage = ref('');

// Status bar: the thumbnail under the keyboard cursor or the mouse (the last one that moved wins).
// The grid has only the basic data of the files (name, size, dimensions, date); the deep metadata
// (EXIF ...) is read for that one file once the cursor rests on it, and kept.
const infoIndex = ref(selectedIndex.value);
const deepInfo = reactive<Record<number, any>>({});
const infoFile = computed(() => {
  const item = fileList.value[infoIndex.value];
  if (!item) return null;
  if (item.isPlaceholder) return { ...item, width: 0, height: 0 };   // only estimated until the file is read
  const deep = deepInfo[item.id];
  return deep ? { ...item, ...deep, thumbnail: item.thumbnail } : item;
});
const totalSize = computed(() => fileList.value.reduce((sum, item) => sum + (Number(item.size) || 0), 0));
let infoTimer: ReturnType<typeof setTimeout> | null = null;
watch(() => fileList.value[infoIndex.value]?.id, () => {
  if (infoTimer) clearTimeout(infoTimer);
  const item = fileList.value[infoIndex.value];
  if (!item || item.isPlaceholder || deepInfo[item.id]) return;
  infoTimer = setTimeout(async () => {
    try {
      await invoke('standalone_complete', { fileId: item.id });
      const info = await getFileInfo(item.id);
      if (info) deepInfo[item.id] = info;
    } catch (error) {
      console.error(error);
    }
  }, 150);
});

// Thumbnails near the visible ones are made ahead (like the main grid of Lap, which keeps a buffer of a few
// screens loaded): a few requests at a time, the nearest to the visible area first, so scrolling and moving the
// cursor meet thumbnails that are already cached. It stops as soon as a photo is chosen, so it never competes
// with the decoding of that photo. The responses are cacheable, so the tiles take them from the browser cache.
const PREFETCH_CONCURRENCY = 6;   // the backend makes at least 8 at a time: some are always free for the visible tiles
const PREFETCH_LIMIT = 600;
const prefetched = new Set<number>();
let prefetchActive = 0;
let prefetchStopped = false;
let prefetchCenter = 0;
let scrollTimer: ReturnType<typeof setTimeout> | null = null;

function nextPrefetchIndex(): number {
  const count = fileList.value.length;
  for (let distance = 0; distance <= PREFETCH_LIMIT; distance++) {
    for (const index of distance === 0 ? [prefetchCenter] : [prefetchCenter + distance, prefetchCenter - distance]) {
      if (index < 0 || index >= count) continue;
      const item = fileList.value[index];
      if (!item.isPlaceholder && !prefetched.has(Number(item.id))) return index;
    }
  }
  return -1;
}

function pumpPrefetch() {
  while (!prefetchStopped && prefetchActive < PREFETCH_CONCURRENCY) {
    const index = nextPrefetchIndex();
    if (index < 0) return;
    prefetched.add(Number(fileList.value[index].id));
    const url = String(fileList.value[index]?.thumbnail || '');
    if (!url || url.startsWith('data:')) continue;
    prefetchActive++;
    fetch(url).then(response => response.arrayBuffer()).catch(() => {}).finally(() => {
      prefetchActive--;
      pumpPrefetch();
    });
  }
}

function setPrefetchCenter(index: number) {
  prefetchCenter = Math.max(0, index);
  pumpPrefetch();
}

// After scrolling: the middle of the tiles that are on screen (the grid renders only those and a small margin).
function onGridScroll() {
  if (scrollTimer) clearTimeout(scrollTimer);
  scrollTimer = setTimeout(() => {
    if (!allLoaded.value) {   // files that are not loaded yet have no tiles: go by the layout
      if (placeholderInView()) applyHeld();
      setPrefetchCenter(indexAtOffset(window.innerHeight / 2));
      return;
    }
    const tiles = document.querySelectorAll('[id^="item-"]');
    let low = Infinity;
    let high = -1;
    tiles.forEach((tile) => {
      const index = Number(tile.id.slice(5));
      if (Number.isInteger(index)) { low = Math.min(low, index); high = Math.max(high, index); }
    });
    if (high >= 0) setPrefetchCenter(Math.round((low + high) / 2));
  }, 120);
}

// Loading of the list. The grid opens with the files around the current photo; the rest is filled in afterwards, always
// the files nearest to the visible area first. A file that is not loaded yet is in the list as a placeholder, so the
// positions, the count and the scroll height are right from the start (VirtualScroll keeps the visible rows in place
// when the real dimensions arrive). It pauses while a photo is shown, so it never competes with opening one.
const NEXT_BATCH = 600;
const allLoaded = ref(false);
const unreadable = new Set<string>();   // paths the backend could not register: they leave the list at the end
let loadingRest = false;
let unmounted = false;

// Enough for about two screens of thumbnails of the current size.
function firstBatchSize(): number {
  const size = gridSize.value;
  const screen = Math.ceil(window.innerHeight / size + 1) * Math.ceil(window.innerWidth / size);
  return Math.min(1500, Math.max(300, screen * 2));
}

function toGridItem(item: any, viewerIndex: number) {
  return {
    ...item,
    thumbnail: getThumbUrl(item.id, false, Number(config.settings.thumbnailSize) || 0, Number(item.modified_at || 0)),
    viewerIndex,
  };
}

// The last thumbnail of the row at `offset` pixels below the top edge of the window.
function indexAtOffset(offset: number): number {
  const grid = gridRef.value;
  const target = Number(grid?.getScrollTop?.() || 0) + offset;
  let low = 0;
  let high = fileList.value.length - 1;
  while (low < high) {
    const mid = Math.ceil((low + high) / 2);
    if (Number(grid?.getItemTop?.(mid) ?? 0) <= target) low = mid; else high = mid - 1;
  }
  return low;
}

// Loaded files above the visible area, by path. In the Justified view their real dimensions change where the rows
// below them break, so the visible thumbnails would be rearranged after every batch: they are put in all at once when
// the whole folder is loaded, or earlier when the view gets to them.
const held = new Map<string, any>();
const VIEW_MARGIN = 60;   // thumbnails around the visible ones that count as visible

function placeholderInView(): boolean {
  const from = Math.max(0, indexAtOffset(0) - VIEW_MARGIN);
  const to = indexAtOffset(window.innerHeight) + VIEW_MARGIN;
  return toRaw(fileList.value).slice(from, to + 1).some((item: any) => item.isPlaceholder);
}

function applyHeld() {
  if (held.size === 0) return;
  const items = [...held.values()];
  held.clear();
  applyLoaded(items);
}

// The files of the list that are not loaded yet, the nearest to `center` first.
function nextPaths(from: number, limit: number): string[] {
  const list = toRaw(fileList.value);
  const center = Math.max(0, Math.min(from, list.length - 1));
  const paths: string[] = [];
  for (let distance = 0; distance < list.length && paths.length < limit; distance++) {
    for (const index of distance === 0 ? [center] : [center + distance, center - distance]) {
      const item = list[index];
      if (item?.isPlaceholder && !unreadable.has(item.file_path) && !held.has(item.file_path)) paths.push(item.file_path);
    }
  }
  return paths;
}

// Puts loaded files in the places of their placeholders (looked up by path: the list may have changed meanwhile).
function applyLoaded(items: any[]) {
  const byPath = new Map<string, any>(items.map(item => [String(item.file_path), item]));
  const newIds = new Map<number, number>();
  const list = toRaw(fileList.value).map((old: any) => {
    const item = old.isPlaceholder ? byPath.get(old.file_path) : undefined;
    if (!item) return old;
    newIds.set(Number(old.id), Number(item.id));
    return toGridItem(item, old.viewerIndex);
  });
  if (newIds.size === 0) return;
  fileList.value = list;
  if ([...selectedIdSet.value].some(id => newIds.has(id))) {
    selectedIdSet.value = new Set([...selectedIdSet.value].map(id => newIds.get(id) ?? id));
  }
}

// Files that could not be read are not shown.
function dropUnreadable() {
  if (unreadable.size === 0) return;
  let before = 0;   // kept files in front of the cursor = the new position of the cursor
  const kept = toRaw(fileList.value).filter((item: any, position: number) => {
    if (item.isPlaceholder && unreadable.has(item.file_path)) return false;
    if (position < selectedIndex.value) before++;
    return true;
  });
  if (kept.length === fileList.value.length) return;
  clearSelection();
  fileList.value = kept;
  selectedIndex.value = Math.max(0, Math.min(before, kept.length - 1));
  infoIndex.value = selectedIndex.value;
  anchorIndex = selectedIndex.value;
}

async function loadRest() {
  if (loadingRest || allLoaded.value) return;
  loadingRest = true;
  try {
    while (!unmounted && props.active && !prefetchStopped) {
      const paths = nextPaths(prefetchCenter, NEXT_BATCH);
      if (paths.length === 0) {
        applyHeld();
        dropUnreadable();
        allLoaded.value = true;
        return;
      }
      let items: any[] = [];
      try {
        items = await invoke('standalone_register_many', { filePaths: paths });
      } catch (error) {
        console.error('Failed to load files of the folder:', error);
      }
      if (unmounted) return;
      const loaded = new Set(items.map(item => String(item.file_path)));
      for (const path of paths) if (!loaded.has(path)) unreadable.add(path);
      if (!props.active || placeholderInView()) {
        for (const item of items) held.set(String(item.file_path), item);
        applyHeld();
      } else {
        const lastVisible = indexAtOffset(window.innerHeight);
        const below = new Set<string>();
        toRaw(fileList.value).forEach((item: any, index: number) => {
          if (index > lastVisible && item.isPlaceholder) below.add(item.file_path);
        });
        for (const item of items) if (!below.has(String(item.file_path))) held.set(String(item.file_path), item);
        applyLoaded(items.filter(item => below.has(String(item.file_path))));
      }
      pumpPrefetch();
      await nextTick();
    }
  } finally {
    loadingRest = false;
  }
}

// The given items once they are loaded (those that could not be read are left out).
async function whenLoaded(items: any[]): Promise<any[]> {
  if (!items.some(item => item.isPlaceholder)) return items;
  while (!allLoaded.value && !unmounted) {
    void loadRest();
    await new Promise(resolve => setTimeout(resolve, 50));
  }
  const byPath = new Map<string, any>(fileList.value.map(item => [String(item.file_path), item]));
  return items.map(item => byPath.get(String(item.file_path))).filter(item => item && !item.isPlaceholder);
}

// Real mouse movement only: tiles sliding under a resting mouse (keyboard scrolling) must not take over.
function onPointerMove(event: PointerEvent) {
  if (!event.movementX && !event.movementY) return;
  const tile = (event.target as HTMLElement | null)?.closest?.('[id^="item-"]');
  if (!tile) return;
  const index = Number(tile.id.slice(5));
  if (Number.isInteger(index) && index >= 0 && index < fileList.value.length) infoIndex.value = index;
}

const folderName = computed(() => {
  const first = props.files[0] || '';
  const parts = first.split(/[\\/]/);
  parts.pop();
  return parts.join('\\') || first;
});
const position = computed(() => (fileList.value.length > 0 ? `${selectedIndex.value + 1} / ${fileList.value.length}` : ''));

function setSize(value: number) {
  const { minGridSize, maxGridSize } = sizeRange.value;
  gridSize.value = Math.min(maxGridSize, Math.max(minGridSize, Math.round(value)));
}

function onGridSize(value: unknown) {
  setSize(Number(value) || gridSize.value);
}

// Ctrl + wheel: thumbnail size (10 px per notch).
function onCtrlWheel(event: WheelEvent) {
  if (!event.ctrlKey) return;
  event.preventDefault();
  event.stopPropagation();
  setSize(gridSize.value + (event.deltaY < 0 ? 10 : -10));
}

// Multi-selection (Ctrl / Shift + click, Shift + arrows, Ctrl+A): it lives only in this grid, which is loaded when the
// thumbnails are opened for the first time, so the opening of a photo does not pay for it. Without a selection the photo
// under the cursor is the one that counts (dragging it out, ...).
const selectedIdSet = shallowRef<Set<number>>(new Set());
let anchorIndex = -1;

function clearSelection() {
  if (selectedIdSet.value.size > 0) selectedIdSet.value = new Set();
}

function selectRange(from: number, to: number) {
  const low = Math.max(0, Math.min(from, to));
  const high = Math.min(fileList.value.length - 1, Math.max(from, to));
  const next = new Set<number>();
  for (let i = low; i <= high; i++) {
    const id = Number(fileList.value[i]?.id);   // negative: not loaded yet, replaced in applyLoaded
    if (id) next.add(id);
  }
  selectedIdSet.value = next;
}

function selectedItems(): any[] {
  if (selectedIdSet.value.size === 0) {
    const item = fileList.value[selectedIndex.value];
    return item ? [item] : [];
  }
  return fileList.value.filter(item => selectedIdSet.value.has(Number(item.id)));
}

function onClicked(index: number, modifiers?: { shiftKey?: boolean; ctrlKey?: boolean; metaKey?: boolean } | boolean) {
  if (!(index >= 0 && index < fileList.value.length)) return;
  const mods = typeof modifiers === 'object' && modifiers ? modifiers : {};
  if (mods.shiftKey) {
    selectRange(anchorIndex >= 0 ? anchorIndex : selectedIndex.value, index);
  } else if (mods.ctrlKey || mods.metaKey) {
    const next = new Set(selectedIdSet.value);
    if (next.size === 0) {
      const current = Number(fileList.value[selectedIndex.value]?.id);
      if (current > 0) next.add(current);
    }
    const id = Number(fileList.value[index]?.id);
    if (next.has(id)) next.delete(id); else next.add(id);
    selectedIdSet.value = next;
    anchorIndex = index;
  } else {
    clearSelection();
    anchorIndex = index;
  }
  selectedIndex.value = index;
  infoIndex.value = index;
}

// Dragging out to another program (Photoshop, Explorer, Claude ...): the selected photos, or the dragged one when it is
// not part of the selection. The grid reports the start after 6 px; the native drag begins after a longer pull, so a
// click that slips a little (pen) never starts it. No thumbnail is read or decoded here: the preview is the tile's own picture.
const DRAG_OUT_DISTANCE = 12;
let dragCandidate: { x: number; y: number; index: number } | null = null;

function onItemDragStart(payload: { event: PointerEvent; index: number }) {
  if (!fileList.value[payload.index]?.file_path) return;
  dragCandidate = { x: payload.event.clientX, y: payload.event.clientY, index: payload.index };
}

function onItemDrag(event: PointerEvent) {
  const start = dragCandidate;
  if (!start || !(event.buttons & 1)) return;
  if (Math.hypot(event.clientX - start.x, event.clientY - start.y) < DRAG_OUT_DISTANCE) return;
  dragCandidate = null;
  void startDragOut(start.index);
}

function onItemDragEnd() {
  dragCandidate = null;
}

async function startDragOut(index: number) {
  const dragged = fileList.value[index];
  if (!dragged) return;
  if (!selectedIdSet.value.has(Number(dragged.id))) {
    clearSelection();
    anchorIndex = index;
    selectedIndex.value = index;
    infoIndex.value = index;
  }
  const paths = selectedItems().map(item => String(item?.file_path || '')).filter(Boolean);
  gridRef.value?.cancelPointerDrag?.();
  if (paths.length === 0) return;
  if (paths.length > MAX_NATIVE_DRAG_FILES) {
    toast.warning(t('tooltip.drag_out.too_many', { count: MAX_NATIVE_DRAG_FILES }));
    return;
  }
  const preview = createDragPreview(document.getElementById(`item-${index}`)?.querySelector('img') as HTMLImageElement | null);
  try {
    await startNativeFileDrag(paths, preview);
  } catch (error) {
    console.error('Native file drag failed:', error);
    toast.error(t('tooltip.drag_out.failed'));
  }
}

// Opens the photo in the viewer: `select` carries the index of the file in the viewer's list.
function onOpen(index: number) {
  const item = fileList.value[index];
  if (!item) return;
  prefetchStopped = true;
  emit('select', Number(item.viewerIndex));
}

function move(next: number) {
  const count = fileList.value.length;
  if (count === 0) return;
  selectedIndex.value = Math.min(count - 1, Math.max(0, next));
  infoIndex.value = selectedIndex.value;
  setPrefetchCenter(selectedIndex.value);
  void nextTick(() => gridRef.value?.scrollToItem?.(selectedIndex.value, false));
}

// Up / down (and page up / down): the grid knows where the thumbnails are, so in the Justified view (rows of
// different lengths) the cursor goes to the thumbnail right above / below, not a fixed number of places away.
function moveVertical(direction: 'up' | 'down', page: boolean, columns: number) {
  const target = Number(gridRef.value?.getNextItemIndex?.(selectedIndex.value, direction, page));
  if (Number.isInteger(target) && target >= 0) {
    move(target);
    return;
  }
  const step = columns * (page ? 4 : 1);
  move(selectedIndex.value + (direction === 'down' ? step : -step));
}

// F2: rename the file under the keyboard cursor. The list keeps its order until the next start
// (the cursor stays on the renamed file).
const showRenameMsgbox = ref(false);
const renamingFileName = ref<{ name?: string; ext?: string }>({});
const renameErrorMessage = ref('');
let renamingItem: any = null;
function openRenameDialog() {
  if (standaloneArchive.value) {
    toast.warning(t('standalone_archive.read_only'));
    return;
  }
  const item = fileList.value[selectedIndex.value];
  if (!item?.file_path || !item?.name || item.isPlaceholder) return;
  renamingItem = item;
  renamingFileName.value = extractFileName(item.name);
  renameErrorMessage.value = '';
  showRenameMsgbox.value = true;
}
async function onRenameFile(newName: string) {
  const item = renamingItem;
  if (!item) { showRenameMsgbox.value = false; return; }
  const fileName = combineFileName(newName, renamingFileName.value.ext ?? '');
  if (fileName === item.name) {
    showRenameMsgbox.value = false;
    return;
  }
  let newPath;
  try {
    newPath = await renameFile(item.id, item.file_path, fileName);
  } catch (error) {
    renameErrorMessage.value = `${t('msgbox.rename_file.error')}: ${String(error)}`;
    return;
  }
  if (!newPath) {
    renameErrorMessage.value = t('msgbox.rename_file.error');
    return;
  }
  item.name = fileName;
  item.file_path = newPath;
  if (deepInfo[item.id]) Object.assign(deepInfo[item.id], { name: fileName, file_path: newPath });
  emit('renamed', { index: item.viewerIndex, name: fileName, path: String(newPath) });
  showRenameMsgbox.value = false;
  renameErrorMessage.value = '';
  renamingItem = null;
}

// Del / Shift+Del. The files leave the grid in place (no reload, the scroll position stays) and the cursor goes to
// the photo that follows the deleted ones.
const deleteTargets = shallowRef<any[]>([]);
const deletePermanently = ref(false);
const deleting = ref(false);
const deleteMessage = computed(() => {
  const targets = deleteTargets.value;
  if (targets.length === 0) return '';
  const name = targets[0]?.name || '';
  if (!deletePermanently.value) {
    return targets.length === 1
      ? t('msgbox.move_to_trash.file_content', { file: name })
      : t('msgbox.move_to_trash.files_content', { count: targets.length });
  }
  const what = targets.length === 1
    ? t('msgbox.permanent_delete.file_content', { file: name })
    : t('msgbox.permanent_delete.files_content', { count: targets.length });
  return `${what}\n${t('msgbox.file_delete.irreversible')}`;
});

function openDeleteDialog(permanently: boolean) {
  if (deleting.value || !ready.value) return;
  if (standaloneArchive.value) {
    toast.warning(t('standalone_archive.read_only'));
    return;
  }
  const targets = selectedItems();
  if (targets.length === 0) return;
  deletePermanently.value = permanently;
  deleteTargets.value = targets;
}

async function onDeleteConfirmed() {
  if (deleting.value) return;
  const permanently = deletePermanently.value;
  const kind = permanently ? 'msgbox.permanent_delete' : 'msgbox.move_to_trash';
  deleting.value = true;
  const targets = await whenLoaded(deleteTargets.value);
  const deleted = new Set<number>();
  let failed = deleteTargets.value.length - targets.length;
  for (const item of targets) {
    if (deleted.has(Number(item.id))) continue;   // already gone with its RAW / JPEG pair
    try {
      const result: any = permanently
        ? await deleteFilePermanently(item.id, item.file_path)
        : await deleteFile(item.id, item.file_path);
      (result?.deletedFileIds ?? []).forEach((id: number) => deleted.add(Number(id)));
      if (!deleted.has(Number(item.id))) failed++;
    } catch (error) {
      console.error('Failed to delete file:', error);
      failed++;
    }
  }
  deleting.value = false;
  deleteTargets.value = [];
  if (failed > 0) toast.error(t(`${kind}.files_error`));
  if (deleted.size === 0) return;
  const done = targets.filter(item => deleted.has(Number(item.id)));
  if (done.length === 1) toast.success(t(`${kind}.file_success`, { file: done[0].name }));
  else if (done.length > 1) toast.success(t(`${kind}.files_success`, { count: done.length }));
  removeFromList(deleted);
}

function removeFromList(deleted: Set<number>) {
  const indexes = fileList.value.filter(item => deleted.has(Number(item.id))).map(item => Number(item.viewerIndex));
  if (!removeViewerIndexes(indexes)) return;
  const current = fileList.value[selectedIndex.value];
  emit('deleted', { indexes, cursor: current ? Number(current.viewerIndex) : -1 });
}

// Takes files out of the loaded grid in place. `removed` holds their positions in the viewer's list; the viewer also
// calls this when a photo is deleted on the full screen, so the thumbnails are not loaded again.
function removeViewerIndexes(removed: number[]): boolean {
  if (!ready.value || removed.length === 0) return false;
  const gone = new Set(removed);
  const kept: any[] = [];
  let before = 0;   // kept files in front of the cursor = the new position of the cursor
  fileList.value.forEach((item, position) => {
    if (gone.has(Number(item.viewerIndex))) return;
    if (position < selectedIndex.value) before++;
    kept.push(item);
  });
  for (const item of kept) {
    item.viewerIndex -= removed.filter(index => index < item.viewerIndex).length;
  }
  const cursor = Math.max(0, Math.min(before, kept.length - 1));
  clearSelection();
  fileList.value = kept;
  selectedIndex.value = cursor;
  infoIndex.value = cursor;
  anchorIndex = cursor;
  if (!props.active) return true;   // hidden: the grid scrolls to the cursor when it is shown again
  void nextTick(() => {
    gridRef.value?.refreshLayout?.();
    void nextTick(() => {
      gridRef.value?.scrollToItem?.(cursor, false);
      setPrefetchCenter(cursor);
    });
  });
  return true;
}
defineExpose({ removeViewerIndexes });

// No context menu in the grid, except on the status bar (Customize Status Bar...).
function onContextMenu(event: MouseEvent) {
  if ((event.target as HTMLElement | null)?.closest?.('[data-grid-statusbar]')) return;
  event.preventDefault();
  event.stopPropagation();
}

const shortcutPlatform: ShortcutPlatform = isMac ? 'mac' : (isLinux ? 'linux' : 'windows');

// Ctrl+Shift+X: the photo under the keyboard cursor opens in the external editor (Settings > Image View > External apps).
async function openSelectedInExternalApp() {
  const item = fileList.value[selectedIndex.value];
  const path = String(item?.file_path || '');
  if (!path) return;
  const appPath = String(config.defaultExternalApp(Number(item?.file_type) === 2 ? 'video' : 'image')?.path || '');
  if (!appPath) {
    toast.warning(t('tooltip.open_external.no_app'));
    return;
  }
  try {
    await openFilesWithApp([path], appPath);
  } catch (error) {
    console.error('Failed to open external app:', error);
    toast.error(t('tooltip.open_external.failed'));
  }
}

function handleKeyDown(event: KeyboardEvent) {
  if (!props.active) return;
  // A dialog (status bar fields) is open over the grid: it handles the keys itself.
  if (uiStore.inputStack.length > 0) return;
  if (matchesShortcut('file.openExternalApp', event, shortcutPlatform)) {
    event.preventDefault();
    event.stopImmediatePropagation();   // the viewer underneath would open its own photo
    if (!event.repeat) void openSelectedInExternalApp();
    return;
  }
  const permanent = matchesShortcut('file.deletePermanently', event, shortcutPlatform);
  if (permanent || matchesShortcut('file.trash', event, shortcutPlatform)) {
    event.preventDefault();
    event.stopImmediatePropagation();
    if (!event.repeat) openDeleteDialog(permanent);
    return;
  }
  if ((event.ctrlKey || event.metaKey) && !event.shiftKey && !event.altKey && event.key.toLowerCase() === 'a') {
    event.preventDefault();
    event.stopImmediatePropagation();
    selectRange(0, fileList.value.length - 1);
    anchorIndex = selectedIndex.value;
    return;
  }
  if (event.ctrlKey || event.metaKey || event.altKey) return;
  if (event.key === '+' || event.key === '=' || event.key === '-') {
    event.preventDefault();
    event.stopImmediatePropagation();
    setSize(gridSize.value + (event.key === '-' ? -10 : 10));
    return;
  }
  const columns = Math.max(1, Number(gridRef.value?.getColumnCount?.() || 1));
  let handled = true;
  const navigates = ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'PageUp', 'PageDown', 'Home', 'End'].includes(event.key);
  if (navigates && event.shiftKey && anchorIndex < 0) anchorIndex = selectedIndex.value;
  switch (event.key) {
    case 'ArrowLeft': move(selectedIndex.value - 1); break;
    case 'ArrowRight': move(selectedIndex.value + 1); break;
    case 'ArrowUp': moveVertical('up', false, columns); break;
    case 'ArrowDown': moveVertical('down', false, columns); break;
    case 'PageUp': moveVertical('up', true, columns); break;
    case 'PageDown': moveVertical('down', true, columns); break;
    case 'Home': move(0); break;
    case 'End': move(fileList.value.length - 1); break;
    case 'Enter': if (!event.repeat) onOpen(selectedIndex.value); break;
    case 'Escape': if (!event.repeat) emit('exit'); break;   // Esc in the thumbnails quits the viewer (T goes back to the photo)
    case 'F2': if (!event.repeat) openRenameDialog(); break;
    case 't': case 'T': if (!event.repeat) emit('close'); break;
    default: handled = false;
  }
  if (navigates) {
    if (event.shiftKey) selectRange(anchorIndex, selectedIndex.value);
    else { clearSelection(); anchorIndex = selectedIndex.value; }
  }
  if (handled) event.preventDefault();
  // Every plain key stays here: the viewer underneath (hidden) must not act on it (Delete, zoom keys ...).
  event.stopImmediatePropagation();
}

// Shown again after a photo: the cursor goes to the photo that is open now and the loading ahead resumes.
watch(() => props.active, async (active) => {
  if (!active || !ready.value) return;
  applyHeld();
  clearSelection();
  const position = fileList.value.findIndex(item => item.viewerIndex === props.currentIndex);
  if (position >= 0) { selectedIndex.value = position; infoIndex.value = position; }
  anchorIndex = selectedIndex.value;
  prefetchStopped = false;
  await nextTick();
  await nextTick();
  gridRef.value?.refreshLayout?.();
  await nextTick();
  gridRef.value?.scrollToItem?.(selectedIndex.value, true);
  setPrefetchCenter(selectedIndex.value);
  void loadRest();
});

onMounted(async () => {
  // Capture phase: the viewer underneath must not see these keys (Esc would close the whole viewer).
  window.addEventListener('keydown', handleKeyDown, true);
  try {
    // The files around the current photo first; the others are placeholders until `loadRest` gets to them.
    const count = props.files.length;
    const size = firstBatchSize();
    const first = Math.max(0, Math.min(props.currentIndex - Math.floor(size / 2), count - size));
    const paths = props.files.slice(first, first + size);
    const items: any[] = await invoke('standalone_register_many', { filePaths: paths });
    if (unmounted) return;
    const byPath = new Map<string, any>(items.map(item => [String(item.file_path), item]));
    for (const path of paths) if (!byPath.has(path)) unreadable.add(path);
    // The usual shape of the photos of the folder stands in for the dimensions that are not known yet.
    const ratios = items.map(getAspectRatio).sort((a, b) => a - b);
    const ratio = ratios[Math.floor(ratios.length / 2)] || 1;
    fileList.value = props.files.map((path, viewerIndex) => {
      const item = byPath.get(path);
      if (item) return toGridItem(item, viewerIndex);
      return {
        id: -(viewerIndex + 1),
        isPlaceholder: true,
        file_path: path,
        name: path.split(/[\\/]/).pop() || path,
        size: 0,
        width: Math.round(ratio * 1000),
        height: 1000,
        viewerIndex,
      };
    });
    selectedIndex.value = Math.max(0, Math.min(props.currentIndex, count - 1));
    infoIndex.value = selectedIndex.value;
    if (nextPaths(selectedIndex.value, 1).length === 0) {   // a small folder: complete already
      dropUnreadable();
      allLoaded.value = true;
    }
    ready.value = true;
    setPrefetchCenter(selectedIndex.value);
    await nextTick();
    gridRef.value?.refreshLayout?.();
    await nextTick();
    gridRef.value?.scrollToItem?.(selectedIndex.value, true);
    // The thumbnails on the screen get a head start before the rest of the folder is read.
    setTimeout(() => { void loadRest(); }, 200);
  } catch (error) {
    console.error(error);
    emptyMessage.value = String(error);
    ready.value = true;
  }
});

onBeforeUnmount(() => {
  unmounted = true;
  prefetchStopped = true;
  if (scrollTimer) clearTimeout(scrollTimer);
  window.removeEventListener('keydown', handleKeyDown, true);
});
</script>
