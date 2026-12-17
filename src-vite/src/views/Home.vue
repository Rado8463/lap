<template>
  
  <div class="w-screen h-screen flex flex-col overflow-hidden select-none bg-base-300 text-base-content/70">
    <transition name="fade">
      <div
        v-if="isSwitchingLibrary"
        class="absolute inset-0 z-60 bg-base-300/60 backdrop-blur-sm flex items-center justify-center"
      >
        <span class="loading loading-spinner loading-lg text-primary"></span>
      </div>
    </transition>

    <!-- Title Bar -->
    <TitleBar v-if="showDesktopTitleBar" titlebar="Lap" viewName="Home" :icon="iconLogo"/>

    <!-- Main Content -->
    <div class="flex-1 flex overflow-hidden">

      <!-- left pane -->
      <div
        v-if="!uiStore.isFullScreen"
        ref="leftPanelRootRef"
        tabindex="-1"
        :class="[
          'relative flex my-1 ml-1 z-10 select-none outline-none',
          !leftPanelLayoutExpanded && isMac ? 'mt-12 mb-8': '',
        ]"
        :style="{ width: leftPanelLayoutExpanded ? leftPanelWidth : '2.75rem' }"
        data-tauri-drag-region
        @focus="uiStore.setActivePane('left-sidebar')"
      >
          <div
            class="absolute inset-y-0 left-0 bg-base-200 rounded-box"
            :class="isDraggingSplitter ? '' : 'transition-[width] duration-200 ease-in-out'"
            :style="{ width: leftPanelVisualExpanded ? leftPanelWidth : '2.75rem' }"
          ></div>

          <!-- side bar -->
          <div 
            class="fixed top-14 min-w-11 z-10 flex flex-col items-center space-y-1" 
            :class="isMac ? 'bottom-10' : 'bottom-0'"
            data-tauri-drag-region
          >
            <div v-for="item in visibleButtons" :key="item.index">
              <TButton
                :buttonSize="'large'"
                compact
                :icon="item.icon"
                text=""
                :tooltip="(item as any).tooltip || item.text"
                tooltipPlacement="right"
                :selected="isSidebarSelected(item.index)"
                :disabled="item.disabled"
                @click="clickSidebar(item.index)"
              />
            </div>

            <div class="flex-1"></div>

            <TButton 
              class="mt-auto mb-[3px]"
              :class="showDebugBadge ? 'text-warning': ''"
              :buttonSize="'large'" 
              compact
              :icon="IconSettings" 
              text=""
              :tooltip="$t('sidebar.settings')"
              tooltipPlacement="right"
              @click="clickSettings"
            />
          </div>

          <!-- library title -->
          <div
            v-if="leftPanelMounted || databaseCorrupted"
            class="absolute top-0 left-[48px] right-0 z-10 h-10 flex items-center"
            data-tauri-drag-region
          >
            <ContextMenu :menuItems="getLibraryMenuItems">
              <template #trigger="{ toggle }">
                <button
                  class="p-2 flex items-center gap-1 border border-base-200 rounded-box text-base-content/70 hover:bg-base-100/30 hover:border-base-100/15 hover:text-base-content cursor-pointer transition-colors"
                  @click="toggle"
                >
                  <span class="overflow-hidden whitespace-pre text-ellipsis max-w-32">{{ currentLibrary?.name || 'Library' }}</span>
                  <IconArrowDown class="w-3 h-3 shrink-0 opacity-50" />
                </button>
              </template>
            </ContextMenu>
            <div class="flex-1"></div>
            <button
              v-if="updateAvailable || isInstallingUpdate || isUpdateReadyToRestart || isReleaseNoteVisible"
              class="badge badge-sm border-0 px-2 py-2 font-medium transition-colors shrink-0"
              :class="isUpdateActionEnabled ? 'badge-primary cursor-pointer' : 'badge-neutral/60 cursor-default'"
              :disabled="isInstallingUpdate"
              :title="updateButtonTooltip"
              @click="handleUpdateAction"
            >
              <span v-if="isInstallingUpdate" class="loading loading-spinner loading-xs"></span>
              <span>{{ updateButtonText }}</span>
            </button>
          </div>

          <!-- panel-->
          <div
            v-if="leftPanelMounted || libraryEmpty"
            class="absolute inset-y-0 left-11 pt-10 px-1 border-l border-base-content/5 flex flex-col overflow-hidden transition-[transform,opacity] duration-200 ease-in-out"
            :class="leftPanelVisualExpanded ? 'translate-x-0 opacity-100' : '-translate-x-full opacity-0 pointer-events-none'"
            :style="{ width: `calc(${Number(config.leftPanel.width || 260) / 16}rem - 2.75rem)` }"
          >

            <!-- Component panel (flex-1 to fill remaining space) -->
            <div
              class="min-h-0 flex-1 overflow-hidden"
              :class="libConfig.activePane === 'collection' ? 'sidebar-pane-inactive' : ''"
              :style="treePanelStyle"
              @mousedown.capture="activateMainPanel"
            >
              <component v-if="databaseCorrupted === false" ref="panelRef" 
                :key="libraryVersion"
                :is="activeSidebarButton.component"
                :titlebar="activeSidebarButton.text"
                v-bind="activeSidebarButton.props || {}"
              />
            </div>
            <div
              v-if="databaseCorrupted === false && showBottomCollectionTray && config.collectionTray.expanded"
              class="h-1 -mx-1 shrink-0 cursor-row-resize splitter-indicator splitter-horizontal"
              :class="{ 'splitter-dragging': isDraggingCollectionSplitter }"
              @mousedown="startDraggingCollectionSplitter"
            ></div>
            <CollectionTray
              v-if="databaseCorrupted === false && showBottomCollectionTray"
              :class="[
                'overflow-hidden -mx-1',
                isDraggingCollectionSplitter ? '' : 'transition-[height] duration-200 ease-out',
                config.collectionTray.expanded ? '' : 'h-10',
              ]"
              :style="collectionTrayStyle"
              :expanded="config.collectionTray.expanded"
              @toggle-expanded="toggleCollectionTray"
            />
          </div>
        </div>
      
      <!-- splitter -->
      <div v-if="!uiStore.isFullScreen"
        class="w-1 shrink-0"
        :class="{
          'cursor-col-resize splitter-indicator splitter-vertical': leftPanelLayoutExpanded,
          'splitter-dragging': leftPanelLayoutExpanded && isDraggingSplitter,
        }" 
        @mousedown="startDraggingSplitter"
        @mouseup="stopDraggingSplitter"
      ></div>
       
      <!-- content area -->
      <div 
        :class="[
          'flex-1 flex relative',
          showDesktopTitleBar ? 'rounded-tl-box' : '',
        ]"
      >
        <div v-if="databaseCorrupted" class="flex-1 flex flex-col items-center justify-center gap-3 p-8 text-center" role="alert">
          <h2 class="text-lg font-medium">{{ $t('library.database_corrupted') }}</h2>
          <p class="text-sm text-base-content/60">{{ $t('library.database_corrupted_hint') }}</p>
        </div>
        <Content v-else-if="databaseCorrupted === false" ref="contentRef" :key="libraryVersion" :titlebar="contentTitle" :libraryEmpty="libraryEmpty" @startup-ready="finishStartup" @show-in-album="(file: any) => void showFileInAlbum(file, true)"/>
      </div>
    </div>

    <!-- logo -->
    <div class="fixed bottom-2 left-6 text-[12px] text-base-content/30">
      <span>{{ appName }}</span>
    </div>

    <!-- Manage Libraries Dialog -->
    <ManageLibraries
      v-if="showManageLibraries"
      @ok="onManageLibrariesOk"
      @updated="onManageLibrariesUpdated"
      @cancel="showManageLibraries = false"
    />
  </div>

