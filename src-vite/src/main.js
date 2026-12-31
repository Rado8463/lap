import { createApp, watch } from 'vue'
import { i18n, initializeLanguage, resolveSystemLanguage } from '@/common/i18n'
import { locale as getSystemLanguage } from '@tauri-apps/plugin-os'
import { createPinia } from 'pinia'
import piniaPersistedState from 'pinia-plugin-persistedstate'
import { emit, listen } from '@tauri-apps/api/event'
import { invoke } from '@tauri-apps/api/core'
import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow'
import { message } from '@tauri-apps/plugin-dialog'
import { initializeOriginalMedia } from '@/common/utils'
import { standaloneViewer, standaloneLaunchFile, standaloneStartGrid, standaloneArchive, standaloneMark, standaloneProcess, standaloneStart, parseStandaloneSettings, snapshotStandaloneSettings, watchStandaloneSettings } from '@/common/standalone'
import { preloadLaunchFile } from '@/common/standalonePreload'
import { setShortcutOverrides } from '@/common/shortcuts'
import { SETTINGS_TAB } from '@/common/constants'
import { setUpscaleLevel, resetUpscaleLevels, migrateUpscaledToPhotos } from '@/common/upscaleBadges'
import { getSystemRegionLocale } from '@/common/api'
import 'cally'
import router from '@/common/router'
import App from '@/App.vue'
import { normalizeStatusBarFields } from '@/common/statusBarFields'
import { useConfigStore } from '@/stores/configStore'
import { libConfig } from '@/common/config'
import '@/assets/app.css'

performance.mark('startup-frontend-started')

// Create the app instance
const app = createApp(App)

// Create Pinia store and use the persisted state plugin
const pinia = createPinia()
pinia.use(piniaPersistedState)
app.use(pinia) // Use Pinia
const config = useConfigStore() // Use the config store
const currentWindowLabel = getCurrentWebviewWindow().label
// Lap started with an image path (Explorer "Open with"): the 'main' window only hosts the viewer.
// The independent startup requests are sent together (they used to run one after another):
// original media server address, system regional format, system language, standalone launch file.
const originalMediaReady = initializeOriginalMedia().then(() => true, error => {
  console.error(error)
  return false
})
const regionLocaleReady = getSystemRegionLocale().then((loc) => config.setSystemLocale(loc)).catch(() => {})
const systemLanguageReady = config.settings.languageInitialized
  ? Promise.resolve(null)
  : getSystemLanguage().catch(() => null)
// One request for both: the opened file and the saved Standalone settings (read from disk by Rust at startup).
const standaloneBoot = currentWindowLabel === 'main' ? await invoke('standalone_boot').catch(() => null) : null
standaloneViewer.value = !!standaloneBoot
const setLaunchFile = (boot) => {
  standaloneLaunchFile.value = boot?.file || ''
  standaloneStartGrid.value = !!boot?.grid
  standaloneArchive.value = boot?.archive || ''
}
setLaunchFile(standaloneBoot)
standaloneMark('frontend started')
// The code of the viewer and the library state load next to the rest of the start (they used to be asked for only
// after the app was mounted).
const standaloneCode = standaloneViewer.value
  ? import('@/views/ImageViewer.vue').then(() => standaloneMark('viewer code loaded')).catch(() => {})
  : null
if (standaloneViewer.value) standaloneStart.library = libConfig.init().then(() => standaloneMark('library state ready'))
const isMainWindow = currentWindowLabel === 'main' && !standaloneViewer.value
const isSettingsWindow = currentWindowLabel === 'settings'
standaloneProcess.value = standaloneViewer.value
if (isSettingsWindow) {
  // The Settings window of the standalone viewer shows only the sections that make sense there (Image View, Upscaling, Shortcuts).
  standaloneProcess.value = !!(await invoke('get_standalone_launch').catch(() => null))
  if (standaloneProcess.value && config.settings.tabIndex !== SETTINGS_TAB.IMAGE_VIEW && config.settings.tabIndex !== SETTINGS_TAB.UPSCALER && config.settings.tabIndex !== SETTINGS_TAB.SHORTCUTS) {
    config.settings.tabIndex = SETTINGS_TAB.IMAGE_VIEW
  }
}
let settingsSyncRequest = 0

