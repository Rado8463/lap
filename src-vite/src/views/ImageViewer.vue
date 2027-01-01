<template>

  <div
    :class="[
      'relative w-screen h-screen flex flex-col overflow-hidden bg-base-300 text-base-content/70',
      isFullScreen ? 'fixed top-0 left-0 z-50' : '',
    ]"
    :style="standaloneViewer ? { backgroundColor: '#000000' } : undefined"
    @mousemove="handleRootMouseMove"
    @mouseleave="handleRootMouseLeave"
  >

    <div
      ref="viewerContainer"
      :class="[
        'relative flex-1 flex justify-center items-center overflow-hidden select-none',
        showEmbeddedStatusBar ? 'pb-8' : '',
      ]"
    >
      <template v-if="splitCount === 1 && fileIndex >= 0">
        <MediaViewer
          ref="mediaViewerRef"
          :mode="2"
          :isFullScreen="isFullScreen"
          :file="fileInfo"
          :showThumbnailPlaceholder="false"
          :nextFilePath="nextFilePath"
          :neighborFilePaths="neighborFilePaths"
          :hasPrevious="standaloneViewer ? fileCount > 1 : fileIndex > 0"
          :hasNext="standaloneViewer ? fileCount > 1 : fileIndex < fileCount - 1"
          :fileIndex="fileIndex"
          :fileCount="fileCount"
          :isSlideShow="isSlideShow"
          :canSlideShow="true"
          :slideShowIntervalIndex="slideShowIntervalIndex"
          :canInteract="true"
          :imageScale="imageScale"
          :imageMinScale="imageMinScale"
          :imageMaxScale="imageMaxScale"
          :isZoomFit="isZoomFit"
          :isSyncViewport="isSyncViewport"
          :showWindowControls="true"
          @prev="clickPrev()"
          @next="clickNext()"
          @toggle-slide-show="clickSlideShow()"
          @update:slideShowIntervalIndex="slideShowIntervalIndex = $event"
          @item-action="handleItemAction"
          @scale="clickScale"
          @update:isZoomFit="(val) => handleZoomFitUpdate(val, 'left')"
          @view-background-change="setViewerBackground"
          @media-dblclick="toggleZoomFit()"
          @toggle-full-screen="toggleNativeFullScreen"
          @close="closeWindow"
          @slideshow-next="handleSlideshowNext"
        />

        <!--
        <div v-if="config.settings.showComment && fileInfo?.comments?.length > 0" 
          class="absolute flex m-2 p-2 bottom-0 left-0 right-0 text-sm bg-base-100/30 rounded-box select-text" 
        >
          <IconComment class="t-icon-size-sm shrink-0 mr-2"></IconComment>
          {{ fileInfo?.comments }}
        </div>
        -->
      </template>

      <template v-else-if="splitCount > 1 && fileIndex >= 0">
        <div class="w-full h-full flex flex-col">
          <!-- Shared toolbar above both panes -->
          <MediaViewer
            :mode="2"
            :toolbarOnly="true"
            :showToolbar="true"
            :showWindowControls="true"
            :isFullScreen="isFullScreen"
            :file="getFileInfoByPane(activePane)"
            :nextFilePath="getNextFilePathByPane(activePane)"
            :neighborFilePaths="getNeighborPathsByPane(activePane)"
            :hasPrevious="standaloneViewer ? fileCount > 1 : getFileIndexByPane(activePane) > 0"
            :hasNext="standaloneViewer ? fileCount > 1 : getFileIndexByPane(activePane) < fileCount - 1"
            :fileIndex="getFileIndexByPane(activePane)"
            :fileCount="fileCount"
            :isSlideShow="false"
            :canSlideShow="false"
            :canInteract="true"
            :imageScale="getPaneScale(activePane).scale"
            :imageMinScale="getPaneScale(activePane).min"
            :imageMaxScale="getPaneScale(activePane).max"
            :isZoomFit="getZoomFitByPane(activePane)"
            :isSyncViewport="isSyncViewport"
            :showSyncViewportControl="isCompareModeSession"
            :forceToolbarVisible="isFullScreen && splitToolbarVisible"
            @toggle-af-areas="getViewerRef(activePane)?.toggleAfAreas?.()"
            @prev="clickPrev(activePane)"
            @next="clickNext(activePane)"
            @toggle-slide-show="clickSlideShow(activePane)"
            @item-action="handleItemAction"
            @scale="clickScale($event, activePane)"
            @update:isZoomFit="(val) => handleZoomFitUpdate(val, activePane)"
            @toggle-full-screen="toggleNativeFullScreen"
            @close="closeWindow"
            @slideshow-next="handleSlideshowNext"
          />

          <!-- Split Panes -->
          <div
            class="flex-1 grid min-h-0"
            :class="splitCount === 4 ? 'grid-cols-2 grid-rows-2' : 'grid-cols-2 grid-rows-1'"
          >
            <div
              v-for="pane in visiblePanes"
              :key="pane"
              class="relative min-w-0 min-h-0"
              :class="[paneBorderClass(pane), !isPaneAvailable(pane) ? 'pointer-events-none opacity-40' : '']"
              @mousedown="setActivePane(pane)"
            >
              <MediaViewer
                :ref="(el) => setPaneViewerRef(pane, el)"
                :mode="2"
                :isFullScreen="isFullScreen"
                :file="getFileInfoByPane(pane)"
                :showThumbnailPlaceholder="false"
                :nextFilePath="getNextFilePathByPane(pane)"
                :neighborFilePaths="getNeighborPathsByPane(pane)"
                :hasPrevious="standaloneViewer ? fileCount > 1 : getFileIndexByPane(pane) > 0"
                :hasNext="standaloneViewer ? fileCount > 1 : getFileIndexByPane(pane) < fileCount - 1"
                :fileIndex="getFileIndexByPane(pane)"
                :fileCount="fileCount"
                :isSlideShow="false"
                :canSlideShow="false"
                :canInteract="isPaneAvailable(pane) && activePane === pane"
                :isPlaybackActive="isPaneAvailable(pane) && activePane === pane"
                :showToolbar="false"
                :forceToolbarVisible="isFullScreen && splitToolbarVisible"
                :imageScale="getPaneScale(pane).scale"
                :imageMinScale="getPaneScale(pane).min"
                :imageMaxScale="getPaneScale(pane).max"
                :isZoomFit="getZoomFitByPane(pane)"
                @prev="clickPrev(pane)"
                @next="clickNext(pane)"
                @toggle-slide-show="clickSlideShow(pane)"
                @item-action="handleItemAction"
                @scale="clickScale($event, pane)"
                @update:isZoomFit="(val) => handleZoomFitUpdate(val, pane)"
                @view-background-change="setViewerBackground"
                @media-dblclick="toggleZoomFit(pane)"
                @viewport-change="handleViewportChange($event, pane)"
                @activate="setActivePane(pane)"
                @toggle-full-screen="toggleNativeFullScreen"
                @close="closeWindow"
                @slideshow-next="handleSlideshowNext"
              />
              <div
                v-if="isPaneAvailable(pane) && activePane === pane"
                class="absolute inset-0 z-90 border border-primary/70 pointer-events-none"
              />
            </div>
          </div>
        </div>
      </template>

      <!-- no image selected -->
      <div v-else-if="!standaloneViewer" class="flex flex-col items-center justify-center w-full h-full text-base-content/30">
        <IconSearch class="w-8 h-8" />
        <span>{{ $t('tooltip.not_found.files') }}</span>
      </div>
    </div>

    <div
      v-if="showEmbeddedStatusBar"
      class="absolute bottom-0 left-0 right-0 z-30 h-8 bg-base-300/80 backdrop-blur-md"
    >
      <StatusBar
        :selected-file="activeFileInfo"
        :selected-item-index="getFileIndexByPane(statusPane)"
        :total-file-count="fileCount"
        :total-file-size="getMediaItemSize(activeFileInfo)"
        :is-embedded="true"
      />
    </div>

    <!-- Exact zoom: shows the current value and takes a new one (decimals allowed, e.g. 40,5). -->
    <div v-if="zoomDialogOpen" class="absolute inset-0 z-[80] flex items-start justify-center pt-24" @mousedown.self="closeZoomDialog">
      <div class="flex items-center gap-2 px-3 py-2 rounded-box bg-base-200 border border-base-content/20 shadow-xl text-base-content" @keydown.stop>
        <span class="text-sm">{{ $t('image_viewer.zoom_dialog_label') }}</span>
        <input
          ref="zoomInputRef"
          v-model="zoomInput"
          type="text"
          inputmode="decimal"
          autocomplete="off"
          spellcheck="false"
          class="input input-sm input-bordered w-24 text-right"
          @keydown.enter.prevent="applyZoomDialog"
          @keydown.esc.prevent="closeZoomDialog"
          @blur="closeZoomDialog"
        />
        <span class="text-sm">%</span>
      </div>
    </div>

    <TaggingDialog
      v-if="showTaggingDialog"
      :fileIds="taggingFileIds"
      @ok="updateFileHasTags"
      @states-changed="syncTagStates"
      @cancel="showTaggingDialog = false"
    />

    <AddToCollectionDialog
      v-if="showAddToCollectionDialog"
      :fileIds="collectionFileIds"
      @applied="handleCollectionsAdded"
      @deleted="handleCollectionDeleted"
      @cancel="showAddToCollectionDialog = false"
    />

    <MessageBox
      v-if="showDeleteMsgbox"
      :title="deletePermanentlyRequested ? $t('msgbox.file_delete.title', 1) : $t('msgbox.move_to_trash.title')"
      :message="deleteMsgboxMessage"
      :OkText="deletePermanentlyRequested ? $t('msgbox.file_delete.confirm', 1) : $t('msgbox.move_to_trash.ok')"
      :cancelText="$t('msgbox.cancel')"
      :fixedRedOk="true"
      @ok="onDeleteConfirmed"
      @cancel="showDeleteMsgbox = false"
    />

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

    <EditMetadataDialog v-if="showCommentMsgbox && metadataFiles.length" :files="metadataFiles" :focus-field="metadataFocus"
    @saved="onMetadataSaved" @cancel="showCommentMsgbox = false" />

    <!-- standalone viewer: thumbnails of the folder (loaded only when asked for, the viewer stays mounted underneath) -->
    <StandaloneGrid
      ref="standaloneGridRef"
      v-if="standaloneGridMounted"
      v-show="standaloneGridOpen"
      :key="standaloneGridKey"
      :active="standaloneGridOpen"
      :files="standaloneGridFiles"
      :root="standaloneGridRoot"
      :current-index="fileIndex >= 0 ? fileIndex : standaloneGridStartIndex"
      @select="onStandaloneGridSelect"
      @close="closeStandaloneGrid"
      @exit="closeWindow"
      @renamed="onStandaloneGridRenamed"
      @deleted="onStandaloneGridDeleted"
    />

    <!-- standalone viewer, archive: unpacking progress (or the reason it failed) until the thumbnails are ready -->
    <div
      v-if="standaloneExtracting || standaloneExtractError"
      class="fixed inset-0 z-[300] flex flex-col items-center justify-center gap-3 text-base-content/70 select-none"
      style="background-color: #000000;"
    >
      <template v-if="standaloneExtractError">
        <div class="text-base text-base-content/90">{{ $t('standalone_archive.failed') }}</div>
        <div class="max-w-[40rem] px-6 text-sm text-center text-base-content/60 whitespace-pre-wrap break-words">{{ standaloneExtractError }}</div>
        <div class="text-sm text-base-content/40">{{ $t('standalone_archive.quit') }}</div>
      </template>
      <template v-else>
        <span class="loading loading-spinner loading-lg text-primary"></span>
        <div class="text-base text-base-content/90">{{ $t('standalone_archive.extracting') }}</div>
        <div v-if="standaloneExtractCount > 0" class="text-sm text-base-content/50">{{ $t('standalone_archive.files', { count: standaloneExtractCount }) }}</div>
      </template>
    </div>

  </div>

</template>

<script setup lang="ts">