</template>

<script setup lang="ts">
import { defineAsyncComponent, ref, computed, onBeforeUnmount, onMounted, watch, nextTick } from 'vue';
import { useI18n } from 'vue-i18n';
import { emit, listen } from '@tauri-apps/api/event';
import { WebviewWindow } from '@tauri-apps/api/webviewWindow';
import { getName } from '@tauri-apps/api/app';
import { invoke } from '@tauri-apps/api/core';
import { applyAlbumAccess, recheckOfflineAlbums } from '@/common/albumRecovery';
import { config, libConfig } from '@/common/config';
import { useAppUpdater } from '@/common/updater';
import { useUIStore } from '@/stores/uiStore';
import { isWin, isMac, isLinux, SCALE_VALUES } from '@/common/utils';
import { matchesShortcut, ShortcutPlatform } from '@/common/shortcuts';
import { SIDEBAR, SETTINGS_TAB, SETTINGS_BASE_WIDTH, SETTINGS_BASE_HEIGHT, PANEL_ANIMATION_MS } from '@/common/constants';
import { selectFolder as apiSelectFolder, getAlbum, getAppConfig, getLibraryVisibleCounts, switchLibrary, cancelIndexing, cancelFaceIndex } from '@/common/api';

// vue components
import Library from '@/components/Library.vue';
import AlbumList from '@/components/AlbumList.vue';
import DiskTree from '@/components/DiskTree.vue';
const SmartAlbumList = defineAsyncComponent(() => import('@/components/SmartAlbumList.vue'));
const ImageSearch = defineAsyncComponent(() => import('@/components/ImageSearch.vue'));
const Tag = defineAsyncComponent(() => import('@/components/Tag.vue'));
const Calendar = defineAsyncComponent(() => import('@/components/Calendar.vue'));
const Location = defineAsyncComponent(() => import('@/components/Location.vue'));
const Person = defineAsyncComponent(() => import('@/components/Person.vue'));
const Camera = defineAsyncComponent(() => import('@/components/Camera.vue'));

import TitleBar from '@/components/TitleBar.vue';
import TButton from '@/components/TButton.vue';
import Content from '@/components/Content.vue';
import ContextMenu from '@/components/ContextMenu.vue';
import CollectionTray from '@/components/CollectionTray.vue';
const ManageLibraries = defineAsyncComponent(() => import('@/components/ManageLibraries.vue'));
import iconLogo from '@/assets/images/icon.png';

import {
  IconTag,
  IconLocation,
  IconPerson,
  IconCamera,
  IconSearch,
  IconSettings,
  IconDot,
  IconPhotoAll,
  IconArrowDown,
  IconCalendarDay,
  IconFolders,
  IconFolderExpanded,
  IconFolderCog
} from '@/common/icons';

const isSwitchingLibrary = ref(false);
const libraryVersion = ref(0);
const libraryEmpty = ref(false);
// Mount library components only after the startup corruption check has completed.
const databaseCorrupted = ref<boolean | null>(null);

const checkLibraryEmpty = async () => {
  // Guard the corruption probe so this function never rejects: it is called fire-and-forget from
  // onMounted / the albums-refreshed listener, and awaited before the switching lock is released
  // and before emit('library-switched'). An unhandled rejection there would stick the overlay or
  // skip the switch notification. On IPC failure, keep the previous (non-corrupt) behaviour.
  try {
    databaseCorrupted.value = await invoke<boolean>('is_database_corrupted');
  } catch {
    databaseCorrupted.value = false;
  }
  if (databaseCorrupted.value) {
    libraryEmpty.value = false;
    // Note: do NOT force showPanel here — it writes the persisted config.leftPanel.show and would
    // leave the panel expanded after switching back to a healthy library. The library menu is kept
    // reachable while corrupt via `v-if="leftPanelMounted || databaseCorrupted"` in the template.
    return;
  }
  try {
    const albums = await invoke<any[]>('get_all_albums', { refreshAccessibility: false });
    libraryEmpty.value = (albums?.length ?? 0) === 0;
    if (libraryEmpty.value) {
      config.main.sidebarIndex = SIDEBAR.ALBUM;
    }
  } catch {
    libraryEmpty.value = false;
  }
};