listen('status-bar-fields-changed', ({ payload }) => {
  const fields = normalizeStatusBarFields(payload)
  if (JSON.stringify(config.settings.statusBarFields) !== JSON.stringify(fields)) {
    config.settings.statusBarFields = fields
  }
})

listen('montage-config-changed', (event) => {
  // Keep other windows current so their later writes preserve collage preferences.
  if (currentWindowLabel !== 'montage') {
    Object.assign(config.montage, event.payload)
  }
})

listen('upscale-studio-config-changed', (event) => {
  // Keep other windows current so their later writes preserve the settings of the Upscale studio.
  if (currentWindowLabel !== 'upscale-studio') {
    Object.assign(config.upscaleStudio, event.payload)
  }
})

listen('image-editor-config-changed', (event) => {
  // Keep other windows current so their later writes preserve editor preferences.
  if (currentWindowLabel !== 'imageeditor') {
    Object.assign(config.imageEditor, event.payload)
  }
})

listen('dedup-config-changed', (event) => {
  // Keep other windows current so their later writes preserve dedup keep rules.
  if (currentWindowLabel !== 'main') {
    Object.assign(config.dedup, event.payload)
  }
})

listen('af-area-display-changed', (event) => {
  // All open windows keep the same preference so later store writes preserve it.
  if (typeof event.payload === 'boolean' && config.mediaViewer.showAfAreas !== event.payload) {
    config.mediaViewer.showAfAreas = event.payload
  }
})

// Tile and Masonry styles were removed: fall back to Justified.
if (config.settings.grid.style === 1 || config.settings.grid.style === 3) config.settings.grid.style = 2

// The AI based Subjects list was removed from the Library sidebar: never start on it.
try {
  if (libConfig.library.item === 'subjects') libConfig.library.item = 'all-files'
} catch {}