import { getVisibleEditableMetadataFields } from '@/common/fileInfoFields';
import EditMetadataDialog from "@/components/EditMetadataDialog.vue";
import { isOriginalStorageUnavailable, isOriginalUnavailable, setAlbumAccessibility, resetFileAccessibility } from '@/common/availability';
import { ref, watch, computed, onMounted, onUnmounted, reactive, nextTick, defineAsyncComponent } from 'vue';
import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';
import { LogicalSize } from '@tauri-apps/api/dpi';
import { emit, listen } from '@tauri-apps/api/event';
import { invoke } from '@tauri-apps/api/core';
import { standaloneViewer, standaloneLaunchFile, standaloneStartGrid, standaloneArchive, standaloneMark, standaloneStart, standaloneImageShown } from '@/common/standalone';
import { takeLaunchInfo, takeLaunchRegistration } from '@/common/standalonePreload';
import { openSettingsWindow } from '@/common/openSettings';
standaloneMark('viewer being built');
const StandaloneGrid = defineAsyncComponent(() => import('@/components/StandaloneGrid.vue'));
import { cyclePanMode, PAN_MODE_LABEL_KEYS } from '@/common/panBeyondEdges';
import { toggleViewportLockCarry, toggleViewportLockMode } from '@/common/viewportLock';
import { useI18n } from 'vue-i18n';
import { useToast } from '@/common/toast';
import { useUIStore } from '@/stores/uiStore';
import { config, libConfig } from '@/common/config';
import { extractFileName, combineFileName, isWin, isMac, isLinux, copyFilePaths, getClipboardItemPaths, getMediaItemSize, getSlideShowInterval, SCALE_VALUES } from '@/common/utils';
import { toggleInfoTip, toggleLoadTiming, formatZoomPercent } from '@/common/infoTip';
import { followViewport } from '@/common/viewportFollow';
import { matchesShortcut, ShortcutActionId, ShortcutPlatform, VIEW_BACKGROUND_SHORTCUTS } from '@/common/shortcuts';
import { handleVideoPlaybackShortcut, handleVideoEscapeShortcut } from '@/common/video';
import {
  checkFileAccessibility,
  copyImages,
  deleteFile,
  deleteFilePermanently,
  getFileCollections,
  getFileInfo,
  getTagsForFile,
  setFileFavorite,
  setFileRating,
  setFileCullingFlag,
  setFileRotate,
  openFilesWithApp,
  renameFile,
} from '@/common/api';

import MediaViewer from '@/components/MediaViewer.vue';
import MessageBox from '@/components/MessageBox.vue';
import TButton from '@/components/TButton.vue';
import StatusBar from '@/components/StatusBar.vue';
import TaggingDialog from '@/components/TaggingDialog.vue';
import AddToCollectionDialog from '@/components/AddToCollectionDialog.vue';

import { 
  IconSearch,
  IconComment,
 } from '@/common/icons';

/// i18n
const { locale, messages, t } = useI18n();
const localeMsg = computed(() => messages.value[locale.value] as any);
const uiStore = useUIStore();
const toast = useToast();

const appWindow = getCurrentWebviewWindow()
const shortcutPlatform: ShortcutPlatform = isMac ? 'mac' : (isLinux ? 'linux' : 'windows');

// input parameters
const fileId = ref(0);       // File ID
const fileIndex = ref(0);       // Index of the current file
const listDetached = ref(false); // the main window shows another list: this viewer keeps its own (answers come as detached)
const fileCount = ref(0);       // Total number of files

const fileInfo = ref<any>(null);
const nextFilePath = ref('');
const neighborFilePaths = ref<any[]>([]);
const iconRotate = ref(0);      // icon rotation angle
const isTransitionDisabled = ref(true);

const mediaViewerRef = ref<any>(null); // media viewer reference
const rightMediaViewerRef = ref<any>(null); // right media viewer reference (split mode)
type Pane = 'left' | 'right' | 'bottomLeft' | 'bottomRight';
const allPanes: Pane[] = ['left', 'right', 'bottomLeft', 'bottomRight'];
const paneViewerRefs = new Map<Pane, any>();
const isFullScreen = ref(false);
const wasMaximizedBeforeFullScreen = ref(false);
const isZoomFit = ref(true);
const rightIsZoomFit = ref(true);
const splitCount = ref<1 | 2 | 4>(1);
const activePane = ref<Pane>('left');
const isSyncViewport = ref(false);
const isCompareModeSession = ref(false);
const compareFileCount = ref(0);
const syncingPane = ref<Pane | ''>('');
const animateSyncOnce = ref(false);
const splitToolbarVisible = ref(false);

const isSlideShow = ref(false);     // Slide show state
const slideShowIntervalIndex = ref(Number(config.settings.slideShowInterval ?? 0));
let timer: NodeJS.Timeout | null = null;  // Timer for slide show

const imageScale = ref(1);          // Image scale
const imageMinScale = ref(0);       // Minimum image scale
const imageMaxScale = ref(10);      // Maximum image scale
const rightImageScale = ref(1);     // Right image scale
const rightImageMinScale = ref(0);  // Right minimum scale
const rightImageMaxScale = ref(10); // Right maximum scale

const rightFileId = ref(0);         // Right file ID
const rightFileIndex = ref(-1);     // Right file index
const rightFileInfo = ref<any>(null);
const rightNextFilePath = ref('');
const extraPaneState = reactive<Record<'bottomLeft' | 'bottomRight', {
  fileId: number;
  fileIndex: number;
  fileInfo: any;
  nextFilePath: string;
  isZoomFit: boolean;
  scale: number;
  minScale: number;
  maxScale: number;
}>>({
  bottomLeft: {
    fileId: 0, fileIndex: -1, fileInfo: null, nextFilePath: '',
    isZoomFit: true, scale: 1, minScale: 0, maxScale: 10,
  },
  bottomRight: {
    fileId: 0, fileIndex: -1, fileInfo: null, nextFilePath: '',
    isZoomFit: true, scale: 1, minScale: 0, maxScale: 10,
  },
});
const visiblePanes = computed<Pane[]>(() =>
  splitCount.value === 4 ? allPanes : ['left', 'right']
);
const showTaggingDialog = ref(false);
const showAddToCollectionDialog = ref(false);
const showCommentMsgbox = ref(false);
const metadataFiles = ref<any[]>([]);
const metadataFocus = 'comments';
const taggingFileIds = ref<number[]>([]);
const collectionFileIds = ref<number[]>([]);

let unlistenImg: () => void;
let unlistenGridView: () => void;
let unlistenStandalone: (() => void) | null = null;
let unlistenCloseToGrid: (() => void) | null = null;
let unlistenAlbumAccessChanged: (() => void) | null = null;
let unlistenFilesDeleted: (() => void) | null = null;
let unlistenListAttached: (() => void) | null = null;

const activeFileInfo = computed(() => {
  return getFileInfoByPane(splitCount.value > 1 ? activePane.value : 'left');
});

const activeFileId = computed(() => {
  return getFileIdByPane(splitCount.value > 1 ? activePane.value : 'left');
});
const statusPane = computed<Pane>(() => splitCount.value > 1 ? activePane.value : 'left');
const showEmbeddedStatusBar = computed(() => config.settings.showStatusBar && !isFullScreen.value);

function normalizeScale(value: number) {
  return SCALE_VALUES.find((item) => item === Number(value)) ?? 1;
}

function normalizeSplitCount(value: unknown): 1 | 2 | 4 {
  const count = Number(value);
  return count === 2 || count === 4 ? count : 1;
}

function applyViewerScale(scale: number) {
  const normalizedScale = normalizeScale(scale);
  document.documentElement.style.fontSize = `${normalizedScale * 16}px`;
}

function handleRootMouseMove(event: MouseEvent) {
  if (!isFullScreen.value || splitCount.value === 1) {
    splitToolbarVisible.value = false;
    return;
  }
  const root = event.currentTarget as HTMLElement | null;
  if (!root) return;
  const rect = root.getBoundingClientRect();
  splitToolbarVisible.value = event.clientY - rect.top < 60;
}

function handleRootMouseLeave() {
  splitToolbarVisible.value = false;
}

// ---- Standalone mode (file opened from Windows Explorer) -------------------------------------
// There is no main window to answer navigation requests, so the folder listing and the
// prev/next requests are served here. Files are registered in the throw-away DB on demand.
let standaloneFiles: string[] = [];
const standaloneIds = new Map<number, number>();   // index -> file id
const standaloneInfo = new Map<number, any>();     // index -> file info (for preloading)
let standaloneRequest = 0;

// Thumbnails of the opened folder (Enter / T): an overlay, loaded on first use.
// Once loaded the grid stays in memory (hidden) so that coming back to it is instant; it is loaded again
// only when the list of files has changed (a deleted photo is just taken out of it, see standaloneDeleteFile).
const standaloneGridOpen = ref(false);
const standaloneGridMounted = ref(false);
const standaloneGridRef = ref<{ removeViewerIndexes: (removed: number[]) => boolean } | null>(null);
const standaloneGridVisited = ref(false);
const standaloneGridKey = ref(0);
const standaloneGridFiles = ref<string[]>([]);
// Started with `--grid`: no photo is shown yet, the cursor starts on this file.
const standaloneGridStartIndex = ref(-1);
// Folder the files of an opened archive were unpacked to (the grid names the subfolders relative to it).
const standaloneGridRoot = ref('');
// Archive start: unpacking progress, shown over everything until the thumbnails open.
const standaloneExtracting = ref(false);
const standaloneExtractCount = ref(0);
const standaloneExtractError = ref('');
let unlistenExtract: (() => void) | null = null;

// `Lap.exe --grid <archive>`: unpack it (7-Zip, into the temp folder), then show the photos of all its folders as thumbnails.
async function startStandaloneArchive(): Promise<boolean> {
  standaloneExtracting.value = true;
  standaloneExtractCount.value = 0;
  unlistenExtract = await listen('standalone-extract-progress', (event: any) => {
    standaloneExtractCount.value = Number(event.payload) || 0;
  });
  try {
    await invoke('standalone_extract');
    const result: any = await invoke('standalone_list');
    const files: string[] = result.files || [];
    if (files.length === 0) throw new Error('The archive contains no photos or videos.');
    standaloneFiles = files;
    fileCount.value = files.length;
    standaloneGridRoot.value = String(result.root || '');
    standaloneGridStartIndex.value = Number(result.index) || 0;
    standaloneMark(`archive grid start (${files.length} files)`);
    openStandaloneGrid();
    return true;
  } catch (error) {
    console.error(error);
    standaloneExtractError.value = String(error);
    // Nothing to show: Esc / Enter quits.
    window.addEventListener('keydown', (event) => {
      if (event.key === 'Escape' || event.key === 'Enter') { event.preventDefault(); void closeWindow(); }
    });
    return false;
  } finally {
    standaloneExtracting.value = false;
    unlistenExtract?.();
    unlistenExtract = null;
  }
}
// Does the loaded grid show the current list of files?
function standaloneGridMatches() {
  return standaloneGridFiles.value.length === standaloneFiles.length
    && standaloneGridFiles.value.every((path, i) => path === standaloneFiles[i]);
}
function openStandaloneGrid() {
  if (!standaloneViewer.value || standaloneGridOpen.value || standaloneFiles.length === 0) return;
  if (!standaloneGridMatches()) {
    standaloneGridFiles.value = [...standaloneFiles];
    standaloneGridKey.value++;
  }
  standaloneGridMounted.value = true;
  standaloneGridVisited.value = true;
  standaloneGridOpen.value = true;
}
// After the thumbnails were visited, closing the window from a photo (Esc, the close gesture, Alt+F4 ...) goes back to
// them instead; closing from the thumbnails quits. The backend decides on the close request, so it is told here.
watch(() => standaloneViewer.value && standaloneGridVisited.value && !standaloneGridOpen.value, (enabled) => {
  void invoke('standalone_set_close_to_grid', { enabled }).catch(() => {});
});
// The grid stays over the viewer until the chosen photo is on screen (otherwise the previous photo
// would flash for a moment); a timeout covers photos that fail to load and videos.
let standaloneGridTarget = '';
let standaloneGridTimer: ReturnType<typeof setTimeout> | null = null;
function closeStandaloneGrid() {
  if (standaloneGridTimer) { clearTimeout(standaloneGridTimer); standaloneGridTimer = null; }
  standaloneGridTarget = '';
  standaloneGridOpen.value = false;
}
// A file was renamed in the thumbnails (F2): the lists and caches of the viewer follow.
function onStandaloneGridRenamed(payload: { index: number; name: string; path: string }) {
  const { index, name, path } = payload;
  if (index < 0 || index >= standaloneFiles.length) return;
  standaloneFiles[index] = path;
  if (index < standaloneGridFiles.value.length) standaloneGridFiles.value[index] = path;   // keeps the grid "unchanged" (no reload)
  const info = standaloneInfo.get(index);
  if (info) Object.assign(info, { name, file_path: path });
  const id = standaloneIds.get(index);
  if (id) {
    const changes = { name, file_path: path };
    applyFileMetaToPanes(id, changes);
    syncFileMetaToContent(id, changes);
  }
  if (fileIndex.value >= 0) neighborFilePaths.value = standaloneNeighbors(fileIndex.value);
}
function onStandaloneGridSelect(index: number) {
  if (index < 0 || index >= standaloneFiles.length || index === fileIndex.value) {
    closeStandaloneGrid();
    return;
  }
  standaloneGridTarget = standaloneFiles[index];
  if (standaloneGridTimer) clearTimeout(standaloneGridTimer);
  standaloneGridTimer = setTimeout(closeStandaloneGrid, 4000);
  void standaloneShow(index);
}
watch(standaloneImageShown, (shown) => {
  if (!standaloneGridOpen.value || !standaloneGridTarget) return;
  const info = fileInfo.value;
  if (info && info.file_path === shown && info.file_path === standaloneGridTarget) closeStandaloneGrid();
});
// A video has no image to wait for.
watch(fileInfo, (info) => {
  if (standaloneGridOpen.value && standaloneGridTarget && info && info.file_path === standaloneGridTarget && info.file_type !== 1) {
    closeStandaloneGrid();
  }
});