/// i18n
const { locale, messages, t } = useI18n();
const localeMsg = computed(() => messages.value[locale.value] as any);

const uiStore = useUIStore();

// Panel component ref
const panelRef = ref<any>(null);
const contentRef = ref<any>(null);
const leftPanelRootRef = ref<HTMLElement | null>(null);
const showPanel = computed({
  get: () => config.leftPanel.show,
  set: (value: boolean) => { config.leftPanel.show = value; },
});

const leftPanelMounted = ref(showPanel.value);
const leftPanelVisualExpanded = ref(showPanel.value);
const leftPanelLayoutExpanded = ref(showPanel.value);
let leftPanelAnimationTimer: ReturnType<typeof setTimeout> | null = null;
let leftPanelAnimationVersion = 0;

function clearLeftPanelAnimationTimer() {
  if (leftPanelAnimationTimer) {
    clearTimeout(leftPanelAnimationTimer);
    leftPanelAnimationTimer = null;
  }
}

async function commitLeftPanelLayout(expanded: boolean) {
  leftPanelLayoutExpanded.value = expanded;
  await nextTick();
  await contentRef.value?.refreshCenteredGridLayout?.();
}

watch(showPanel, async (expanded) => {
  clearLeftPanelAnimationTimer();
  const animationVersion = ++leftPanelAnimationVersion;

  if (expanded) {
    leftPanelMounted.value = true;
    await nextTick();
    if (animationVersion !== leftPanelAnimationVersion) return;
    leftPanelVisualExpanded.value = true;
    leftPanelAnimationTimer = setTimeout(() => {
      if (animationVersion !== leftPanelAnimationVersion) return;
      leftPanelAnimationTimer = null;
      void commitLeftPanelLayout(true);
    }, PANEL_ANIMATION_MS);
    return;
  }

  leftPanelVisualExpanded.value = false;
  leftPanelAnimationTimer = setTimeout(() => {
    if (animationVersion !== leftPanelAnimationVersion) return;
    leftPanelAnimationTimer = null;
    void commitLeftPanelLayout(false).then(() => {
      if (animationVersion !== leftPanelAnimationVersion) return;
      leftPanelMounted.value = false;
    });
  }, PANEL_ANIMATION_MS);
});

// Library state
interface Library {
  id: string;
  name: string;
  created_at: number;
  hidden: boolean;
}

interface AppConfig {
  current_library_id: string;
  libraries: Library[];
}

const appConfig = ref<AppConfig | null>(null);
const currentLibrary = computed(() => 
  appConfig.value?.libraries.find(l => l.id === appConfig.value?.current_library_id) || null
);

// Manage Libraries dialog state
const showManageLibraries = ref(false);
// With the title bar hidden (default) the window buttons live in the content toolbar. The title
// bar stays when there is no toolbar (empty library, damaged database).
// Text size of the left panel (folder trees, album list ...): the whole panel is zoomed.
const treePanelStyle = computed(() => {
  const pct = Number(config.settings.treeFontScale || 100);
  return pct !== 100 ? { zoom: String(pct / 100) } : {};
});
const titleBarHidden = computed(() => config.settings.titleBarHidden !== false);
const showDesktopTitleBar = computed(() => (isWin || isLinux) && (!titleBarHidden.value || libraryEmpty.value || databaseCorrupted.value !== false));

/// Splitter for resizing the left pane
const isDraggingSplitter = ref(false);
const isDraggingCollectionSplitter = ref(false);

const appName = ref('');
const showDebugBadge = import.meta.env.DEV;
let unlistenOpenPreferences: (() => void) | null = null;
let unlistenOpenAbout: (() => void) | null = null;
let unlistenAlbumsRefreshed: (() => void) | null = null;
let unlistenAddAlbumRequested: (() => void) | null = null;
let unlistenEditAlbumRequested: (() => void) | null = null;
// Native Edit menu "Select All" routes to the photo selection via the backend event.
let unlistenMenuSelectAll: (() => void) | null = null;
const shortcutPlatform: ShortcutPlatform = isMac ? 'mac' : (isLinux ? 'linux' : 'windows');
const {
  updateAvailable,
  isCheckingUpdate,
  isInstallingUpdate,
  isUpdateReadyToRestart,
  isReleaseNoteVisible,
  updateButtonTooltip,
  updateButtonText,
  isUpdateActionEnabled,
  checkForUpdates,
  handleUpdateAction,
} = useAppUpdater(localeMsg);

// buttons
const buttons = computed(() =>  [
  { index: SIDEBAR.LIBRARY, icon: IconPhotoAll, component: Library, text: localeMsg.value.sidebar.library, hidden: !config.settings.showLibrarySidebar },
  { index: SIDEBAR.ALBUM, icon: IconFolders, component: AlbumList, text: localeMsg.value.sidebar.album, props: { selectionSource: 'album' } },
  { index: SIDEBAR.SMART_ALBUM, icon: IconFolderCog, component: SmartAlbumList, text: localeMsg.value.album.smart_album_list, hidden: !config.settings.showSmartAlbumSidebar },
  { index: SIDEBAR.SEARCH, icon: IconSearch, component: ImageSearch, text: localeMsg.value.sidebar.search, hidden: !config.settings.aiSearchEnabled },
  { index: SIDEBAR.CALENDAR, icon: IconCalendarDay, component: Calendar, text: localeMsg.value.sidebar.calendar },
  { index: SIDEBAR.TAG, icon: IconTag, component: Tag, text: localeMsg.value.sidebar.tag },
  { index: SIDEBAR.PERSON, icon: IconPerson, component: Person, text: localeMsg.value.sidebar.people, hidden: !config.settings.face.enabled },
  { index: SIDEBAR.LOCATION, icon: IconLocation, component: Location, text: localeMsg.value.sidebar.location, hidden: !config.settings.showLocationSidebar },
  { index: SIDEBAR.CAMERA, icon: IconCamera, component: Camera, text: localeMsg.value.sidebar.camera, hidden: !config.settings.showCameraSidebar },
  { index: SIDEBAR.DISK, icon: IconFolderExpanded, component: DiskTree, text: localeMsg.value.sidebar.disk || 'Disk' },
]);