// AI search, similar photos and face recognition are not offered in this build: keep them off,
// so the models are never loaded and no embeddings are built.
config.settings.aiSearchEnabled = false
config.settings.face.enabled = false
// Standalone viewer look, set before the first render: the window is shown full screen and must never flash the
// default (dark blue) page or theme while the viewer is starting. (ImageViewer sets the same values again.)
if (standaloneViewer.value) {
  document.documentElement.style.backgroundColor = '#000000'
  config.setAppearance(1)
  config.setDarkTheme(8)
  config.setViewBackground(1)
  config.settings.accentColor = '#af854b'
}
// Standalone viewer: it starts from a throw-away config on every launch, so its preferred defaults are set here
// (changes made in its Settings last only until it is closed): click to zoom on with a 30 ms double-click wait,
// moving a zoomed photo past the screen edges in free mode.
if (standaloneViewer.value && config.settings.clickToZoomStandaloneInit !== true) {
  config.settings.clickToZoom = true
  config.settings.clickToZoomDelayMs = 30
  config.settings.panBeyondEdges = 2
  config.settings.flickStrengthPct = 40   // flick: starts fast (like 75 %) but coasts a short way (like 40 %)
  config.settings.flickSpeedPct = 125
  config.settings.hybridTileHoverMs = 500       // prepare the region under a resting cursor after 0.5 s
  config.settings.hybridTileHoverRadius = 100   // resting cursor tolerance
  config.settings.hybridTileMegapixels = 24     // tiled display of large JPEG / PSD / TIFF from 24 MP
  config.settings.grid.style = 2                // thumbnails of the folder (Enter / T): justified view
  config.settings.clickToZoomStandaloneInit = true
}
// Standalone info tooltip: every line in its own box, the TILES/PREVIEW/VIEWPORT/LOCK flags on the third line.
if (standaloneViewer.value && config.settings.infoTipStandaloneInit !== true) {
  config.settings.infoTipSeparateBoxes = true
  config.settings.infoTipLine2 = 'dimensions,bitDepth,size,zoom'
  config.settings.infoTipLine3 = 'flags'
  config.settings.infoTipStandaloneInit = true
}
// Standalone status bar (viewer and thumbnails): name, dimensions, colour info (incl. bit depth) and the creation date, no folder path.
if (standaloneViewer.value) {
  const shownFields = ['name', 'dimension', 'colorInfo', 'createdDate']
  config.settings.statusBarFields = normalizeStatusBarFields(null).map(field => ({ key: field.key, visible: shownFields.includes(field.key) }))
}
// Standalone viewer: the settings saved by the previous launches replace the defaults above (small file, read by Rust),
// and every later change is saved a moment after it was made (never on the startup path).
if (standaloneViewer.value) {
  const applySaved = (text) => {
    const { upscaleStudio: savedStudio, ...savedSettings } = parseStandaloneSettings(text)
    Object.assign(config.settings, savedSettings)
    if (savedStudio) Object.assign(config.upscaleStudio, savedStudio)
  }
  applySaved(standaloneBoot.settings)
  const scheduleStandaloneSave = watchStandaloneSettings(config.settings, snapshotStandaloneSettings(config.settings, config.upscaleStudio), config.upscaleStudio)
  watch(() => snapshotStandaloneSettings(config.settings, config.upscaleStudio), scheduleStandaloneSave)
  // Needs the saved settings (they decide how a photo is shown).
  const preload = (boot) => {
    if (!boot.grid && !boot.archive) preloadLaunchFile(boot, originalMediaReady)
  }
  if (standaloneBoot.file) {
    preload(standaloneBoot)
    // The black window is shown while the viewer is still being put together (that needs no answer from the backend any
    // more, and showing a window keeps the backend from answering for a moment). A hidden page may not decode photos.
    standaloneStart.windowShown = Promise.all([standaloneCode, standaloneStart.library])
      .then(() => getCurrentWebviewWindow().show())
      .then(() => standaloneMark('window shown'))
      .catch(() => { /* the viewer shows it again when it is mounted */ })
  } else {
    // Prepared in advance and hidden: everything but the photo is done now. The backend shows the window when it comes.
    standaloneStart.photo = new Promise((resolve) => {
      standaloneStart.listening = listen('standalone-activate', ({ payload }) => {
        standaloneMark('photo received')
        setLaunchFile(payload)
        applySaved(payload.settings)   // another viewer may have changed them meanwhile
        setShortcutOverrides(config.settings.shortcutOverrides)
        applyPngBackendMinimum()
        preload(payload)
        resolve(true)
      })
    })
  }
}
// The backend starts with 4 megapixels as the size from which a PNG / BMP is shown as a backend JPEG; apply a different saved value.
let pngBackendMinimum = 4
function applyPngBackendMinimum() {
  const savedPngMp = Number(config.settings.pngBackendMinMp)
  if (Number.isFinite(savedPngMp) && savedPngMp > 0 && savedPngMp !== pngBackendMinimum) {
    pngBackendMinimum = savedPngMp
    void invoke('set_png_backend_min_pixels', { pixels: Math.round(savedPngMp * 1_000_000) }).catch(() => {})
  }
}
if (isMainWindow || standaloneViewer.value) applyPngBackendMinimum()
// Where new HQ upscaled results go (next to the photos or the cache folder of Lap); the backend starts with "next to the photos".
if (isMainWindow || standaloneViewer.value) {
  void invoke('upscale_set_storage', { nextToPhotos: config.settings.upscaleStoreNextToPhotos !== false }).catch(() => {})
}
// Once: the HQ results that are in the cache folder move next to their photos (a while after the start).
if (isMainWindow && config.settings.upscaleStoreNextToPhotos !== false && config.settings.upscaleMigratedToPhotos !== true
    && String(config.settings.upscalerProgram || '').trim() !== '') {
  setTimeout(() => {
    void migrateUpscaledToPhotos(config.settings)
      .then((result) => {
        config.settings.upscaleMigratedToPhotos = true
        if (result.moved || result.failed) console.info('upscaled results moved next to the photos:', result)
      })
      .catch((error) => console.error('upscale migration:', error))
  }, 20000)
}
// The file type menu (All / Images / RAW / Videos) was removed: always list images (bit 1) and RAW (bit 4), no video.
config.search.fileType = 5

// Resolve Regional Format before components first render dates.
await regionLocaleReady