async function standaloneEnsure(index: number): Promise<number> {
  const cached = standaloneIds.get(index);
  if (cached) return cached;
  const path = standaloneFiles[index];
  const id = await (takeLaunchRegistration(path) || invoke('standalone_register', { filePath: path }).then(Number));
  if (standaloneFiles[index] === path) standaloneIds.set(index, id);
  return id;
}

// Navigation wraps around the folder, so the neighbours of the ends are on the other end.
function standaloneWrap(i: number) {
  const n = standaloneFiles.length;
  return n > 0 ? ((i % n) + n) % n : i;
}

function standaloneNeighbors(index: number) {
  const out: any[] = [];
  const seen = new Set<number>([index]);
  const add = (raw: number) => {
    const i = standaloneWrap(raw);
    if (seen.has(i)) return;
    seen.add(i);
    const info = standaloneInfo.get(i);
    if (info && info.file_type === 1) {
      out.push({ path: info.file_path, id: info.id, version: info.modified_at || 0, width: info.width || 0, height: info.height || 0, album_id: info.album_id || 0 });
    }
  };
  for (let i = 1; i <= 3; i++) { add(index + i); add(index - i); }
  return out;
}

async function standaloneShow(index: number) {
  if (index < 0 || index >= standaloneFiles.length) return;
  const request = ++standaloneRequest;
  let id = 0;
  // A failed registration is retried: the viewer would otherwise stay on the black screen.
  for (let attempt = 0; attempt < 4 && !id; attempt++) {
    try {
      id = await standaloneEnsure(index);
    } catch (error) {
      console.error(error);
      standaloneMark(`register failed (attempt ${attempt + 1}): ${error}`);
      await new Promise((resolve) => setTimeout(resolve, 100));
      if (request !== standaloneRequest) return;
    }
  }
  if (!id) return;
  if (request !== standaloneRequest) return;
  fileCount.value = standaloneFiles.length;
  fileIndex.value = index;
  fileId.value = id;
  nextFilePath.value = '';
  neighborFilePaths.value = standaloneNeighbors(index);
  standaloneMark(`file registered, shown (index ${index})`);
  standaloneComplete(id);
  standalonePreload(index, request);
}

// Files are registered without their deep metadata (EXIF extras, XMP, ICC ...) so the first photo
// appears sooner: read it now for the shown file and update the info that is displayed.
const standaloneCompleted = new Set<number>();
function standaloneComplete(id: number) {
  if (standaloneCompleted.has(id)) return;
  standaloneCompleted.add(id);
  void (async () => {
    try {
      await invoke('standalone_complete', { fileId: id });
      const updated: any = await getFileInfo(id);
      if (!updated) return;
      // The info of the shown file may still be loading: try again shortly.
      for (let attempt = 0; attempt < 8; attempt++) {
        if (fileId.value !== id) return;
        if (fileInfo.value && fileInfo.value.id === id) {
          Object.assign(fileInfo.value, updated);
          standaloneMark('metadata completed and applied');
          return;
        }
        await new Promise(resolve => setTimeout(resolve, 250));
      }
    } catch (error) {
      console.error(error);
    }
  })();
}

// Register and read the nearest files in the background so the following navigation can
// preload them (the window must not wait for this).
function standalonePreload(index: number, request: number) {
  void (async () => {
    for (const i of [index + 1, index - 1, index + 2, index - 2].map(standaloneWrap)) {
      if (i === index || standaloneInfo.has(i)) continue;
      try {
        const path = standaloneFiles[i];
        const nid = await standaloneEnsure(i);
        const info = await getFileInfo(nid);
        if (info && standaloneFiles[i] === path) standaloneInfo.set(i, info);
      } catch { /* preloading is optional */ }
      if (request !== standaloneRequest) return;
    }
    neighborFilePaths.value = standaloneNeighbors(index);
    const next = standaloneInfo.get(standaloneWrap(index + 1));
    nextFilePath.value = next && next.file_type === 1 ? next.file_path : '';
  })();
}

async function initStandalone() {
  standaloneViewer.value = true;
  // The viewer has its own settings profile, so it gets a fixed look: dark "Business" theme,
  // black viewer background, gold accent colour, full screen.
  config.setAppearance(1);
  config.setDarkTheme(8);
  config.setViewBackground(1);
  config.settings.accentColor = '#af854b'; // RGB 175, 133, 75
  isFullScreen.value = true;
  fileIndex.value = -1;
  fileId.value = 0;
  // The (black) window was shown early (main.js). The photo is registered and loaded meanwhile (preloadLaunchFile);
  // it is only laid out once the window is there to be measured.
  const windowShown = standaloneStart.photo || standaloneStart.windowShown || appWindow.show().catch(() => { /* already visible */ });
  const listening = Promise.all([
    listen('message-from-image-viewer', (event: any) => {
      if (event.payload?.message === 'request-file-at-index') {
        void standaloneShow(Number(event.payload.index));
      }
    }).then((unlisten) => { unlistenStandalone = unlisten; }),
    // The backend turned a close request into "show the thumbnails" (see standalone_set_close_to_grid).
    listen('standalone-close-to-grid', () => openStandaloneGrid()).then((unlisten) => { unlistenCloseToGrid = unlisten; }),
  ]);
  if (standaloneStart.photo) {
    // Prepared in advance: everything is in place, tell the backend and wait for the photo.
    void import('@/components/StandaloneGrid.vue').catch(() => {});
    await Promise.all([listening, standaloneStart.listening]);
    await invoke('standalone_ready');
    await standaloneStart.photo;
    void appWindow.setFocus();
  }
  await Promise.all([windowShown, listening]);
  // The opened photo is shown first, as the only file; the folder listing (read + natural sort of
  // the whole folder, slow for big folders) follows in the background.
  if (standaloneArchive.value) {
    // Nothing is listed before the unpacking is done; a failure keeps the message on screen.
    await startStandaloneArchive();
    return;
  }
  const listing = invoke('standalone_list');   // runs next to the registration of the opened photo
  if (standaloneStartGrid.value) {
    // `Lap.exe --grid <folder or photo>`: the thumbnails come first, a photo is shown when one is chosen.
    try {
      const result: any = await listing;
      const files: string[] = result.files || [];
      if (files.length > 0) {
        standaloneFiles = files;
        fileCount.value = files.length;
        standaloneGridStartIndex.value = Number(result.index) || 0;
        standaloneMark(`grid start (${files.length} files)`);
        openStandaloneGrid();
        return;
      }
    } catch (error) {
      console.error(error);
    }
  }
  const opened = standaloneLaunchFile.value || String(await invoke('get_standalone_launch').catch(() => '') || '');
  if (opened) {
    standaloneFiles = [opened];
    await standaloneShow(0);
  }
  void standaloneLoadFolder(opened, listing);
}

// Replace the single-file list with the whole folder, keeping the opened photo on screen.
async function standaloneLoadFolder(opened: string, listing: Promise<unknown>) {
  let result: any;
  try {
    result = await listing;
  } catch (error) {
    console.error(error);
    return;
  }
  const files: string[] = result.files || [];
  if (files.length === 0) return;
  standaloneMark(`folder listed (${files.length} files)`);
  if (!opened) {
    // Could not read the launch file earlier: fall back to showing it after the listing.
    standaloneFiles = files;
    fileCount.value = files.length;
    await standaloneShow(Number(result.index) || 0);
    return;
  }
  const newIndex = Number(result.index) || 0;
  const id = standaloneIds.get(0);
  const info = standaloneInfo.get(0);
  standaloneFiles = files;
  standaloneIds.clear();
  standaloneInfo.clear();
  if (id) standaloneIds.set(newIndex, id);
  if (info) standaloneInfo.set(newIndex, info);
  fileCount.value = files.length;
  fileIndex.value = newIndex;
  neighborFilePaths.value = standaloneNeighbors(newIndex);
  standalonePreload(newIndex, standaloneRequest);
}