const isDiskTreeShown = computed(() =>
  !!config.main.diskTreeActive && config.main.sidebarIndex === SIDEBAR.ALBUM
);

const activeSidebarButton = computed(() =>
  (isDiskTreeShown.value && buttons.value.find(item => item.index === SIDEBAR.DISK))
  || buttons.value.find(item => item.index === config.main.sidebarIndex)
  || buttons.value.find(item => item.index === SIDEBAR.ALBUM)
);

// The content pane always follows the real sidebar source (the disk tree is a
// different left-panel view of the ALBUM source).
const contentTitle = computed(() =>
  (buttons.value.find(item => item.index === config.main.sidebarIndex) || buttons.value.find(item => item.index === SIDEBAR.ALBUM)).text
);

function isSidebarSelected(index: number) {
  if (index === SIDEBAR.DISK) return isDiskTreeShown.value;
  if (index === SIDEBAR.ALBUM) return config.main.sidebarIndex === index && !isDiskTreeShown.value;
  return config.main.sidebarIndex === index;
}

const leftPanelWidth = computed(() =>
  `${(Number(config.leftPanel.width || 260) / 16).toFixed(2)}rem`
);

const visibleButtons = computed(() =>
  buttons.value
    .map((item) => ({ ...item, disabled: libraryEmpty.value && item.index !== SIDEBAR.ALBUM && item.index !== SIDEBAR.DISK }))
    .filter(item => !item.hidden)
    .sort((a, b) => a.index - b.index)
);

watch(() => config.main.sidebarIndex, (index) => {
  if (index !== SIDEBAR.ALBUM) config.main.diskTreeActive = false;
});

// Library, Smart albums, Locations and Cameras are optional (Settings); a persisted selection
// of a hidden one falls back to Albums.
const isSidebarIndexHidden = (index: number) => (
  (index === SIDEBAR.LIBRARY && !config.settings.showLibrarySidebar)
  || (index === SIDEBAR.SMART_ALBUM && !config.settings.showSmartAlbumSidebar)
  || (index === SIDEBAR.LOCATION && !config.settings.showLocationSidebar)
  || (index === SIDEBAR.CAMERA && !config.settings.showCameraSidebar)
  || (index === SIDEBAR.SEARCH && !config.settings.aiSearchEnabled)
);
watch(
  [() => config.main.sidebarIndex, () => config.settings.showLibrarySidebar, () => config.settings.showSmartAlbumSidebar,
    () => config.settings.showLocationSidebar, () => config.settings.showCameraSidebar, () => config.settings.aiSearchEnabled],
  () => {
    if (isSidebarIndexHidden(config.main.sidebarIndex)) config.main.sidebarIndex = SIDEBAR.ALBUM;
  },
  { immediate: true },
);

watch(() => config.settings.face.enabled, (enabled) => {
  if (!enabled && config.main.sidebarIndex === SIDEBAR.PERSON) {
    config.main.sidebarIndex = SIDEBAR.ALBUM;
  }
});

watch(() => config.libraryChangedVersion, async () => {
  appConfig.value = await getAppConfig();
});

const libraryFileCounts = ref<Record<string, number | null>>({});
let libraryCountsRefreshing = false;
function getLibraryMenuItems() {
  if (!libraryCountsRefreshing) {
    libraryCountsRefreshing = true;
    void Promise.all((appConfig.value?.libraries || []).filter(lib => !lib.hidden).map(async lib => {
      const counts = await getLibraryVisibleCounts(lib.id);
      libraryFileCounts.value[lib.id] = counts?.all ?? null;
    })).finally(() => { libraryCountsRefreshing = false; });
  }
  return libraryMenuItems.value;
}

const libraryMenuItems = computed(() => {
  const items: any[] = [];
  
  // Add all libraries for switching
  if (appConfig.value?.libraries) {
    for (const lib of appConfig.value.libraries) {
      if (lib.hidden) continue; // Skip hidden libraries
      const isSelected = lib.id === appConfig.value.current_library_id;
      items.push({
        label: lib.name,
        // ContextMenu snapshots items on open; a getter keeps its badge reactive.
        get count() {
          const count = libraryFileCounts.value[lib.id];
          return count === 0 ? undefined : count === null ? '—' : count?.toLocaleString(locale.value) ?? '…';
        },
        icon: isSelected ? IconDot : null,
        action: () => {
          if (!isSelected) {
            doSwitchLibrary(lib.id);
          }
        }
      });
    }
  }
  items.push({
    label: "-",
    action: () => {}
  });
  items.push({
    label: localeMsg.value.menu.library.manage,
    // icon: IconEdit,
    action: () => {
      showManageLibraries.value = true;
    }
  });
  return items;
});

let startupFinished = false;
function handleAccessRecovery() {
  if (isSwitchingLibrary.value || databaseCorrupted.value !== false) return;
  void recheckOfflineAlbums();
}

// Tell the backend which optional heavy features are on (it defaults to off).
function pushFeatureFlags() {
  return invoke('set_feature_flags', {
    aiSearch: config.settings.aiSearchEnabled === true,
    motionPhoto: config.settings.detectMotionPhotos === true,
  }).catch(console.error);
}
watch([() => config.settings.aiSearchEnabled, () => config.settings.detectMotionPhotos], () => { void pushFeatureFlags(); });

function pushSyncLogging() {
  return invoke('set_sync_logging', { enabled: config.settings.syncLog !== false }).catch(console.error);
}
watch(() => config.settings.syncLog, () => { void pushSyncLogging(); });