if (isMainWindow) {
  // The backend starts with 8 parallel thumbnail generations; apply a different saved value.
  const savedThumbLimit = Number(config.settings.thumbGenerationLimit)
  if (Number.isInteger(savedThumbLimit) && savedThumbLimit !== 8) {
    void invoke('set_thumb_generation_limit', { limit: savedThumbLimit }).catch(() => {})
  }
  // A hidden viewer kept ready for photos opened from Explorer; prepared after the start of Lap has calmed down.
  setTimeout(() => {
    void invoke('set_prepared_viewer', { enabled: config.settings.preparedViewer !== false }).catch(() => {})
  }, 8000)
  config.$subscribe((_mutation, state) => {
    void emit('config-settings-synced', JSON.parse(JSON.stringify(state.settings)))
  })
  watch(() => config.dedup.keepRules, () => {
    void emit('dedup-config-changed', JSON.parse(JSON.stringify(config.dedup)))
  }, { deep: true })
} else {
  listen('config-settings-synced', async (event) => {
    const request = ++settingsSyncRequest
    if (isSettingsWindow) {
      // Keep shared preferences in sync while preserving other edits in Settings.
      if (event.payload.fileDeleteBehavior === 'trash' || event.payload.fileDeleteBehavior === 'permanent') {
        config.settings.fileDeleteBehavior = event.payload.fileDeleteBehavior
      }
      config.setLanguage(event.payload.language)
    } else {
      const { language, ...settings } = event.payload
      await config.setLanguage(language)
      if (request !== settingsSyncRequest) return
      Object.assign(config.settings, settings)
    }
  })
}

// Load only the active language and English before components read messages.
if (!config.settings.languageInitialized) {
  const systemLanguage = await systemLanguageReady
  if (!config.settings.languageInitialized) config.settings.language = resolveSystemLanguage(systemLanguage)
}
const initialLanguage = config.settings.language
// English (fallback) and the active language are loaded together.
const loadedLanguage = await initializeLanguage(initialLanguage)
if (config.settings.language === initialLanguage) {
  config.settings.language = loadedLanguage
  config.settings.languageInitialized = true
}
else i18n.global.locale.value = config.settings.language
setShortcutOverrides(config.settings.shortcutOverrides)
performance.mark('startup-language-ready')
standaloneMark('language ready')
if (isMainWindow) void invoke('record_startup_stage', { stage: 'language-ready' }).catch(console.error)

// Set up global properties
app.config.globalProperties.$invoke = invoke

// Use the router and i18n
app.use(router)
app.use(i18n)

// Mount the app
const originalMediaAvailable = await originalMediaReady
app.mount('#app')
if (!originalMediaAvailable && isMainWindow) {
  void message(i18n.global.t('image_viewer.media_server_unavailable'), { title: 'Lap', kind: 'error' }).catch(console.error)
}
performance.mark('startup-app-mounted')
standaloneMark('app mounted')
if (isMainWindow) void invoke('record_startup_stage', { stage: 'app-mounted' }).catch(console.error)