onMounted(async() => {
  standaloneMark('viewer mounted');
  // Optionally bring the main window to front after this viewer closes (not for the standalone viewer).
  if (!standaloneViewer.value) {
    void appWindow.onCloseRequested(() => {
      if (config.settings.activateMainOnViewerClose) void emit('image-viewer-closed');
    });
  }
  if (!standaloneStart.photo) appWindow.setFocus();   // (a prepared viewer is still hidden)
  applyViewerScale(Number(config.settings.scale || 1));
  window.addEventListener('keydown', handleKeyDown);
  window.addEventListener('keyup', handlePanKeyUp);
  window.addEventListener('blur', stopPanLoop);
  window.addEventListener('keydown', handleVideoSpaceKeyDown, true);
  window.addEventListener('resize', handleResize);

  const urlParams = new URLSearchParams(window.location.search);
  
  fileId.value    = Number(urlParams.get('fileId'));
  fileIndex.value = Number(urlParams.get('fileIndex'));
  fileCount.value = Number(urlParams.get('fileCount'));
  nextFilePath.value = decodeURIComponent(urlParams.get('nextFilePath') || '');
  try {
    const parsed = JSON.parse(urlParams.get('neighborFilePaths') || '[]');
    neighborFilePaths.value = Array.isArray(parsed) ? parsed.filter((p: unknown) => typeof p === 'string' || (p && typeof p === 'object')) : [];
  } catch {
    neighborFilePaths.value = [];
  }
  const initialRightFileId = Number(urlParams.get('rightFileId') || '0');
  const initialRightFileIndex = Number(urlParams.get('rightFileIndex') || '-1');
  rightNextFilePath.value = decodeURIComponent(urlParams.get('rightNextFilePath') || '');
  const forceSplitCount = normalizeSplitCount(urlParams.get('forceSplitCount'));
  isCompareModeSession.value = urlParams.get('compareMode') === '1';
  compareFileCount.value = isCompareModeSession.value ? Number(urlParams.get('compareFileCount') || '0') : 0;

  splitCount.value = 1;
  if (isCompareModeSession.value) {
    splitCount.value = forceSplitCount > 1 ? forceSplitCount : 2;
    isSyncViewport.value = !!config.imageViewer?.isSyncViewport;
  } else {
    isSyncViewport.value = false;
  }
  rightFileId.value = initialRightFileId > 0 ? initialRightFileId : 0;
  rightFileIndex.value = initialRightFileId > 0 ? initialRightFileIndex : -1;
  rightFileInfo.value = null;
  rightIsZoomFit.value = true;
  activePane.value = 'left';
  isFullScreen.value = !!config.imageViewer?.isFullScreen;

  // Runs next to the registration of the listeners below; the first photo does not wait for them.
  const standaloneReady = urlParams.get('standalone') === '1' ? initStandalone() : null;

  unlistenAlbumAccessChanged = await listen('album-accessibility-changed', async (event: any) => {
    const { albumId, rootPath, available, libraryId } = event.payload || {};
    if (libraryId !== libConfig._libraryId) return;
    setAlbumAccessibility(albumId, available);
    resetFileAccessibility(rootPath);
    await Promise.all(getAvailablePanes().map(async pane => {
      const file = getFileInfoByPane(pane);
      if (!file || Number(file.album_id) !== Number(albumId)) return;
      const updated = await getFileInfo(file.id);
      if (libraryId !== libConfig._libraryId || getFileInfoByPane(pane)?.id !== file.id) return;
      if (pane === 'left') fileInfo.value = updated;
      else if (pane === 'right') rightFileInfo.value = updated;
      else extraPaneState[pane].fileInfo = updated;
    }));
  });

  // Listen 
  unlistenImg = await listen('update-img', async (event: any) => {
    // With several viewer windows, updates addressed to another window are ignored.
    const addressedTo = event.payload?.targetLabel;
    if (addressedTo && addressedTo !== appWindow.label) return;
    if(uiStore.inputStack.length > 0) {
      return;
    }
    listDetached.value = !!event.payload?.detached;

    const requestedPane = String(event.payload?.pane || 'left');
    const pane: Pane = allPanes.includes(requestedPane as Pane) ? requestedPane as Pane : 'left';
    if (typeof event.payload?.compareMode === 'boolean') {
      isCompareModeSession.value = !!event.payload.compareMode;
    }
    if (typeof event.payload?.compareFileCount === 'number') {
      compareFileCount.value = Number(event.payload.compareFileCount);
    } else if (!isCompareModeSession.value) {
      compareFileCount.value = 0;
    }
    const requestedSplitCount = normalizeSplitCount(event.payload?.forceSplitCount);
    if (requestedSplitCount > 1) {
      splitCount.value = requestedSplitCount;
    }
    if (event.payload?.resetSplit) {
      if (isCompareModeSession.value) clearSecondaryPanes();
      if (isCompareModeSession.value) {
        splitCount.value = requestedSplitCount > 1 ? requestedSplitCount : splitCount.value > 1 ? splitCount.value : 2;
        isSyncViewport.value = !!config.imageViewer?.isSyncViewport;
      } else {
        splitCount.value = 1;
        isSyncViewport.value = false;
      }
      if (splitCount.value === 1) {
        clearSecondaryPanes();
      }
    }

    fileCount.value = Number(event.payload.fileCount);
    if (pane === 'right') {
      rightFileId.value = Number(event.payload.fileId);
      rightFileIndex.value = Number(event.payload.fileIndex);
      rightNextFilePath.value = event.payload.nextFilePath || '';
      if (rightFileId.value <= 0) rightFileInfo.value = null;
    } else if (pane === 'bottomLeft' || pane === 'bottomRight') {
      extraPaneState[pane].fileId = Number(event.payload.fileId);
      extraPaneState[pane].fileIndex = Number(event.payload.fileIndex);
      extraPaneState[pane].nextFilePath = event.payload.nextFilePath || '';
      if (extraPaneState[pane].fileId <= 0) extraPaneState[pane].fileInfo = null;
    } else {
      fileId.value = Number(event.payload.fileId);
      fileIndex.value = Number(event.payload.fileIndex);
      nextFilePath.value = event.payload.nextFilePath || '';
      neighborFilePaths.value = Array.isArray(event.payload.neighborFilePaths) ? event.payload.neighborFilePaths : [];
    }
  });
  ensureFourPanesLoaded();
  if (!standaloneStart.photo) await standaloneReady;   // (a prepared viewer goes on: the photo may come in hours)


  unlistenGridView = await listen('message-from-content', (event) => {
    const { message, fileId: targetFileId, changes, rotateDelta = 90 } = event.payload as any;
    console.log('message-from-content:', message, targetFileId);
    switch (message) {
      case 'rotate':
        for (const pane of allPanes) {
          if (targetFileId !== getFileIdByPane(pane)) continue;
          getViewerRef(pane)?.rotateView(rotateDelta);
          const target = getFileInfoByPane(pane);
          if (target) target.rotate = (target.rotate || 0) + rotateDelta;
        }
        if (targetFileId === fileId.value) {
          iconRotate.value += rotateDelta;
        }
        break;
      case 'reload-file': {
        // the file on disk was replaced: fetch its new record (new modified_at => new preview)
        for (const pane of allPanes) {
          const current = getFileInfoByPane(pane);
          if (!current || targetFileId !== getFileIdByPane(pane)) continue;
          const path = current.file_path;
          void getFileInfo(targetFileId).then((updated: any) => {
            if (!updated || getFileInfoByPane(pane)?.id !== targetFileId) return;
            uiStore.updateFileVersion(path);
            getViewerRef(pane)?.clearPreloadCache?.(path);
            if (pane === 'left') fileInfo.value = updated;
            else if (pane === 'right') rightFileInfo.value = updated;
            else extraPaneState[pane].fileInfo = updated;
          });
        }
        break;
      }
      case 'update-file-meta':
        for (const pane of allPanes) {
          const target = getFileInfoByPane(pane);
          if (targetFileId === getFileIdByPane(pane) && target) {
            Object.assign(target, changes || {});
          }
        }
        break;
      default:
        break;
    }
  });

  unlistenListAttached = await listen('viewer-list-attached', (event: any) => {
    if (event.payload?.targetLabel === appWindow.label) listDetached.value = false;
  });
  unlistenFilesDeleted = await listen('files-deleted', (event: any) => {
    // With its own list the viewer is told by the main window what changed (count, the photo to show).
    if (listDetached.value) return;
    const deletedIds = Array.isArray(event?.payload?.fileIds)
      ? event.payload.fileIds.map((id: any) => Number(id)).filter((id: number) => id > 0)
      : [];
    const comparisonNextCount = Number(event?.payload?.compareFileCount);
    // An external deletion arrives before Content has updated and rebroadcast
    // the comparison snapshot. Ignore that first event instead of applying the
    // full file list count to this isolated session.
    if (isCompareModeSession.value && Number.isNaN(comparisonNextCount)) return;
    if (isCompareModeSession.value) {
      compareFileCount.value = comparisonNextCount;
      fileCount.value = comparisonNextCount;
      fileId.value = 0;
      fileIndex.value = -1;
      fileInfo.value = null;
      nextFilePath.value = '';
      clearSecondaryPanes();
      activePane.value = 'left';

      // Compare always restarts with the first visible items in the updated
      // selection, rather than preserving stale per-pane positions.
      if (comparisonNextCount > 0) {
        requestFileAtIndex(0, 'left');
        if (comparisonNextCount > 1) requestFileAtIndex(1, 'right');
        if (splitCount.value === 4 && comparisonNextCount > 2) requestFileAtIndex(2, 'bottomLeft');
        if (splitCount.value === 4 && comparisonNextCount > 3) requestFileAtIndex(3, 'bottomRight');
      }
      return;
    }
    const nextCount = Number(event?.payload?.fileCount);
    if (!Number.isNaN(nextCount) && nextCount >= 0) {
      fileCount.value = nextCount;
    }

    if (fileCount.value <= 0) {
      fileId.value = 0;
      fileIndex.value = -1;
      nextFilePath.value = '';
      rightFileId.value = 0;
      rightFileIndex.value = -1;
      rightFileInfo.value = null;
      rightNextFilePath.value = '';
      for (const pane of ['bottomLeft', 'bottomRight'] as const) {
        extraPaneState[pane].fileId = 0;
        extraPaneState[pane].fileIndex = -1;
        extraPaneState[pane].fileInfo = null;
        extraPaneState[pane].nextFilePath = '';
      }
      return;
    }

    const leftDeleted = deletedIds.includes(fileId.value);
    const rightDeleted = deletedIds.includes(rightFileId.value);

    // The photo deleted here is replaced by the one that now has its place in the list (the main window says where),
    // whatever the viewer was showing meanwhile while the list was being reloaded.
    const showIndex = Number(event?.payload?.showIndex);
    const deletedShownHere = pendingDeleteShownId > 0 && deletedIds.includes(pendingDeleteShownId);
    if (deletedShownHere) pendingDeleteShownId = 0;
    const showReplacement = deletedShownHere && Number.isInteger(showIndex) && showIndex >= 0 && showIndex < fileCount.value;

    if (showReplacement) {
      requestFileAtIndex(showIndex, 'left');
    } else if (leftDeleted || fileIndex.value >= fileCount.value) {
      const targetIndex = Math.max(0, Math.min(fileIndex.value, fileCount.value - 1));
      requestFileAtIndex(targetIndex, 'left');
    }

    if (splitCount.value > 1 && (rightDeleted || rightFileIndex.value >= fileCount.value)) {
      const fallbackBase = rightFileIndex.value >= 0 ? rightFileIndex.value : (fileIndex.value + 1);
      const targetIndex = Math.max(0, Math.min(fallbackBase, fileCount.value - 1));
      requestFileAtIndex(targetIndex, 'right');
    }

    for (const pane of ['bottomLeft', 'bottomRight'] as const) {
      const state = extraPaneState[pane];
      if (splitCount.value !== 4 || (!deletedIds.includes(state.fileId) && state.fileIndex < fileCount.value)) continue;
      const targetIndex = Math.max(0, Math.min(state.fileIndex, fileCount.value - 1));
      requestFileAtIndex(targetIndex, pane);
    }
  });

  setTimeout(() => {
    isTransitionDisabled.value = false;
  }, 500);

  await handleResize();
  
  // Show window after mount (if it was created hidden)
  if (standaloneStart.photo) return;   // the backend shows it together with the photo
  try {
    await appWindow.show();
  } catch (e) {
    // Window might already be visible, ignore error
  }
});

onUnmounted(() => {
  followViewport.value = null;
  window.removeEventListener('keydown', handleKeyDown);
  window.removeEventListener('keyup', handlePanKeyUp);
  window.removeEventListener('blur', stopPanLoop);
  if (panFrame) cancelAnimationFrame(panFrame);
  window.removeEventListener('keydown', handleVideoSpaceKeyDown, true);
  window.removeEventListener('resize', handleResize);
  document.documentElement.style.fontSize = '';
  clearSlideShowTimer();
  
  // unlisten
  unlistenImg();
  unlistenGridView();
  unlistenStandalone?.();
  unlistenCloseToGrid?.();
  if (unlistenFilesDeleted) unlistenFilesDeleted();
  if (unlistenListAttached) unlistenListAttached();
  unlistenAlbumAccessChanged?.();
});

async function openActiveFileInExternalApp() {
  const file = getFileInfoByPane(getActivePane());
  if (!file?.file_path) return;
  if (isOriginalStorageUnavailable(file)) {
    toast.warning(t('offline.requires_original'));
    return;
  }
  const appPath = String(config.defaultExternalApp(Number(file.file_type) === 2 ? 'video' : 'image')?.path || '');
  if (!appPath) {
    toast.warning(t('tooltip.open_external.no_app'));
    return;
  }
  try {
    await openFilesWithApp([file.file_path], appPath);
  } catch (error) {
    console.error('Failed to open external app:', error);
    toast.error(t('tooltip.open_external.failed'));
  }
}

const showDeleteMsgbox = ref(false);
const deletePermanentlyRequested = ref(false);
const deleteTargetFile = ref<{ id: number; name: string } | null>(null);
const deleteMsgboxMessage = computed(() => {
  const name = deleteTargetFile.value?.name || '';
  return deletePermanentlyRequested.value
    ? `${t('msgbox.file_delete.permanent_summary', 1)} ${name}\n${t('msgbox.file_delete.irreversible')}`
    : t('msgbox.move_to_trash.file_content', { file: name });
});

function openDeleteDialog(permanently: boolean) {
  if (standaloneArchive.value) {
    toast.warning(t('standalone_archive.read_only'));
    return;
  }
  const file = getFileInfoByPane(getActivePane());
  const id = Number(file?.id || 0);
  if (!id || !file?.name) return;
  if (isOriginalStorageUnavailable(file)) {
    toast.warning(t('offline.requires_original'));
    return;
  }
  deleteTargetFile.value = { id, name: file.name };
  deletePermanentlyRequested.value = permanently;
  showDeleteMsgbox.value = true;
}

// Removes files from the folder listing and shifts the caches that are keyed by the position in it.
function standaloneDropIndexes(removed: Set<number>) {
  const keep: number[] = [];
  standaloneFiles.forEach((_, i) => { if (!removed.has(i)) keep.push(i); });
  const ids = new Map<number, number>();
  const info = new Map<number, any>();
  keep.forEach((oldIndex, newIndex) => {
    const id = standaloneIds.get(oldIndex);
    if (id) ids.set(newIndex, id);
    const cached = standaloneInfo.get(oldIndex);
    if (cached) info.set(newIndex, cached);
  });
  standaloneFiles = keep.map(i => standaloneFiles[i]);
  standaloneIds.clear(); ids.forEach((v, k) => standaloneIds.set(k, v));
  standaloneInfo.clear(); info.forEach((v, k) => standaloneInfo.set(k, v));
}

// Files deleted in the thumbnails: the viewer underneath follows. It keeps its photo; only when that one was
// deleted it shows the photo under the cursor of the grid (T then leads to it).
async function onStandaloneGridDeleted(payload: { indexes: number[]; cursor: number }) {
  const shown = fileIndex.value;
  const removed = new Set<number>(payload.indexes);
  standaloneRequest++;   // background loading that still runs uses the old positions
  standaloneDropIndexes(removed);
  standaloneGridFiles.value = [...standaloneFiles];   // the grid already matches: no reload
  standaloneGridStartIndex.value = Math.max(0, payload.cursor);
  fileCount.value = standaloneFiles.length;
  if (standaloneFiles.length === 0) {
    await invoke('standalone_set_close_to_grid', { enabled: false }).catch(() => {});
    await appWindow.close();
    return;
  }
  if (shown < 0) return;   // started with the thumbnails: no photo has been opened yet
  if (removed.has(shown)) {
    await standaloneShow(payload.cursor);
    return;
  }
  fileIndex.value = shown - payload.indexes.filter(index => index < shown).length;
  neighborFilePaths.value = standaloneNeighbors(fileIndex.value);
  standalonePreload(fileIndex.value, standaloneRequest);
}