function pushJpegRam() {
  return invoke('set_jpeg_ram', {
    enabled: config.settings.jpegRam !== false,
    maxMp: Number(config.settings.jpegRamMaxMp) || 0,
    budgetMb: Number(config.settings.jpegRamBudgetMb) || 0,
  }).catch(console.error);
}
watch([() => config.settings.jpegRam, () => config.settings.jpegRamMaxMp, () => config.settings.jpegRamBudgetMb], () => { void pushJpegRam(); });

function pushTestFlags() {
  const on = (v) => v !== false;
  return invoke('set_test_flags', {
    mtResize: on(config.settings.testMtResize),
    cropInResizer: on(config.settings.testCropInResizer),
    parSharpen: on(config.settings.testParSharpen),
    halfCopy: on(config.settings.testHalfCopy),
    ramWait: on(config.settings.testRamWait),
    parFit: on(config.settings.testParFit),
  }).catch(console.error);
}
watch(
  [
    () => config.settings.testMtResize,
    () => config.settings.testCropInResizer,
    () => config.settings.testParSharpen,
    () => config.settings.testHalfCopy,
    () => config.settings.testRamWait,
    () => config.settings.testParFit,
  ],
  () => { void pushTestFlags(); },
);

async function finishStartup() {
  if (startupFinished) return;
  startupFinished = true;
  uiStore.startupReady = true;
  performance.mark('startup-first-content-ready');
  await pushFeatureFlags();
  await pushSyncLogging();
  await pushJpegRam();
  await pushTestFlags();
  void invoke('finish_startup', { model: config.settings.imageSearch.model || 0 }).catch(console.error);
  if (config.settings.autoCheckUpdates !== false) void checkForUpdates(false);
}
watch(databaseCorrupted, corrupted => {
  if (corrupted) void nextTick(() => requestAnimationFrame(() => requestAnimationFrame(() => finishStartup())));
});

onMounted(async () => {
  window.addEventListener('keydown', handleHomeKeyDown);
  unlistenOpenPreferences = await listen('app-open-preferences', () => {
    void clickSettings();
  });
  unlistenOpenAbout = await listen('app-open-about', () => {
    void clickSettings(SETTINGS_TAB.ABOUT);
  });
  unlistenMenuSelectAll = await listen('menu-select-all', () => {
    contentRef.value?.selectAll?.();
  });

  appConfig.value = await getAppConfig();

  void checkLibraryEmpty();

  unlistenAddAlbumRequested = await listen('add-album-requested', async () => {
    if (config.main.sidebarIndex !== SIDEBAR.ALBUM) config.main.sidebarIndex = SIDEBAR.ALBUM;
    await nextTick();
    (panelRef.value as any)?.clickNewAlbum?.();
  });

  unlistenEditAlbumRequested = await listen('edit-album-requested', async (event: any) => {
    const albumId = Number(event.payload?.albumId || 0);
    if (albumId <= 0) return;
    if (config.main.sidebarIndex !== SIDEBAR.ALBUM) config.main.sidebarIndex = SIDEBAR.ALBUM;
    showPanel.value = true;
    await nextTick();
    (panelRef.value as any)?.openAlbumEdit?.(albumId);
  });

  unlistenAlbumsRefreshed = await listen('albums-refreshed', async (event: any) => {
    const libraryId = event.payload?.libraryId || libConfig._libraryId;
    if (libraryId !== libConfig._libraryId) return;
    for (const album of event.payload?.albums || []) {
      if (typeof album.is_accessible === 'boolean') {
        await applyAlbumAccess(album, album.is_accessible, libraryId);
      }
    }
    void checkLibraryEmpty();
  });
  window.addEventListener('focus', handleAccessRecovery);

  try {
    const name = await getName();
    if (name) appName.value = name;
  } catch (e) {
    console.error('Failed to get app name:', e);
  }

});

onBeforeUnmount(() => {
  window.removeEventListener('focus', handleAccessRecovery);
  clearLeftPanelAnimationTimer();
  window.removeEventListener('keydown', handleHomeKeyDown);
  document.removeEventListener('mousemove', handleCollectionMouseMove);
  document.removeEventListener('mouseup', stopDraggingCollectionSplitter);
  unlistenOpenPreferences?.();
  unlistenOpenPreferences = null;
  unlistenMenuSelectAll?.();
  unlistenMenuSelectAll = null;
  unlistenOpenAbout?.();
  unlistenOpenAbout = null;
  unlistenAlbumsRefreshed?.();
  unlistenAlbumsRefreshed = null;
  unlistenAddAlbumRequested?.();
  unlistenAddAlbumRequested = null;
  unlistenEditAlbumRequested?.();
  unlistenEditAlbumRequested = null;
});

// ---- Folder / album history (Back / Forward between recently shown locations) ----------
type FolderLocation = { albumId: number; path: string; selected: boolean; fileId?: number };
const LOCATION_HISTORY_MAX = 100;
const locationHistory: FolderLocation[] = [];
let locationIndex = -1;
let restoringLocation = false;
const locationKey = (l: FolderLocation) => `${l.albumId}|${l.selected ? 1 : 0}|${l.path.replace(/[\\/]+$/, '').replace(/\\/g, '/').toLowerCase()}`;

watch(
  () => [libConfig.album.id, libConfig.album.folderPath, libConfig.album.selected],
  () => {
    if (restoringLocation) return;
    const albumId = Number(libConfig.album.id || 0);
    if (albumId <= 0) return;
    rememberFocusedFileInHistory();
    const location: FolderLocation = {
      albumId,
      path: String(libConfig.album.folderPath || ''),
      selected: !!libConfig.album.selected,
    };
    if (locationIndex >= 0 && locationKey(locationHistory[locationIndex]) === locationKey(location)) return;
    locationHistory.splice(locationIndex + 1);
    locationHistory.push(location);
    if (locationHistory.length > LOCATION_HISTORY_MAX) locationHistory.shift();
    locationIndex = locationHistory.length - 1;
  },
  { immediate: true },
);