// Listen for events (the standalone viewer also receives the changes made in its Settings window)
if (isMainWindow || standaloneViewer.value) {
  listen('settings-appearance-changed', (event) => {
    config.setAppearance(event.payload)
  })
  listen('settings-lightTheme-changed', (event) => {
    config.setLightTheme(event.payload)
  })
  listen('settings-darkTheme-changed', (event) => {
    config.setDarkTheme(event.payload)
  })
  listen('settings-scale-changed', (event) => {
    config.setScale(event.payload)
  })
  listen('settings-externalApps-changed', (event) => {
    config.setExternalApps(event.payload)
  })
  listen('settings-language-changed', (event) => {
    config.setLanguage(event.payload, { fromUser: true })
  })
  listen('settings-confirmFileDelete-changed', (event) => {
    config.settings.confirmFileDelete = event.payload !== false
  })
  listen('settings-fileDeleteBehavior-changed', (event) => {
    if (event.payload === 'trash' || event.payload === 'permanent') {
      config.settings.fileDeleteBehavior = event.payload
    }
  })
  listen('settings-showToolTip-changed', (event) => {
    config.setShowToolTip(event.payload)
  })
  listen('settings-syncLog-changed', (event) => {
    config.settings.syncLog = event.payload
  })
  listen('settings-autoHideBars-changed', (event) => {
    config.settings.autoHideBars = event.payload
  })
  listen('settings-activateMainOnViewerClose-changed', (event) => {
    config.settings.activateMainOnViewerClose = event.payload
  })
  listen('settings-multipleImageViewers-changed', (event) => {
    config.settings.multipleImageViewers = event.payload
  })
  listen('settings-preparedViewer-changed', (event) => {
    config.settings.preparedViewer = event.payload !== false
  })
  listen('settings-showStatusBar-changed', (event) => {
    config.setShowStatusBar(event.payload)
  })
  listen('settings-autoCheckUpdates-changed', (event) => {
    config.setAutoCheckUpdates(event.payload)
  })
  listen('settings-debugMode-changed', (event) => {
    config.setDebugMode(event.payload)
  })
  listen('settings-settingsTabIndex-changed', (event) => {
    config.setSettingsTabIndex(event.payload)
  })
  listen('settings-folderSort-changed', (event) => {
    config.setFolderSort(event.payload)
  })
  listen('settings-dateTimeFormat-changed', (event) => {
    config.setDateTimeFormat(event.payload)
  })
  listen('settings-showSubfolderFiles-changed', (event) => {
    config.setShowSubfolderFiles(event.payload)
  })
  listen('settings-thumbnailSize-changed', (event) => {
    config.setThumbnailSize(event.payload)
  })
  listen('settings-rawPairDisplaySource-changed', (event) => {
    config.setRawPairDisplaySource(event.payload)
  })
  listen('settings-rawPreviewSource-changed', (event) => {
    config.setRawPreviewSource(event.payload)
  })
  listen('settings-mapProvider-changed', (event) => {
    config.setMapProvider(event.payload)
  })
  listen('settings-tiandituToken-changed', (event) => {
    config.setTiandituToken(event.payload)
  })
  listen('settings-mapMarkerSize-changed', (event) => {
    config.setMapMarkerSize(event.payload)
  })
  listen('settings-gridStyle-changed', (event) => {
    config.setGridStyle(event.payload)
  })
  listen('settings-gridScaling-changed', (event) => {
    config.setGridScaling(event.payload)
  })
  listen('settings-gridThumbnailCorners-changed', (event) => {
    config.setGridThumbnailCorners(event.payload)
  })
  listen('settings-gridCardBgEnabled-changed', (event) => {
    config.settings.grid.cardBgEnabled = event.payload
  })
  listen('settings-gridCardBgColor-changed', (event) => {
    config.settings.grid.cardBgColor = event.payload
  })
  listen('settings-gridCardAspect-changed', (event) => {
    config.settings.grid.cardAspect = event.payload
  })
  listen('settings-gridLabelLines-changed', (event) => {
    config.settings.grid.labelLines = event.payload
  })
  listen('settings-gridLabelPrimary-changed', (event) => {
    config.setGridLabelPrimary(event.payload)
  })
  listen('settings-gridLabelSecondary-changed', (event) => {
    config.setGridLabelSecondary(event.payload)
  })
  listen('settings-gridJustifiedLastRowMatch-changed', (event) => {
    config.settings.grid.justifiedLastRowMatch = event.payload
  })
  listen('settings-gridSizePerFolder-changed', (event) => {
    config.settings.grid.sizePerFolder = event.payload
  })
  listen('settings-gridSortPerFolder-changed', (event) => {
    config.settings.grid.sortPerFolder = event.payload
  })
  listen('settings-gridFilterPerFolder-changed', (event) => {
    config.settings.grid.filterPerFolder = event.payload
  })
  listen('settings-gridLibraryAlbumLink-changed', (event) => {
    config.settings.grid.libraryAlbumLink = event.payload
  })
  listen('settings-gridViewportBadges-changed', (event) => {
    config.settings.grid.viewportBadges = event.payload
  })
  listen('settings-gridUpscaleBadges-changed', (event) => {
    config.settings.grid.upscaleBadges = event.payload
  })
  // Upscaled results made or deleted in another window (viewer, Settings): thumbnails follow.
  listen('upscale-level-changed', (event) => {
    setUpscaleLevel(event.payload.path, event.payload.level)
  })
  listen('upscale-levels-reset', () => {
    resetUpscaleLevels()
  })
  listen('settings-gridThumbnailBadge-changed', (event) => {
    config.setGridThumbnailBadge(event.payload)
  })
  listen('settings-filmStripViewPreviewPosition-changed', (event) => {
    config.setFilmStripViewPreviewPosition(event.payload)
  })
  listen('settings-mouseWheelMode-changed', (event) => {
    config.setMouseWheelMode(event.payload)
  })
  listen('settings-slideShowInterval-changed', (event) => {
    config.setSlideShowInterval(event.payload)
  })
  listen('settings-autoPlayVideo-changed', (event) => {
    config.setAutoPlayVideo(event.payload)
  })
  listen('settings-loopVideo-changed', (event) => {
    config.settings.loopVideo = event.payload
  })
  listen('settings-groupRawJpegPairs-changed', (event) => {
    config.settings.groupRawJpegPairs = event.payload
  })
  listen('settings-navigatorViewMode-changed', (event) => {
    config.setNavigatorViewMode(event.payload)
  })
  listen('settings-navigatorZoomThreshold-changed', (event) => {
    config.settings.navigatorZoomThreshold = event.payload
  })
  listen('settings-navigatorPortraitVisibleThreshold-changed', (event) => {
    config.settings.navigatorPortraitVisibleThreshold = event.payload
  })
  listen('settings-navigatorAdaptiveSize-changed', (event) => {
    config.settings.navigatorAdaptiveSize = event.payload
  })
  listen('settings-navigatorViewSize-changed', (event) => {
    config.setNavigatorViewSize(event.payload)
  })
  listen('settings-navigatorSharpnessGrid-changed', (event) => {
    config.settings.navigatorSharpnessGrid = event.payload
  })
  listen('settings-shortcutOverrides-changed', (event) => {
    config.settings.shortcutOverrides = event.payload
    setShortcutOverrides(event.payload)
  })
  listen('settings-viewBackground-changed', (event) => {
    config.setViewBackground(event.payload)
  })
  listen('settings-hybridDiskCache-changed', (event) => {
    config.settings.hybridDiskCache = event.payload.enabled
    config.settings.hybridDiskCacheAlbumsOnly = event.payload.albumsOnly
  })
  listen('settings-infoTip-changed', (event) => {
    config.settings.infoTipEnabled = event.payload.enabled
    config.settings.infoTipLine1 = event.payload.line1
    config.settings.infoTipLine2 = event.payload.line2
    config.settings.infoTipLine3 = event.payload.line3 ?? ''
  })
  listen('settings-shiftAdvanceMetadata-changed', (event) => {
    config.settings.shiftAdvanceMetadata = event.payload
  })
  listen('settings-ratingRemovalNotice-changed', (event) => {
    config.settings.ratingRemovalNotice = event.payload
  })
  listen('settings-thumbGenerationLimit-changed', (event) => {
    config.settings.thumbGenerationLimit = event.payload
  })
  listen('settings-thumbnailBackgroundLoad-changed', (event) => {
    config.settings.thumbnailBackgroundLoad = event.payload
  })
  listen('settings-diskKeepBrowseCache-changed', (event) => {
    config.settings.diskKeepBrowseCache = event.payload
  })
  listen('settings-fitNoUpscale-changed', (event) => {
    config.settings.fitNoUpscale = event.payload
  })
  listen('settings-viewerTitleInfo-changed', (event) => {
    config.settings.viewerTitleInfo = event.payload
  })
  listen('settings-treeFontScale-changed', (event) => {
    config.settings.treeFontScale = event.payload
  })
  listen('settings-titleBarHidden-changed', (event) => {
    config.settings.titleBarHidden = event.payload
  })
  listen('settings-hybridFilter-changed', (event) => {
    config.settings.hybridFilter = event.payload
  })
  listen('settings-hybridSharpness-changed', (event) => {
    config.settings.hybridSharpness = event.payload
  })
  listen('settings-hybridTileSharpness-changed', (event) => {
    config.settings.hybridTileSharpness = event.payload
  })
  listen('settings-standaloneSettingsWindow-changed', (event) => {
    config.settings.standaloneSettingsWindow = event.payload
  })
  listen('settings-zoomPixelated-changed', (event) => {
    config.settings.zoomPixelated = event.payload
  })
  listen('settings-toolbarToneThemeBelow-changed', (event) => {
    config.settings.toolbarToneThemeBelow = event.payload
  })
  listen('settings-toolbarToneBlackFrom-changed', (event) => {
    config.settings.toolbarToneBlackFrom = event.payload
  })
  listen('settings-toolbarToneDarkGreyFrom-changed', (event) => {
    config.settings.toolbarToneDarkGreyFrom = event.payload
  })
  listen('settings-toolbarToneDarkGreyColor-changed', (event) => {
    config.settings.toolbarToneDarkGreyColor = event.payload
  })
  listen('settings-toolbarIconsAdaptive-changed', (event) => {
    config.settings.toolbarIconsAdaptive = event.payload
  })
  listen('settings-toolbarSelectedNoBackground-changed', (event) => {
    config.settings.toolbarSelectedNoBackground = event.payload
  })
  listen('settings-toolbarIconsShadow-changed', (event) => {
    config.settings.toolbarIconsShadow = event.payload
  })
  listen('settings-toolbarHideOnLoupe-changed', (event) => {
    config.settings.toolbarHideOnLoupe = event.payload
  })
  listen('settings-toolbarIconsOnlyPinned-changed', (event) => {
    config.settings.toolbarIconsOnlyPinned = event.payload
  })
  listen('settings-hideCursorIdle-changed', (event) => {
    config.settings.hideCursorIdle = event.payload
  })
  for (const key of ['upscalerProgram', 'upscalerArgs', 'upscalerModel', 'upscalerModelManual', 'upscalerModelManual2', 'upscalerModelDir', 'upscalerGpu', 'upscalerScale', 'upscalerAuto', 'upscalerServer', 'upscalerIdleMinutes', 'upscaleStudioOutDir', 'upscaleSupirDir']) {
    listen(`settings-${key}-changed`, (event) => {
      config.settings[key] = event.payload
    })
  }
  listen('settings-upscaleStoreNextToPhotos-changed', (event) => {
    config.settings.upscaleStoreNextToPhotos = event.payload
    void invoke('upscale_set_storage', { nextToPhotos: event.payload !== false }).catch(() => {})
  })
  listen('settings-upscaleMigratedToPhotos-changed', (event) => {
    config.settings.upscaleMigratedToPhotos = event.payload
  })
  listen('settings-upscaleCycleNotice-changed', (event) => {
    config.settings.upscaleCycleNotice = event.payload
  })
  listen('settings-hybridTileHoverMs-changed', (event) => {
    config.settings.hybridTileHoverMs = event.payload
  })
  listen('settings-hybridTileHoverRadius-changed', (event) => {
    config.settings.hybridTileHoverRadius = event.payload
  })
  listen('settings-autoRescanOnOpen-changed', (event) => {
    config.settings.autoRescanOnOpen = event.payload
  })
  for (const key of ['accentColor', 'zoomStepAtCursor', 'clickToZoom', 'clickToZoomDelayMs', 'panKeyStepPct', 'viewportLockCarry', 'viewportLockMode', 'infoTipSeparateBoxes', 'infoTipZoomDecimal', 'flickPan', 'flickStrengthPct', 'flickSpeedPct', 'flickPower', 'flickWindowMs', 'flickHalfLifeMs', 'flickStaleMs', 'flickMinSpeed', 'thumbInnerZoom', 'thumbEnlargePct', 'thumbHoverEnlargePct', 'aiSearchEnabled', 'detectMotionPhotos', 'focusGridAfterAlbumClick', 'showLibrarySidebar', 'showSmartAlbumSidebar', 'showLocationSidebar', 'showCameraSidebar']) {
    listen(`settings-${key}-changed`, (event) => {
      config.settings[key] = event.payload
    })
  }
  listen('settings-infoInWindow-changed', (event) => {
    config.settings.infoInWindow = event.payload
  })
  listen('settings-hybridTileQuality-changed', (event) => {
    config.settings.hybridTileQuality = event.payload
  })
  listen('settings-hybridTileCenter-changed', (event) => {
    config.settings.hybridTileCenter = event.payload
  })
  listen('settings-jpegRam-changed', (event) => {
    config.settings.jpegRam = event.payload
  })
  listen('settings-jpegRamMaxMp-changed', (event) => {
    config.settings.jpegRamMaxMp = event.payload
  })
  for (const key of ['testMtResize', 'testCropInResizer', 'testParSharpen', 'testHalfCopy', 'testRamWait', 'testParFit', 'testRamOnOpen']) {
    listen(`settings-${key}-changed`, (event) => {
      config.settings[key] = event.payload
    })
  }
  listen('settings-jpegRamBudgetMb-changed', (event) => {
    config.settings.jpegRamBudgetMb = event.payload
  })
  listen('settings-hybridTileProgressive-changed', (event) => {
    config.settings.hybridTileProgressive = event.payload
  })
  listen('settings-hybridTilePrefetch-changed', (event) => {
    config.settings.hybridTilePrefetch = event.payload
  })
  listen('settings-hybridTileMegapixels-changed', (event) => {
    config.settings.hybridTileMegapixels = event.payload
  })
  listen('settings-hybridPreview-changed', (event) => {
    config.settings.hybridPreview = event.payload
  })
  listen('settings-pngBackendMinMp-changed', (event) => {
    config.settings.pngBackendMinMp = event.payload
  })
  listen('settings-pngBackendPreview-changed', (event) => {
    config.settings.pngBackendPreview = event.payload
  })
  listen('settings-panBeyondEdges-changed', (event) => {
    config.settings.panBeyondEdges = event.payload
  })
  listen('settings-stageBeforeShow-changed', (event) => {
    config.settings.stageBeforeShow = event.payload
  })
  listen('settings-loadingBackgroundColor-changed', (event) => {
    config.settings.loadingBackgroundColor = event.payload
  })
  listen('settings-loadTimingFields-changed', (event) => {
    config.settings.loadTimingFields = event.payload
  })
  listen('settings-showLoadTiming-changed', (event) => {
    config.settings.showLoadTiming = event.payload
  })
  listen('settings-albumCoverIcons-changed', (event) => {
    config.settings.albumCoverIcons = event.payload
  })
  listen('settings-scrollbarNarrow-changed', (event) => {
    config.settings.scrollbarNarrow = event.payload
  })
  listen('settings-thumbHighlightBar-changed', (event) => {
    config.settings.thumbHighlightBar = event.payload
  })
  listen('settings-thumbHighlight-changed', (event) => {
    config.settings.thumbHighlightEnabled = event.payload.enabled
    config.settings.thumbHighlightColor = event.payload.color
  })
  listen('settings-rasterWarm-changed', (event) => {
    config.settings.rasterWarm = event.payload
  })
  for (const key of ['transparencyChecker', 'transparencyCheckerA', 'transparencyCheckerB', 'transparencyCheckerSize']) {
    listen(`settings-${key}-changed`, (event) => {
      config.settings[key] = event.payload
    })
  }
  listen('settings-transparencyColor-changed', (event) => {
    config.settings.transparencyColor = event.payload
  })
  listen('settings-slideShowTransition-changed', (event) => {
    config.setSlideShowTransition(event.payload)
  })
  listen('settings-imageSearchThresholdIndex-changed', (event) => {
    config.setImageSearchThresholdIndex(event.payload)
  })
  listen('settings-imageSearchModel-changed', (event) => {
    config.setImageSearchModel(event.payload)
  })
  listen('settings-similarPhotoGroupingThresholdIndex-changed', (event) => {
    config.setSimilarPhotoGroupingThresholdIndex(event.payload)
  })
  listen('settings-faceClusterThresholdIndex-changed', (event) => {
    config.setFaceClusterThresholdIndex(event.payload)
  })
  listen('settings-faceEnabled-changed', (event) => {
    config.setFaceEnabled(event.payload)
  })
  listen('libraries-changed', () => {
    config.notifyLibrariesChanged()
  })
}