// Standalone mode has no main window to carry out the deletion, so the file is deleted here
// (trash or permanently), dropped from the folder listing and the next file is shown.
async function standaloneDeleteFile(target: { id: number; name: string }, permanently: boolean) {
  const index = standaloneIds.get(fileIndex.value) === target.id
    ? fileIndex.value
    : [...standaloneIds.entries()].find(([, id]) => id === target.id)?.[0] ?? -1;
  const filePath = String(getFileInfoByPane(getActivePane())?.file_path || '');
  if (index < 0 || !filePath) return;
  try {
    const result: any = permanently
      ? await deleteFilePermanently(target.id, filePath)
      : await deleteFile(target.id, filePath);
    const deleted = new Set<number>(result?.deletedFileIds ?? []);
    if (!deleted.has(target.id)) {
      toast.error(t(permanently ? 'msgbox.permanent_delete.files_error' : 'msgbox.move_to_trash.files_error'));
      return;
    }
    // Drop every deleted file (a paired file may go with it).
    const removed = new Set<number>([index]);
    standaloneIds.forEach((id, i) => { if (deleted.has(id)) removed.add(i); });
    const gridLoaded = standaloneGridMounted.value && standaloneGridMatches();
    standaloneDropIndexes(removed);
    // The loaded thumbnails only lose the deleted files; loading the whole folder again took very long.
    if (gridLoaded && standaloneGridRef.value?.removeViewerIndexes([...removed])) {
      standaloneGridFiles.value = [...standaloneFiles];
    }
    toast.success(t(permanently ? 'msgbox.permanent_delete.file_success' : 'msgbox.move_to_trash.file_success', { file: target.name }));
    if (standaloneFiles.length === 0) {
      await invoke('standalone_set_close_to_grid', { enabled: false }).catch(() => {});
      await appWindow.close();
      return;
    }
    await standaloneShow(Math.min(index, standaloneFiles.length - 1));
  } catch (error) {
    console.error('Failed to delete file:', error);
    toast.error(t(permanently ? 'msgbox.permanent_delete.files_error' : 'msgbox.move_to_trash.files_error'));
  }
}

let pendingDeleteShownId = 0;   // the photo deleted from this viewer: the main window tells which photo takes its place

function onDeleteConfirmed() {
  const target = deleteTargetFile.value;
  showDeleteMsgbox.value = false;
  if (!target) return;
  if (standaloneViewer.value) {
    void standaloneDeleteFile(target, deletePermanentlyRequested.value);
    return;
  }
  pendingDeleteShownId = target.id;
  void emit('message-from-image-viewer', {
    message: 'delete-file',
    fileId: target.id,
    permanently: deletePermanentlyRequested.value,
  });
}

const showRenameMsgbox = ref(false);
const renamingFileName = ref<{ name?: string; ext?: string }>({});
const renameErrorMessage = ref('');

function openRenameDialog() {
  if (standaloneArchive.value) {
    toast.warning(t('standalone_archive.read_only'));
    return;
  }
  const file = getFileInfoByPane(getActivePane());
  if (!file?.file_path || !file?.name) return;
  if (isOriginalStorageUnavailable(file)) {
    toast.warning(t('offline.requires_original'));
    return;
  }
  renamingFileName.value = extractFileName(file.name);
  renameErrorMessage.value = '';
  showRenameMsgbox.value = true;
}

async function onRenameFile(newName: string) {
  const pane = getActivePane();
  const file = getFileInfoByPane(pane);
  if (!file) { showRenameMsgbox.value = false; return; }
  const fileName = combineFileName(newName, renamingFileName.value.ext ?? '');
  if (fileName === file.name) {
    showRenameMsgbox.value = false;
    return;
  }
  let newFilePath;
  try {
    newFilePath = await renameFile(file.id, file.file_path, fileName);
  } catch (error) {
    renameErrorMessage.value = `${t('msgbox.rename_file.error')}: ${String(error)}`;
    return;
  }
  if (newFilePath) {
    const changes = { name: fileName, file_path: newFilePath };
    applyFileMetaToPanes(file.id, changes);
    syncFileMetaToContent(file.id, changes);
    showRenameMsgbox.value = false;
    renameErrorMessage.value = '';
  } else {
    renameErrorMessage.value = t('msgbox.rename_file.error');
  }
}

async function copyActiveFilePath() {
  try {
    const count = await copyFilePaths([getFileInfoByPane(getActivePane())], config.settings.groupRawJpegPairs);
    if (count > 0) toast.success(t('file_info.paths_copied', { count }));
  } catch (error) {
    console.error('Failed to copy file path:', error);
    toast.error(t('file_info.copy_path_failed'));
  }
}

async function copyActiveFiles(pane = getActiveFilePane()) {
  const file = getFileInfoByPane(pane);
  if (!file) return;
  try {
    if (isOriginalStorageUnavailable(file)) {
      toast.warning(t('offline.requires_original'));
      return;
    }
    const paths = getClipboardItemPaths(file, config.settings.groupRawJpegPairs);
    if (!paths.length) return;
    const available = await Promise.all(paths.map(path => checkFileAccessibility(path)));
    if (available.some(value => !value)) {
      toast.warning(t('offline.requires_original'));
      return;
    }
    const count = await copyImages(paths, paths.length === 2);
    if (count > 0) {
      toast.success(t('tooltip.copy_image.success', { count: count.toLocaleString() }));
      return;
    }
  } catch (error) {
    console.error('Failed to copy files to clipboard:', error);
  }
  toast.error(t('tooltip.copy_image.failed'));
}

// Handle keyboard shortcuts
function handleVideoSpaceKeyDown(event: KeyboardEvent) {
  if (standaloneGridOpen.value) return;
  if (uiStore.inputStack.length > 0 || getFileInfoByPane(getActivePane())?.file_type !== 2) return;
  handleVideoEscapeShortcut(event, shortcutPlatform, () => closeWindow());
  if (event.defaultPrevented) return;
  handleVideoPlaybackShortcut(event, shortcutPlatform, () => getViewerRef(getActivePane())?.togglePlay?.());
}

function handleKeyDown(event: KeyboardEvent) {
  if(uiStore.inputStack.length > 0) {
    return;
  }

  const isEditingText = event.target instanceof HTMLElement
    && (event.target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(event.target.tagName));
  // Standalone viewer: the thumbnails of the folder have their own keys (and Enter never closes this viewer).
  if (standaloneViewer.value) {
    if (standaloneGridOpen.value) return;
    if (!isEditingText && !event.ctrlKey && !event.metaKey && !event.altKey
      && (event.key === 'Enter' || matchesShortcut('view.openGrid', event, shortcutPlatform))) {
      event.preventDefault();
      if (!event.repeat) openStandaloneGrid();
      return;
    }
  }
  if (!isEditingText && matchesShortcut('view.toggleFullscreen', event, shortcutPlatform)) {
    event.preventDefault();
    if (!event.repeat) toggleNativeFullScreen();
    return;
  }
  if (matchesShortcut('file.openExternalApp', event, shortcutPlatform) && !isEditingText) {
    event.preventDefault();
    if (!event.repeat) void openActiveFileInExternalApp();
    return;
  }
  if (!isEditingText && !event.repeat && matchesShortcut('file.deletePermanently', event, shortcutPlatform)) {
    event.preventDefault();
    openDeleteDialog(true);
    return;
  }
  if (!isEditingText && !event.repeat && matchesShortcut('file.trash', event, shortcutPlatform)) {
    event.preventDefault();
    openDeleteDialog(false);
    return;
  }
  if (matchesShortcut('file.rename', event, shortcutPlatform) && !isEditingText) {
    event.preventDefault();
    if (!event.repeat) openRenameDialog();
    return;
  }
  if (matchesShortcut('file.copyPath', event, shortcutPlatform) && !isEditingText) {
    event.preventDefault();
    if (!event.repeat) void copyActiveFilePath();
    return;
  }

  if (event.key === 'Tab' && splitCount.value > 1 && !event.ctrlKey && !event.metaKey && !event.altKey) {
    event.preventDefault();
    const panes = getAvailablePanes();
    if (panes.length === 0) return;
    const currentIndex = panes.indexOf(activePane.value);
    const direction = event.shiftKey ? -1 : 1;
    const startIndex = currentIndex >= 0 ? currentIndex : 0;
    setActivePane(panes[(startIndex + direction + panes.length) % panes.length]);
    return;
  }

  // Keep only close and background shortcuts available during slideshow.
  if (
    isSlideShow.value &&
    !matchesShortcut('view.close', event, shortcutPlatform) &&
    !matchesShortcut('view.cycleBackground', event, shortcutPlatform) &&
    getMatchedViewBackground(event) === null
  ) {
    return;
  }

  if (matchesShortcut('file.copy', event, shortcutPlatform) && !isEditingText) {
    event.preventDefault();
    if (!event.repeat) void copyActiveFiles();
    return;
  }

  // Typed zoom: digits on the numpad (or the plain top row) set that zoom in
  // percent, e.g. 5 then 5 -> 55 %. Shift+digit stays reserved for ratings.
  // Handled before the rating shortcuts, otherwise the plain top-row digits (no numpad) rate the photo.
  if (!isEditingText && !event.ctrlKey && !event.altKey && !event.metaKey
    && /^[0-9]$/.test(event.key) && (event.code.startsWith('Numpad') || !event.shiftKey)
    && getViewerRef(getActivePane())?.typeZoomDigit?.(event.key)) {
    event.preventDefault();
    return;
  }

  const ratingShortcut = getMatchedRating(event);
  if (ratingShortcut !== null) {
    event.preventDefault();
    if (!event.repeat) void setCurrentFileRating(ratingShortcut, getActiveFilePane(), event.shiftKey && config.settings.shiftAdvanceMetadata === true);
    return;
  }

  const cullingShortcut = getMatchedCulling(event);
  if (cullingShortcut !== null) {
    event.preventDefault();
    if (!event.repeat) void setCurrentFileCullingFlag(cullingShortcut, getActiveFilePane(), event.shiftKey && config.settings.shiftAdvanceMetadata === true, cullingShortcut !== 0);
    return;
  }


  if (matchesShortcut('view.cycleBackground', event, shortcutPlatform)) {
    event.preventDefault();
    config.cycleViewBackground();
    void emit('settings-viewBackground-changed', config.settings.viewBackground);
    return;
  }

  const viewBackground = getMatchedViewBackground(event);
  if (viewBackground !== null) {
    event.preventDefault();
    setViewerBackground(viewBackground);
    return;
  }

  if (matchesShortcut('view.upscale', event, shortcutPlatform)) {
    const target = event.target as HTMLElement | null;
    if (event.defaultPrevented || target?.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target?.tagName || '')) return;
    event.preventDefault();
    if (!event.repeat) getViewerRef(getActivePane())?.toggleUpscale?.();
    return;
  }

  if (matchesShortcut('view.upscalePrev', event, shortcutPlatform) || matchesShortcut('view.upscaleNext', event, shortcutPlatform)) {
    const target = event.target as HTMLElement | null;
    if (event.defaultPrevented || target?.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target?.tagName || '')) return;
    event.preventDefault();
    if (!event.repeat) getViewerRef(getActivePane())?.cycleUpscale?.(matchesShortcut('view.upscaleNext', event, shortcutPlatform) ? 1 : -1);
    return;
  }

  if (matchesShortcut('view.toggleAfAreas', event, shortcutPlatform)) {
    const target = event.target as HTMLElement | null;
    if (event.defaultPrevented || target?.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target?.tagName || '')) return;
    event.preventDefault();
    if (!event.repeat) getViewerRef(getActivePane())?.toggleAfAreas?.();
    return;
  }

  if (matchesShortcut('meta.favorite', event, shortcutPlatform)) {
    event.preventDefault();
    if (!event.repeat) void toggleFavorite(getActiveFilePane(), event.shiftKey && config.settings.shiftAdvanceMetadata === true);
    return;
  }

  if (matchesShortcut('meta.tag', event, shortcutPlatform)) {
    event.preventDefault();
    clickTag(getActiveFilePane());
    return;
  }

  if (matchesShortcut('meta.edit', event, shortcutPlatform)) {
    event.preventDefault();
    if (!event.repeat) openCommentEditor(getActiveFilePane());
    return;
  }

  if (matchesShortcut('meta.collection', event, shortcutPlatform)) {
    event.preventDefault();
    clickAddToCollection(getActiveFilePane());
    return;
  }

  if (!isEditingText && matchesShortcut('view.cycleRawPreview', event, shortcutPlatform)) {
    if (!event.repeat && getViewerRef(getActivePane())?.cycleRawPreview?.()) event.preventDefault();
    return;
  }

  if (matchesShortcut('meta.rotate', event, shortcutPlatform)
    || matchesShortcut('meta.rotateCounterclockwise', event, shortcutPlatform)) {
    event.preventDefault();
    void clickRotate(getActiveFilePane(), event.shiftKey ? -90 : 90);
    return;
  }

  if (matchesShortcut('view.togglePane', event, shortcutPlatform) && splitCount.value > 1) {
    event.preventDefault();
    const panes = getAvailablePanes();
    if (panes.length === 0) return;
    const currentIndex = panes.indexOf(activePane.value);
    setActivePane(panes[((currentIndex >= 0 ? currentIndex : -1) + 1) % panes.length]);
    return;
  }

  if (!isEditingText && handlePanKeyDown(event)) return;

  const matchedAction = getMatchedViewAction(event);
  if (matchedAction === 'view.closeEnter' && (isEditingText || event.repeat)) return;
  if (matchedAction) {
    event.preventDefault();
    viewActions[matchedAction]?.();
  }
}