function rememberFocusedFileInHistory() {
  const current = locationHistory[locationIndex];
  if (!current) return;
  const fileId = Number(contentRef.value?.getFocusedFileId?.() || 0);
  if (fileId > 0) current.fileId = fileId;
}

async function stepLocationHistory(delta: number) {
  if (config.main.sidebarIndex !== SIDEBAR.ALBUM && config.main.sidebarIndex !== SIDEBAR.DISK) return;
  const target = locationHistory[locationIndex + delta];
  if (!target || restoringLocation) return;
  rememberFocusedFileInHistory();
  locationIndex += delta;
  restoringLocation = true;
  try {
    contentRef.value?.requestFocusFile?.(Number(target.fileId || 0));
    libConfig.album.id = target.albumId;
    libConfig.album.folderPath = target.path;
    libConfig.album.selected = target.selected;
    if (!target.selected) libConfig.album.folderId = null;
    libConfig.activePane = 'main';
    libConfig.album.activateTick = Number(libConfig.album.activateTick || 0) + 1;
    uiStore.requestCountUpdate(target.selected
      ? { source: 'album', id: target.albumId }
      : { source: 'album-folder', path: target.path });
    if (!target.selected) {
      const result = await apiSelectFolder(target.albumId, target.path);
      if (result) {
        libConfig.album.folderId = result.id;
        libConfig.album.folderPath = result.path;
      }
    }
  } finally {
    await nextTick();
    restoringLocation = false;
  }
}

function handleHomeKeyDown(event: KeyboardEvent) {
  const target = event.target as HTMLElement | null;
  if (target?.tagName === 'INPUT' || target?.tagName === 'TEXTAREA' || target?.isContentEditable) {
    return;
  }

  if (event.key === 'Tab' && uiStore.inputStack.length === 0) {
    event.preventDefault();
    event.stopPropagation();
    if (uiStore.activePane === 'left-sidebar' || !leftPanelRootRef.value) {
      contentRef.value?.focusContent?.();
    } else {
      uiStore.setActivePane('left-sidebar');
      const albumListRoot = leftPanelRootRef.value.querySelector<HTMLElement>('[data-album-list-root="true"]');
      const folderTreeRoot = albumListRoot?.querySelector<HTMLElement>(
        '[data-selected-album-folder="true"] [data-folder-tree-root="true"]',
      );
      (folderTreeRoot || albumListRoot || leftPanelRootRef.value).focus({ preventScroll: true });
    }
    return;
  }

  const folderDelta = matchesShortcut('nav.prevFolder', event, shortcutPlatform) ? -1
    : matchesShortcut('nav.nextFolder', event, shortcutPlatform) ? 1 : 0;
  if (folderDelta !== 0) {
    event.preventDefault();
    event.stopPropagation();
    if (uiStore.inputStack.length === 0 && !libraryEmpty.value && !databaseCorrupted.value) {
      void stepLocationHistory(folderDelta);
    }
    return;
  }

  const tabKey = matchesShortcut('nav.library', event, shortcutPlatform) ? SIDEBAR.LIBRARY
    : matchesShortcut('nav.albums', event, shortcutPlatform) ? SIDEBAR.ALBUM : -1;
  if (tabKey >= 0 && uiStore.inputStack.length === 0 && !(contentRef.value as any)?.isQuickViewOpen?.()) {
    event.preventDefault();
    event.stopPropagation();
    selectSidebarTabByKey(tabKey);
    return;
  }

  if (matchesShortcut('app.search', event, shortcutPlatform)) {
    event.preventDefault();
    event.stopPropagation();
    if (!libraryEmpty.value && !databaseCorrupted.value) {
      if (config.main.sidebarIndex === SIDEBAR.SEARCH && showPanel.value) {
        nextTick(() => (panelRef.value as any)?.focusSearchInput?.());
      } else {
        config.main.sidebarIndex = SIDEBAR.SEARCH;
        showPanel.value = true;
      }
    }
    return;
  }

  if (!matchesShortcut('app.sidebar.toggle', event, shortcutPlatform)) {
    return;
  }

  event.preventDefault();
  event.stopPropagation();
  showPanel.value = !showPanel.value;
}

const doSwitchLibrary = async (libraryId: string) => {
  try {
    isSwitchingLibrary.value = true;
    databaseCorrupted.value = null;

    // Save current library state before switching (preserves the indexing queue)
    await libConfig.save();

    // Prevent auto-save during shutdown of the current library's background work.
    libConfig._initialized = false;

    // Cancel any running indexing before switching
    if (libConfig.index.status > 0 && libConfig.index.albumQueue.length > 0) {
      const queueCopy = [...libConfig.index.albumQueue];
      for (const albumId of queueCopy) {
        await cancelIndexing(albumId);
      }
    }
    
    // Cancel face indexing if running
    await cancelFaceIndex();
    
    await switchLibrary(libraryId);

    // Reload library state in-place (no page reload)
    await libConfig.reload();
    appConfig.value = await getAppConfig();
    libraryVersion.value++;
    // Settle the corruption/empty state before notifying, so `library-switched` listeners see a
    // resolved databaseCorrupted (matches onManageLibrariesOk's ordering).
    await checkLibraryEmpty();
    await emit('library-switched');
  } catch (error) {
    libConfig._initialized = true;
    console.error('Failed to switch library:', error);
    // Still settle state after a failed switch so the UI reflects the current library.
    await checkLibraryEmpty();
  } finally {
    isSwitchingLibrary.value = false;
  }
};

const onManageLibrariesOk = async () => {
  const oldLibId = appConfig.value?.current_library_id;
  appConfig.value = await getAppConfig();
  showManageLibraries.value = false;

  if (oldLibId && appConfig.value?.current_library_id !== oldLibId) {
    isSwitchingLibrary.value = true;
    databaseCorrupted.value = null;
    try {
      // The backend has already switched; reload in-place.
      await libConfig.reload();
      libraryVersion.value++;
      await checkLibraryEmpty();
      await emit('library-switched');
    } finally {
      isSwitchingLibrary.value = false;
    }
  }
};

const onManageLibrariesUpdated = async () => {
  appConfig.value = await getAppConfig();
};

// click sidebar
function clickSidebar(index: number) {
  // While the library is corrupt the panel <component> is unmounted; ignore navigation so we don't
  // silently mutate the persisted sidebarIndex and dead-end in a blank pane.
  if (databaseCorrupted.value) return;
  activateMainPanel();
  if (libraryEmpty.value && index !== SIDEBAR.ALBUM && index !== SIDEBAR.DISK) return;
  if (index === SIDEBAR.DISK) {
    // Disk tree is a different left-panel view of the ALBUM source.
    if (isDiskTreeShown.value) {
      showPanel.value = !showPanel.value;
    } else {
      showPanel.value = true;
      config.main.diskTreeActive = true;
      config.main.sidebarIndex = SIDEBAR.ALBUM;
    }
    return;
  }
  if (index === SIDEBAR.ALBUM && isDiskTreeShown.value) {
    // Back from the disk tree to the album list.
    showPanel.value = true;
    config.main.diskTreeActive = false;
    return;
  }
  config.main.diskTreeActive = false;
  if (config.main.sidebarIndex === index) {
    showPanel.value = !showPanel.value;
  } else if (linkTabs.includes(index) && linkTabs.includes(config.main.sidebarIndex)) {
    void (async () => {
      if (await switchLibraryAlbumTab(index)) return;
      showPanel.value = true;
      config.main.sidebarIndex = index;
    })();
  } else {
    showPanel.value = true;
    config.main.sidebarIndex = index;
  }
}

function activateMainPanel() {
  libConfig.activePane = 'main';
}

// ---- Library <-> Albums -----------------------------------------------------------------------
// Switching from Library to Albums opens the album (and folder) of the photo selected in Library and selects it
// there; switching back selects the photo from Albums in the Library item, if it is in it. Only when another photo
// was selected since the tab was entered, so a plain switch there and back returns to the previous place.
// Setting grid.libraryAlbumLink: 'select' (default) | 'album' (only open the album) | 'off'.
const linkTabs = [SIDEBAR.LIBRARY, SIDEBAR.ALBUM] as number[];
let tabEntryFileId: number | null = null;   // focused file once the entered tab had loaded; null = not known yet
let tabEntryTimer: any = null;
function captureTabEntryFile() {
  if (tabEntryTimer) clearInterval(tabEntryTimer);
  tabEntryFileId = null;
  const started = Date.now();
  tabEntryTimer = setInterval(() => {
    const content = contentRef.value as any;
    if (content?.isViewSettled?.()) {
      tabEntryFileId = Number(content.getFocusedFileId?.() || 0);
    } else if (Date.now() - started < 15000) {
      return;
    }
    clearInterval(tabEntryTimer);
    tabEntryTimer = null;
  }, 250);
}
watch(() => [config.main.sidebarIndex, config.main.diskTreeActive, libConfig.activePane], () => captureTabEntryFile(), { immediate: true });

function libraryAlbumLinkMode(): 'select' | 'album' | 'off' {
  const mode = (config.settings.grid as any)?.libraryAlbumLink;
  return mode === 'album' || mode === 'off' ? mode : 'select';
}

const normPath = (p: string) => p.replace(/\\/g, '/').replace(/\/+$/, '').toLowerCase();

// Opens the album and folder of a file in Albums; `select`: the file is selected there (centered).
async function showFileInAlbum(file: any, select: boolean) {
  const albumId = Number(file?.album_id || 0);
  const filePath = String(file?.file_path || '');
  if (albumId <= 0 || !filePath || databaseCorrupted.value) return false;
  const album = await getAlbum(albumId);
  if (!album?.path) return false;
  const cut = Math.max(filePath.lastIndexOf('\\'), filePath.lastIndexOf('/'));
  const folderPath = cut > 0 ? filePath.slice(0, cut) : '';
  const isRoot = !folderPath || normPath(folderPath) === normPath(String(album.path));
  // The folder record first, so the view changes only once (album, folder and its id together).
  // A photo of the root folder opens that folder (only its own photos), not the album node, which also lists the
  // photos of all subfolders; the album node is the fallback when the root folder has no record.
  let shownPath = isRoot ? String(album.path) : folderPath;
  const result = await apiSelectFolder(albumId, shownPath);
  const folderId: number | null = result?.id ?? (Number(file.folder_id || 0) || null);
  if (result?.path) shownPath = result.path;
  const albumNode = isRoot && folderId === null;
  if (select) {
    contentRef.value?.requestFocusFile?.(Number(file.id || 0), { missingMessage: t('tooltip.show_in_album_hidden') });
  }
  libConfig.activePane = 'main';
  config.main.diskTreeActive = false;
  showPanel.value = true;
  config.main.sidebarIndex = SIDEBAR.ALBUM;
  libConfig.album.id = albumId;
  libConfig.album.folderPath = shownPath;
  libConfig.album.selected = albumNode;
  libConfig.album.folderId = folderId;
  libConfig.album.activateTick = Number(libConfig.album.activateTick || 0) + 1;
  uiStore.requestCountUpdate(albumNode
    ? { source: 'album', id: albumId }
    : { source: 'album-folder', path: shownPath });
  return true;
}

// Switch between the Library and Albums tabs (sidebar click, Q / A), taking the selected photo along.
async function switchLibraryAlbumTab(index: number) {
  const from = config.main.sidebarIndex;
  const mode = libraryAlbumLinkMode();
  const content = contentRef.value as any;
  const focused = content?.getFocusedFile?.();
  const changed = !!focused && tabEntryFileId !== null && focused.id !== tabEntryFileId;
  const plainView = libConfig.activePane !== 'collection' && !config.main.diskTreeActive;
  if (mode !== 'off' && changed && plainView && from === SIDEBAR.LIBRARY && index === SIDEBAR.ALBUM) {
    if (await showFileInAlbum(focused, mode === 'select')) return true;
  }
  if (mode === 'select' && changed && plainView && from === SIDEBAR.ALBUM && index === SIDEBAR.LIBRARY) {
    content?.requestFocusFile?.(focused.id);   // silently keeps the Library selection if the photo is not there
  }
  return false;
}