const ratingActions: Array<{ actionId: ShortcutActionId; rating: number }> = [
  { actionId: 'meta.rating.clear', rating: 0 },
  { actionId: 'meta.rating.one', rating: 1 },
  { actionId: 'meta.rating.two', rating: 2 },
  { actionId: 'meta.rating.three', rating: 3 },
  { actionId: 'meta.rating.four', rating: 4 },
  { actionId: 'meta.rating.five', rating: 5 },
];
const cullingActions: Array<{ actionId: ShortcutActionId; cullingFlag: number }> = [
  { actionId: 'meta.culling.pick', cullingFlag: 1 },
  { actionId: 'meta.culling.reject', cullingFlag: 2 },
  { actionId: 'meta.culling.unreviewed', cullingFlag: 0 },
];

function getMatchedRating(event: KeyboardEvent) {
  const match = ratingActions.find(({ actionId }) => matchesShortcut(actionId, event, shortcutPlatform));
  return match ? match.rating : null;
}

function getMatchedCulling(event: KeyboardEvent) {
  const match = cullingActions.find(({ actionId }) => matchesShortcut(actionId, event, shortcutPlatform));
  return match ? match.cullingFlag : null;
}

function getMatchedViewBackground(event: KeyboardEvent): number | null {
  const match = VIEW_BACKGROUND_SHORTCUTS.find(({ actionId }) => matchesShortcut(actionId, event, shortcutPlatform));
  return match?.value ?? null;
}

// Exact zoom dialog (Z): shows the current zoom and applies a typed one.
const zoomDialogOpen = ref(false);
const zoomInput = ref('');
const zoomInputRef = ref<HTMLInputElement | null>(null);

function openZoomDialog() {
  const viewer = getViewerRef(getActivePane());
  const current = Number(viewer?.getZoomPercent?.() ?? 0);
  zoomInput.value = current > 0 ? formatZoomPercent(current) : '';
  zoomDialogOpen.value = true;
  void nextTick(() => {
    zoomInputRef.value?.focus();
    zoomInputRef.value?.select();
  });
}

function closeZoomDialog() {
  zoomDialogOpen.value = false;
}

function applyZoomDialog() {
  const percent = Number(zoomInput.value.trim().replace(/\s/g, '').replace(',', '.').replace(/%$/, ''));
  if (Number.isFinite(percent) && percent > 0) {
    getViewerRef(getActivePane())?.setZoomPercent?.(percent);
  }
  closeZoomDialog();
}

const viewActions: Partial<Record<ShortcutActionId, () => void>> = {
  'view.previous': () => clickPrev(getActivePane()),
  'view.next': () => clickNext(getActivePane()),
  'view.pageUp': () => clickPrev(getActivePane()),
  'view.pageDown': () => clickNext(getActivePane()),
  'view.zoomLock': () => getViewerRef(getActivePane())?.toggleZoomLock?.(),
  'view.viewportLock': () => getViewerRef(getActivePane())?.toggleViewportLock?.(),
  'view.viewportLockMode': () => toast.info(t(toggleViewportLockMode(config) === 1 ? 'image_viewer.viewport_lock_mode_free' : 'image_viewer.viewport_lock_mode_block')),
  'view.viewportLockCarry': () => toast.info(t(toggleViewportLockCarry(config) ? 'image_viewer.viewport_lock_carry_on' : 'image_viewer.viewport_lock_carry_off')),
  'view.cyclePanBeyondEdges': () => toast.info(t(`image_viewer.${PAN_MODE_LABEL_KEYS[cyclePanMode(config)]}`)),
  'view.first': () => clickHome(getActivePane()),
  'view.last': () => clickEnd(getActivePane()),
  'view.zoomIn': () => clickZoomIn(getActivePane()),
  'view.zoomOut': () => clickZoomOut(getActivePane()),
  'view.zoomInDirectional': () => clickZoomIn(getActivePane()),
  'view.zoomOutDirectional': () => clickZoomOut(getActivePane()),
  'view.zoomFit': () => toggleZoomFit(getActivePane()),
  'view.zoomSet': () => openZoomDialog(),
  'view.zoomFitWidth': () => getViewerRef(getActivePane())?.zoomFitWidth?.(),
  'view.zoomFitScreen': () => getViewerRef(getActivePane())?.zoomFitScreen?.(),
  'view.zoomActual': () => getViewerRef(getActivePane())?.zoomActualSize?.(),
  'view.infoTip': () => toggleInfoTip(),
  'view.loadTiming': () => toggleLoadTiming(),
  // Same key saves, and ends the following of the viewport when it is on.
  'view.saveViewport': () => {
    const viewer = getViewerRef(getActivePane());
    if (followViewport.value) {
      // Stop carrying the viewport to the next images; the current image keeps its saved one.
      followViewport.value = null;
      toast.success(t('image_viewer.viewport_follow_stopped'));
    }
    else viewer?.toggleSavedViewport?.();
  },
  'view.clearViewport': () => getViewerRef(getActivePane())?.clearSavedViewport?.(),
  'view.openSettings': () => void openSettingsWindow(),
  'view.close': () => closeWindow(),
  'view.closeEnter': () => closeWindow(),
};

const viewActionOrder: ShortcutActionId[] = [
  'view.previous',
  'view.next',
  'view.pageUp',
  'view.pageDown',
  'view.zoomLock',
  'view.viewportLock',
  'view.viewportLockCarry',
  'view.viewportLockMode',
  'view.cyclePanBeyondEdges',
  'view.first',
  'view.last',
  'view.zoomIn',
  'view.zoomOut',
  'view.zoomInDirectional',
  'view.zoomOutDirectional',
  'view.zoomFit',
  'view.zoomSet',
  'view.zoomFitWidth',
  'view.zoomFitScreen',
  'view.zoomActual',
  'view.infoTip',
  'view.loadTiming',
  'view.saveViewport',
  'view.clearViewport',
  'view.openSettings',
  'view.close',
  'view.closeEnter',
];

// ---- Arrow keys move a zoomed photo ----
// A short press moves it by a small step; when the key is held, after a short delay the speed grows smoothly
// (own requestAnimationFrame loop, not the key repeat of the system). Shift = faster. Only along an axis where the
// photo is bigger than the window, otherwise the key keeps its other job (left/right: previous/next photo).
const PAN_ACTIONS: Array<{ actionId: ShortcutActionId; dx: number; dy: number }> = [
  { actionId: 'view.panLeft', dx: -1, dy: 0 },
  { actionId: 'view.panRight', dx: 1, dy: 0 },
  { actionId: 'view.panUp', dx: 0, dy: -1 },
  { actionId: 'view.panDown', dx: 0, dy: 1 },
];
function panStepRatio(): number {      // one tap: this part of the window size (setting, default 2 %)
  const pct = Number(config.settings.panKeyStepPct);
  return Math.min(Math.max(Number.isFinite(pct) && pct > 0 ? pct : 2, 0.1), 50) / 100;
}
const PAN_HOLD_DELAY_MS = 250;     // held key: smooth movement starts after this
const PAN_SPEED_MIN = 300;         // px/s at the start of the smooth movement
const PAN_SPEED_MAX = 2000;        // px/s after PAN_RAMP_MS
const PAN_RAMP_MS = 1000;
const PAN_FAST = 3;                // Shift multiplier
const panHeld = new Map<string, { dx: number; dy: number; since: number }>();   // by event.code
let panPane: Pane = 'left';
let panFast = false;
let panFrame = 0;
let panLastTime = 0;

function handlePanKeyDown(event: KeyboardEvent): boolean {
  const action = PAN_ACTIONS.find(({ actionId }) => matchesShortcut(actionId, event, shortcutPlatform));
  if (!action) return false;
  const pane = panHeld.size > 0 ? panPane : getActivePane();
  const viewer = getViewerRef(pane);
  const axes = viewer?.getPanAxes?.();
  if (!axes || (action.dx && !axes.x) || (action.dy && !axes.y)) return false;   // the whole photo is visible
  event.preventDefault();
  panFast = event.shiftKey;
  if (event.repeat || panHeld.has(event.code)) return true;                       // our own loop does the repeating
  panPane = pane;
  panHeld.set(event.code, { dx: action.dx, dy: action.dy, since: performance.now() });
  viewer.panBy?.(action.dx * window.innerWidth * panStepRatio() * (panFast ? PAN_FAST : 1),
    action.dy * window.innerHeight * panStepRatio() * (panFast ? PAN_FAST : 1));
  startPanLoop();
  return true;
}

function handlePanKeyUp(event: KeyboardEvent) {
  panFast = event.shiftKey;
  if (panHeld.delete(event.code) && panHeld.size === 0) stopPanLoop();
}

function startPanLoop() {
  if (panFrame) return;
  panLastTime = performance.now();
  panFrame = requestAnimationFrame(panTick);
}

function stopPanLoop() {
  panHeld.clear();
  if (panFrame) cancelAnimationFrame(panFrame);
  panFrame = 0;
  getViewerRef(panPane)?.endKeyboardPan?.();
}

function panTick(now: number) {
  panFrame = 0;
  if (panHeld.size === 0) return;
  const dt = Math.min(now - panLastTime, 100) / 1000;
  panLastTime = now;
  let dx = 0;
  let dy = 0;
  for (const key of panHeld.values()) {
    const held = now - key.since - PAN_HOLD_DELAY_MS;
    if (held <= 0) continue;
    const speed = PAN_SPEED_MIN + (PAN_SPEED_MAX - PAN_SPEED_MIN) * Math.min(1, held / PAN_RAMP_MS);
    dx += key.dx * speed * dt;
    dy += key.dy * speed * dt;
  }
  if (dx || dy) {
    const mul = panFast ? PAN_FAST : 1;
    getViewerRef(panPane)?.panBy?.(dx * mul, dy * mul);
  }
  panFrame = requestAnimationFrame(panTick);
}

function getMatchedViewAction(event: KeyboardEvent) {
  if (isMac && event.metaKey && !event.ctrlKey && !event.altKey && !event.shiftKey) {
    if (event.key === 'ArrowUp') return 'view.first';
    if (event.key === 'ArrowDown') return 'view.last';
  }
  return viewActionOrder.find((actionId) => matchesShortcut(actionId, event, shortcutPlatform));
}

function getActivePane(): Pane {
  return splitCount.value > 1 ? activePane.value : 'left';
}

function setActivePane(pane: Pane) {
  if (!isPaneAvailable(pane)) return;
  activePane.value = pane;
}

function isPaneAvailable(pane: Pane) {
  return getFileIdByPane(pane) > 0;
}

function getAvailablePanes() {
  return visiblePanes.value.filter(isPaneAvailable);
}

function setPaneViewerRef(pane: Pane, viewer: any) {
  if (viewer) paneViewerRefs.set(pane, viewer);
  else paneViewerRefs.delete(pane);
  if (pane === 'left') mediaViewerRef.value = viewer;
  if (pane === 'right') rightMediaViewerRef.value = viewer;
}

function getViewerRef(pane: Pane) {
  return paneViewerRefs.get(pane)
    || (pane === 'right' ? rightMediaViewerRef.value : pane === 'left' ? mediaViewerRef.value : null);
}

function paneBorderClass(pane: Pane) {
  if (splitCount.value !== 4) return pane === 'left' ? 'border-r border-base-content/10' : '';
  return {
    left: 'border-r border-b border-base-content/10',
    right: 'border-b border-base-content/10',
    bottomLeft: 'border-r border-base-content/10',
    bottomRight: '',
  }[pane];
}