// Q / A: Library / Albums (pen friendly). Shows the panel of the tab like a click on it.
function selectSidebarTabByKey(index: number) {
  if (databaseCorrupted.value || libraryEmpty.value) return;
  if (index === SIDEBAR.LIBRARY && !config.settings.showLibrarySidebar) return;
  if (config.main.sidebarIndex === index && !(index === SIDEBAR.ALBUM && config.main.diskTreeActive)) return;
  activateMainPanel();
  void (async () => {
    if (await switchLibraryAlbumTab(index)) return;
    config.main.diskTreeActive = false;
    showPanel.value = true;
    config.main.sidebarIndex = index;
  })();
}

// Dragging the splitter
function startDraggingSplitter(event: MouseEvent) {
  if(!leftPanelLayoutExpanded.value) return; // no expanded left pane

  isDraggingSplitter.value = true;
  document.addEventListener('mousemove', handleMouseMove);
  document.addEventListener('mouseup', stopDraggingSplitter);
}

// Stop dragging the splitter
function stopDraggingSplitter(event: MouseEvent) {
  isDraggingSplitter.value = false;
  document.removeEventListener('mousemove', handleMouseMove);
  document.removeEventListener('mouseup', stopDraggingSplitter);
}

// Handle mouse move event
function handleMouseMove(event: MouseEvent) {
  if (isDraggingSplitter.value) {
    const pointerX = event.clientX;
    const maxLeftPaneWidth = window.innerWidth / 2;
    const scale = Number(config.settings.scale || 1);
    config.leftPanel.width = Math.round(Math.max(160, Math.min(pointerX, maxLeftPaneWidth)) / scale) - 5;
  }
}

const collectionTrayStyle = computed(() => {
  if (!config.collectionTray.expanded) return {};
  return { height: `${config.collectionTray.height}px` };
});

const showBottomCollectionTray = computed(() =>
  showPanel.value &&
  !libraryEmpty.value
);

function toggleCollectionTray() {
  config.collectionTray.expanded = !config.collectionTray.expanded;
}

function startDraggingCollectionSplitter(event: MouseEvent) {
  if (!config.collectionTray.expanded) return;
  event.preventDefault();
  isDraggingCollectionSplitter.value = true;
  document.addEventListener('mousemove', handleCollectionMouseMove);
  document.addEventListener('mouseup', stopDraggingCollectionSplitter);
}

function stopDraggingCollectionSplitter() {
  isDraggingCollectionSplitter.value = false;
  document.removeEventListener('mousemove', handleCollectionMouseMove);
  document.removeEventListener('mouseup', stopDraggingCollectionSplitter);
}

function handleCollectionMouseMove(event: MouseEvent) {
  if (!isDraggingCollectionSplitter.value || !leftPanelRootRef.value) return;
  const rect = leftPanelRootRef.value.getBoundingClientRect();
  const headerHeight = 52;
  const minMainPanelHeight = 160;
  const minTrayHeight = 120;
  const maxTrayHeight = Math.max(minTrayHeight, rect.height - headerHeight - minMainPanelHeight);
  const nextHeight = rect.bottom - event.clientY - 2;
  config.collectionTray.height = Math.max(minTrayHeight, Math.min(nextHeight, maxTrayHeight));
}

/// click settings icon
async function clickSettings(tabIndex?: number) {
  if (typeof tabIndex === 'number') {
    config.settings.tabIndex = tabIndex;
    await emit('settings-settingsTabIndex-changed', tabIndex);
  }

  // Reuse an existing settings window if it can be shown; otherwise destroy it
  // and create a fresh one. Re-showing a closed transparent window can fail
  // silently on Windows, so never swallow the failure.
  let settingsWindow: WebviewWindow | null = null;
  try {
    settingsWindow = await WebviewWindow.getByLabel('settings');
  } catch (error) {
    console.error('Failed to look up settings window:', error);
  }

  if (settingsWindow) {
    try {
      if (isWin && await settingsWindow.isMinimized()) {
        await settingsWindow.unminimize();
      }
      await settingsWindow.show();
      if (isWin) {
        await settingsWindow.setFocus();
      }
      return;
    } catch (error) {
      console.error('Failed to show existing settings window, recreating:', error);
      try {
        await settingsWindow.destroy();
      } catch (destroyError) {
        console.error('Failed to destroy stale settings window:', destroyError);
      }
    }
  }

  const options: any = {
    url: '/settings',
    title: 'Settings',
    width: Math.round(SETTINGS_BASE_WIDTH * getSettingsWindowScale()),
    height: Math.round(SETTINGS_BASE_HEIGHT * getSettingsWindowScale()),
    minWidth: Math.round(SETTINGS_BASE_WIDTH * getSettingsWindowScale()),
    minHeight: Math.round(SETTINGS_BASE_HEIGHT * getSettingsWindowScale()),
    resizable: true,
    maximizable: false,
    visible: false, // Start hidden, will show after mount
    transparent: true, // Prevent white flash on show (Tauri 2.x workaround)
    decorations: isMac, // true for macOS, false for Windows
    ...(isMac && {
      titleBarStyle: 'Overlay',
      hiddenTitle: true,
      minimizable: false,
    }),
  };

  // create a new settings window
  const newSettingsWindow = new WebviewWindow('settings', options);
  
  newSettingsWindow.once('tauri://created', () => {
    console.log('settings window created');
  });
}

function getSettingsWindowScale() {
  return SCALE_VALUES.find((item) => item === Number(config.settings.scale)) ?? 1;
}

</script>