function syncViewportFrom(pane: Pane, animate = false) {
  if (splitCount.value === 1 || !isSyncViewport.value) return;

  const sourceRef = getViewerRef(pane);
  const viewport = sourceRef?.getViewportState?.();
  if (!viewport) return;

  syncingPane.value = pane;
  for (const targetPane of visiblePanes.value) {
    if (targetPane !== pane) {
      getViewerRef(targetPane)?.applyViewportState?.(viewport, !animate);
    }
  }
  syncingPane.value = '';
}

function handleViewportChange(viewport: any, pane: Pane) {
  if (splitCount.value === 1 || !isSyncViewport.value) return;
  if (syncingPane.value) return;

  const shouldAnimate = animateSyncOnce.value;
  animateSyncOnce.value = false;
  syncingPane.value = pane;
  // Drag/wheel sync stays no-animation; zoom-fit sync can opt-in animation.
  for (const targetPane of visiblePanes.value) {
    if (targetPane !== pane) {
      getViewerRef(targetPane)?.applyViewportState?.(viewport, !shouldAnimate);
    }
  }
  syncingPane.value = '';
}

function getZoomFitByPane(pane: Pane) {
  if (pane === 'right') return rightIsZoomFit.value;
  if (pane === 'bottomLeft' || pane === 'bottomRight') return extraPaneState[pane].isZoomFit;
  return isZoomFit.value;
}

function setZoomFitByPane(pane: Pane, val: boolean) {
  if (pane === 'right') {
    rightIsZoomFit.value = val;
    return;
  }
  if (pane === 'bottomLeft' || pane === 'bottomRight') {
    extraPaneState[pane].isZoomFit = val;
    return;
  }
  isZoomFit.value = val;
}

function handleZoomFitUpdate(val: boolean, pane: Pane) {
  setActivePane(pane);
  setZoomFitByPane(pane, val);
  if (splitCount.value > 1 && isSyncViewport.value) {
    animateSyncOnce.value = true;
  }
}

function setViewerBackground(value: number) {
  config.setViewBackground(value);
  void emit('settings-viewBackground-changed', config.settings.viewBackground);
}

// Handle resize event
const handleResize = async () => {
  if(isMac) {
    const checkFullScreen = async () => {
      isFullScreen.value = await appWindow.isFullscreen();
    };
    await checkFullScreen();
    setTimeout(checkFullScreen, 600); 
  }
};

watch(() => Number(config.settings.scale || 1), (newScale) => {
  applyViewerScale(newScale);
});

// watch language
watch(() => config.settings.language, (newLanguage) => {
    console.log('Language changed to:', newLanguage);
    locale.value = newLanguage; // update locale based on config.settings.language
});

// watch full screen
let preparedWindowSized = false;
watch(() => isFullScreen.value, async (newFullScreen) => {
  if (!config.imageViewer) {
    (config as any).imageViewer = { isSyncViewport: false, isFullScreen: false };
  }
  config.imageViewer.isFullScreen = newFullScreen;

  // A prepared viewer that still waits leaves its hidden window alone: full screen would take the focus from the photo
  // the user is looking at. The backend makes it full screen together with its photo.
  if (standaloneStart.photo) await standaloneStart.photo;

  if(isWin) {
    const pauseWindowTransition = () => new Promise(resolve => setTimeout(resolve, 80));

    if (newFullScreen) {
      wasMaximizedBeforeFullScreen.value = await appWindow.isMaximized();
      await appWindow.setResizable(true);

      if (wasMaximizedBeforeFullScreen.value) {
        await appWindow.unmaximize();
        await pauseWindowTransition();
      }

      if (!(await appWindow.isFullscreen())) {
        await appWindow.setFullscreen(true);
      }
    } else {
      if (await appWindow.isFullscreen()) {
        await appWindow.setFullscreen(false);
        await pauseWindowTransition();
        if (standaloneStart.photo && !preparedWindowSized) {
          // The window of a prepared viewer was laid over the whole screen: give it the usual size of a new one.
          preparedWindowSized = true;
          await appWindow.setSize(new LogicalSize(1200, 800));
          await appWindow.center();
        }
      }

      await appWindow.setResizable(true);

      if (wasMaximizedBeforeFullScreen.value) {
        await appWindow.maximize();
      }

      wasMaximizedBeforeFullScreen.value = false;
    }
  } else if (isMac) {
      if (newFullScreen !== await appWindow.isFullscreen()) {
        await appWindow.setFullscreen(newFullScreen);
    }
  }
}); 

watch(() => isSyncViewport.value, (isSync) => {
  if (!isCompareModeSession.value) return;
  if (!config.imageViewer) {
    (config as any).imageViewer = { isSyncViewport: false, isFullScreen: false };
  }
  config.imageViewer.isSyncViewport = isSync;
});

// watch file changed
watch(() => fileId.value, async () => {
  fileInfo.value = await (takeLaunchInfo(fileId.value) || getFileInfo(fileId.value));
  iconRotate.value = fileInfo.value.rotate || 0;
  console.log('fileInfo:', fileInfo.value);
  if (isSlideShow.value) {
    scheduleNextSlide();
  }
});

watch(() => rightFileId.value, async () => {
  if (rightFileId.value > 0) {
    rightFileInfo.value = await getFileInfo(rightFileId.value);
  } else {
    rightFileInfo.value = null;
  }
});

for (const pane of ['bottomLeft', 'bottomRight'] as const) {
  watch(() => extraPaneState[pane].fileId, async (newFileId) => {
    extraPaneState[pane].fileInfo = newFileId > 0 ? await getFileInfo(newFileId) : null;
  });
}

// Expose the current state in the native window title so external tools
// (e.g. AutoHotkey: WinGetTitle) can read it. Format, "|"-separated:
//   Lap Image Viewer | <zoom %> | <width>x<height> | <size in MB> | <file name>
// (only when the setting `viewerTitleInfo` is on; otherwise just "Lap Image Viewer")
const windowTitleInfo = computed(() => {
  const file = fileInfo.value;
  // A dialog (rename, delete confirmation...) is open: mark it so external tools can tell.
  const dialogSuffix = uiStore.inputStack.length > 0 ? ' | Dialog' : '';
  // Thumbnails of the folder (standalone): a fixed title so external tools can tell the two modes apart.
  if (standaloneViewer.value && standaloneGridOpen.value) return 'Lap Image Viewer | Thumbnails';
  if (!file || !config.settings.viewerTitleInfo) return `Lap Image Viewer${dialogSuffix}`;
  const zoom = Math.round(imageScale.value * (window.devicePixelRatio || 1) * 100);
  const resolution = file.width && file.height ? `${file.width}x${file.height}` : '-';
  const sizeMb = file.size > 0 ? (file.size / (1024 * 1024)).toFixed(2) : '-';
  return `Lap Image Viewer | ${zoom}% | ${resolution} | ${sizeMb} MB | ${file.name ?? ''}${dialogSuffix}`;
});
watch(windowTitleInfo, (title) => {
  document.title = title; // WebView2 may mirror the page title; keep both in sync
  void appWindow.setTitle(title).catch(() => {});
}, { immediate: true });

// watch file index
watch(() => fileIndex.value, async (newIndex) => {
  if(newIndex === -1) {
    stopSlideShow();
    iconRotate.value = 0; // reset rotation
  } 
});

// Check if current file is a video
function isCurrentFileVideo() {
  return fileInfo.value?.file_type === 2;
}

function clearSlideShowTimer() {
  if (timer) {
    clearTimeout(timer);
    timer = null;
  }
}

function advanceSlideShow() {
  if (fileCount.value <= 0) return;

  if (fileIndex.value >= fileCount.value - 1) {
    requestFileAtIndex(0, 'left');
    return;
  }
  requestFileAtIndex(fileIndex.value + 1, 'left');
}

// Schedule next slide based on file type
function scheduleNextSlide() {
  clearSlideShowTimer();

  if (!isSlideShow.value) return;

  // If current file is video, don't set timer - video's ended event will trigger next
  if (isCurrentFileVideo() && !isOriginalUnavailable(fileInfo.value)) {
    return;
  }

  const interval = getSlideShowInterval(slideShowIntervalIndex.value) * 1000;
  timer = setTimeout(() => {
    advanceSlideShow();
  }, interval);
}

watch(() => isOriginalUnavailable(fileInfo.value), () => {
  if (isSlideShow.value) scheduleNextSlide();
});

function startSlideShow() {
  scheduleNextSlide();
}

function stopSlideShow() {
  isSlideShow.value = false;
  clearSlideShowTimer();
}

// Called when video ends in slideshow mode
function handleSlideshowNext() {
  if (isSlideShow.value) {
    advanceSlideShow();
  }
}

watch(() => slideShowIntervalIndex.value, () => {
  if (isSlideShow.value && !isCurrentFileVideo()) {
    scheduleNextSlide();
  }
});

function ensureRightPaneLoaded() {
  if (splitCount.value === 1) return;
  if (isCompareModeSession.value && compareFileCount.value < 2) {
    clearSecondaryPanes();
    return;
  }
  if (rightFileIndex.value >= 0 && rightFileId.value > 0) return;
  if (fileCount.value <= 0 || fileIndex.value < 0) return;

  const nextIndex = Math.min(fileIndex.value + 1, fileCount.value - 1);
  requestFileAtIndex(nextIndex, 'right');
}

function ensureFourPanesLoaded() {
  if (splitCount.value !== 4 || fileCount.value <= 0 || fileIndex.value < 0) return;
  ensureRightPaneLoaded();
  for (const [pane, offset] of [['bottomLeft', 2], ['bottomRight', 3]] as const) {
    if (isCompareModeSession.value && offset >= compareFileCount.value) continue;
    if (extraPaneState[pane].fileIndex >= 0 && extraPaneState[pane].fileId > 0) continue;
    requestFileAtIndex(Math.min(fileIndex.value + offset, fileCount.value - 1), pane);
  }
}

function clearSecondaryPanes() {
  rightFileId.value = 0;
  rightFileIndex.value = -1;
  rightFileInfo.value = null;
  rightNextFilePath.value = '';
  rightIsZoomFit.value = true;
  for (const pane of ['bottomLeft', 'bottomRight'] as const) {
    Object.assign(extraPaneState[pane], {
      fileId: 0, fileIndex: -1, fileInfo: null, nextFilePath: '',
      isZoomFit: true, scale: 1, minScale: 0, maxScale: 10,
    });
  }
}

watch(() => splitCount.value, (count) => {
  if (count > 1) {
    ensureRightPaneLoaded();
    ensureFourPanesLoaded();
  }
});

watch(() => [fileIndex.value, fileCount.value], () => {
  ensureRightPaneLoaded();
  ensureFourPanesLoaded();
});

function requestFileAtIndex(index: number, pane: Pane = 'left') {
  emit('message-from-image-viewer', { message: 'request-file-at-index', index, pane, windowLabel: appWindow.label });
}

function getFileInfoByPane(pane: Pane = 'left') {
  if (pane === 'right') return rightFileInfo.value;
  if (pane === 'bottomLeft' || pane === 'bottomRight') return extraPaneState[pane].fileInfo;
  return fileInfo.value;
}

function getFileIdByPane(pane: Pane = 'left') {
  if (pane === 'right') return rightFileId.value;
  if (pane === 'bottomLeft' || pane === 'bottomRight') return extraPaneState[pane].fileId;
  return fileId.value;
}

function getFileIndexByPane(pane: Pane = 'left') {
  if (pane === 'right') return rightFileIndex.value;
  if (pane === 'bottomLeft' || pane === 'bottomRight') return extraPaneState[pane].fileIndex;
  return fileIndex.value;
}

function getNeighborPathsByPane(pane: Pane = 'left') {
  return pane === 'left' ? neighborFilePaths.value : [];
}

function getNextFilePathByPane(pane: Pane = 'left') {
  if (pane === 'right') return rightNextFilePath.value;
  if (pane === 'bottomLeft' || pane === 'bottomRight') return extraPaneState[pane].nextFilePath;
  return nextFilePath.value;
}

function getPaneScale(pane: Pane) {
  if (pane === 'right') {
    return {
      scale: rightImageScale.value,
      min: rightImageMinScale.value, max: rightImageMaxScale.value,
    };
  }
  if (pane === 'bottomLeft' || pane === 'bottomRight') {
    const state = extraPaneState[pane];
    return {
      scale: state.scale,
      min: state.minScale, max: state.maxScale,
    };
  }
  return {
    scale: imageScale.value,
    min: imageMinScale.value, max: imageMaxScale.value,
  };
}

function getActiveFilePane() {
  return splitCount.value > 1 ? activePane.value : 'left';
}

function syncFileMetaToContent(targetFileId: number, changes: Record<string, any>) {
  emit('message-from-image-viewer', {
    message: 'update-file-meta',
    fileId: targetFileId,
    changes,
  });
}

function applyFileMetaToPanes(targetFileId: number, changes: Record<string, any>) {
  for (const pane of allPanes) {
    const target = getFileInfoByPane(pane);
    if (targetFileId === getFileIdByPane(pane) && target) {
      Object.assign(target, changes);
    }
  }
}

function clickPrev(pane: Pane = 'left') {
  setActivePane(pane);
  const currentIndex = getFileIndexByPane(pane);
  const viewerRef = getViewerRef(pane);
  if (currentIndex > 0) {
    requestFileAtIndex(currentIndex - 1, pane);
  } else if (standaloneViewer.value && fileCount.value > 1) {
    // Standalone viewer: before the first photo comes the last one.
    requestFileAtIndex(fileCount.value - 1, pane);
  } else {
    viewerRef?.showMessage((localeMsg.value as any).tooltip.image_viewer.first_image);
  }
}

function clickNext(pane: Pane = 'left') {
  setActivePane(pane);
  const currentIndex = getFileIndexByPane(pane);
  const viewerRef = getViewerRef(pane);

  // Fix loop for slideshow
  if ((isSlideShow.value || (standaloneViewer.value && fileCount.value > 1)) && currentIndex >= fileCount.value - 1) {
    requestFileAtIndex(0, pane);
    return;
  }
  
  if (currentIndex < fileCount.value - 1) {
    requestFileAtIndex(currentIndex + 1, pane);
  } else {
    viewerRef?.showMessage((localeMsg.value as any).tooltip.image_viewer.last_image);
  }
}

function clickHome(pane: Pane = 'left') {
  setActivePane(pane);
  requestFileAtIndex(0, pane);
}

function clickEnd(pane: Pane = 'left') {
  setActivePane(pane);
  requestFileAtIndex(fileCount.value - 1, pane);
}

function clickSlideShow(pane: Pane = 'left') {
  setActivePane(pane);
  isSlideShow.value = !isSlideShow.value;
  if (isSlideShow.value) {
    startSlideShow();
  } else {
    stopSlideShow();
  }
}

const clickZoomIn = (pane: Pane = 'left') => {
  setActivePane(pane);
  getViewerRef(pane)?.zoomIn();
};

const clickZoomOut = (pane: Pane = 'left') => {
  setActivePane(pane);
  getViewerRef(pane)?.zoomOut();
};

const clickZoomActual = (pane: Pane = 'left') => {
  setActivePane(pane);
  getViewerRef(pane)?.zoomActual();
};

const toggleZoomFit = (pane: Pane = 'left') => {
  const current = getZoomFitByPane(pane);
  handleZoomFitUpdate(!current, pane);
};

const toggleNativeFullScreen = () => {
  isFullScreen.value = !isFullScreen.value;
};

const closeWindow = () => {
  followViewport.value = null;
  appWindow.close();
}

const clickScale = (event: any, pane: Pane = 'left') => {
  if (pane === 'right') {
    rightImageScale.value = event.scale;
    rightImageMinScale.value = event.minScale;
    rightImageMaxScale.value = event.maxScale;
    return;
  }
  if (pane === 'bottomLeft' || pane === 'bottomRight') {
    const state = extraPaneState[pane];
    state.scale = event.scale;
    state.minScale = event.minScale;
    state.maxScale = event.maxScale;
    return;
  }

  imageScale.value = event.scale;
  imageMinScale.value = event.minScale;
  imageMaxScale.value = event.maxScale;
};

const toggleSyncViewport = () => {
  if (splitCount.value === 1) return;
  isSyncViewport.value = !isSyncViewport.value;
  if (isSyncViewport.value) {
    syncViewportFrom(activePane.value);
  }
};

function advanceAfterMetadataShortcut(fileId: number, pane: Pane) {
  if (getFileIdByPane(pane) === fileId && getActiveFilePane() === pane
      && getFileIndexByPane(pane) < fileCount.value - 1) {
    clickNext(pane);
  }
}

const toggleFavorite = async (pane: Pane = 'left', advance = false) => {
  const target = getFileInfoByPane(pane);
  const currentFileId = getFileIdByPane(pane);
  if (!target || currentFileId <= 0) return;

  const previous = target.is_favorite;
  const isFavorite = !previous;
  applyFileMetaToPanes(currentFileId, { is_favorite: isFavorite });
  if (await setFileFavorite(currentFileId, isFavorite) === null) {
    applyFileMetaToPanes(currentFileId, { is_favorite: previous });
    return;
  }
  syncFileMetaToContent(currentFileId, { is_favorite: isFavorite });
  if (advance) advanceAfterMetadataShortcut(currentFileId, pane);
};

const setCurrentFileRating = async (rating: number, pane: Pane = 'left', advance = false) => {
  const target = getFileInfoByPane(pane);
  const currentFileId = getFileIdByPane(pane);
  if (!target || currentFileId <= 0) return;

  const previous = Number(target.rating || 0);
  const normalized = Math.max(0, Math.min(5, rating));
  applyFileMetaToPanes(currentFileId, { rating: normalized });
  if (await setFileRating(currentFileId, normalized) === null) {
    applyFileMetaToPanes(currentFileId, { rating: previous });
    return;
  }
  syncFileMetaToContent(currentFileId, { rating: normalized });
  if (advance) advanceAfterMetadataShortcut(currentFileId, pane);
};

const setCurrentFileCullingFlag = async (cullingFlag: number, pane: Pane = 'left', advance = false, toggle = false) => {
  const target = getFileInfoByPane(pane);
  const currentFileId = getFileIdByPane(pane);
  if (!target || currentFileId <= 0) return;

  const previous = Number(target.culling_flag ?? target.cullingFlag ?? 0);
  const normalized = toggle && previous === cullingFlag ? 0 : Math.max(0, Math.min(2, cullingFlag));
  applyFileMetaToPanes(currentFileId, { culling_flag: normalized });
  const result = await setFileCullingFlag(currentFileId, normalized);
  if (result === null) {
    applyFileMetaToPanes(currentFileId, { culling_flag: previous });
    return;
  }
  syncFileMetaToContent(currentFileId, { culling_flag: normalized });
  void emit('culling-status-updated');
  if (advance) advanceAfterMetadataShortcut(currentFileId, pane);
};

const clickRotate = async (pane: Pane = 'left', rotateDelta = 90) => {
  const target = getFileInfoByPane(pane);
  const currentFileId = getFileIdByPane(pane);
  if (!target || currentFileId <= 0) return;

  const rotate = (Number(target.rotate) || 0) + rotateDelta;
  applyFileMetaToPanes(currentFileId, { rotate });
  for (const targetPane of allPanes) {
    if (getFileIdByPane(targetPane) === currentFileId) {
      getViewerRef(targetPane)?.rotateView?.(rotateDelta);
    }
  }
  await setFileRotate(currentFileId, rotate);
  syncFileMetaToContent(currentFileId, { rotate });
};

const clickTag = (pane: Pane = 'left') => {
  const currentFileId = getFileIdByPane(pane);
  if (currentFileId <= 0) return;

  setActivePane(pane);
  taggingFileIds.value = [currentFileId];
  showTaggingDialog.value = true;
};

const openCommentEditor = (pane: Pane = 'left') => {
  if (showCommentMsgbox.value || !getVisibleEditableMetadataFields(config.infoPanel.fields).length) return;
  const currentFileId = getFileIdByPane(pane);
  if (currentFileId <= 0) return;

  setActivePane(pane);
  metadataFiles.value = [activeFileInfo.value];
  showCommentMsgbox.value = true;
};

const clickAddToCollection = (pane: Pane = 'left') => {
  const currentFileId = getFileIdByPane(pane);
  if (currentFileId <= 0) return;
  setActivePane(pane);
  collectionFileIds.value = [currentFileId];
  showAddToCollectionDialog.value = true;
};

async function handleCollectionsAdded({ fileIds, results, changedCollectionIds = [], failed = 0 }: { fileIds: number[]; results: any[]; changedCollectionIds?: number[]; failed?: number }) {
  const addedFileIds = new Set(results.flatMap(result => result?.addedFileIds || []).map(Number));
  const changedFileIds = changedCollectionIds.length > 0 ? new Set(fileIds.map(Number)) : addedFileIds;
  if (changedFileIds.size === 0) {
    if (failed > 0) toast.error(t('collection.add_failed_toast', { count: failed }));
    showAddToCollectionDialog.value = false;
    return;
  }
  const updatedIds = new Set<number>();
  for (const pane of allPanes) {
    const currentFileId = getFileIdByPane(pane);
    if (!changedFileIds.has(currentFileId) || updatedIds.has(currentFileId)) continue;
    updatedIds.add(currentFileId);
    const collectionVersion = Number(getFileInfoByPane(pane)?.collectionVersion || 0) + 1;
    const hasCollections = addedFileIds.has(currentFileId)
      || Boolean((await getFileCollections(currentFileId))?.length);
    applyFileMetaToPanes(currentFileId, { has_collections: hasCollections, collectionVersion });
    syncFileMetaToContent(currentFileId, { has_collections: hasCollections, collectionVersion });
  }
  void emit('collection-files-dropped', { fileIds: [...changedFileIds] });
  if (failed > 0) toast.error(t('collection.add_failed_toast', { count: failed }));
  showAddToCollectionDialog.value = false;
}

async function handleCollectionDeleted(collectionId: number) {
  // Deleting a collection may have removed the current file from its last
  // collection, so re-check membership for the active panes. The dialog stays
  // open (the delete action doesn't close it).
  void collectionId;
  const updatedIds = new Set<number>();
  for (const pane of allPanes) {
    const currentFileId = getFileIdByPane(pane);
    if (currentFileId <= 0 || updatedIds.has(currentFileId)) continue;
    updatedIds.add(currentFileId);
    const collectionVersion = Number(getFileInfoByPane(pane)?.collectionVersion || 0) + 1;
    const hasCollections = Boolean((await getFileCollections(currentFileId))?.length);
    applyFileMetaToPanes(currentFileId, { has_collections: hasCollections, collectionVersion });
    syncFileMetaToContent(currentFileId, { has_collections: hasCollections, collectionVersion });
  }
}

function onMetadataSaved(files: any[], changes: Record<string, string>) {
  for (const file of files) {
    applyFileMetaToPanes(file.id, changes);
    syncFileMetaToContent(file.id, changes);
  }
  showCommentMsgbox.value = false;
}

async function updateFileHasTags(fileStates: Array<{ file_id: number; has_tags: boolean }>) {
  await syncTagStates(fileStates);
  showTaggingDialog.value = false;
  void emit("tags-changed");
}

async function syncTagStates(fileStates: Array<{ file_id: number; has_tags: boolean }>) {
  if (!Array.isArray(fileStates) || fileStates.length === 0) {
    return;
  }

  for (const state of fileStates) {
    const taggedFileId = Number(state.file_id);
    if (taggedFileId <= 0) continue;
    const hasTags = Boolean(state.has_tags);
    const tags = hasTags ? ((await getTagsForFile(taggedFileId)) || []) : [];
    const changes = { has_tags: hasTags, tags };
    applyFileMetaToPanes(taggedFileId, changes);
    syncFileMetaToContent(taggedFileId, changes);
  }
}

const handleItemAction = async (payload: { action: string }) => {
  const pane = getActiveFilePane();

  switch (payload.action) {
    case 'copy':
      await copyActiveFiles(pane);
      break;
    case 'favorite':
      await toggleFavorite(pane);
      break;
    case 'rotate':
      await clickRotate(pane);
      break;
    case 'tag':
      clickTag(pane);
      break;
    case 'add-to-collection':
      clickAddToCollection(pane);
      break;
    case 'comment':
      openCommentEditor(pane);
      break;
    case 'rating-0':
    case 'rating-1':
    case 'rating-2':
    case 'rating-3':
    case 'rating-4':
    case 'rating-5':
      await setCurrentFileRating(Number(payload.action.split('-')[1]), pane);
      break;
    case 'culling-pick':
      await setCurrentFileCullingFlag(1, pane);
      break;
    case 'culling-reject':
      await setCurrentFileCullingFlag(2, pane);
      break;
    case 'culling-unreviewed':
      await setCurrentFileCullingFlag(0, pane);
      break;
    case 'culling-pick-toggle':
      await setCurrentFileCullingFlag(1, pane, false, true);
      break;
    case 'culling-reject-toggle':
      await setCurrentFileCullingFlag(2, pane, false, true);
      break;
    case 'zoom-in':
      clickZoomIn(pane);
      break;
    case 'zoom-out':
      clickZoomOut(pane);
      break;
    case 'zoom-actual':
      clickZoomActual(pane);
      break;
    case 'toggle-sync-viewport':
      toggleSyncViewport();
      break;
    default:
      break;
  }
};

</script>

<style scoped>
* {
  user-select: none;
}
</style>
