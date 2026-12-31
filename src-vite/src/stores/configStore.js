/**
 * Config Store - Global application configuration
*/
import { defineStore } from 'pinia';
import { i18n, loadLanguage } from '@/common/i18n';
let languageRequest = 0;
let pendingUserLanguageRequest = 0;
import { SIDEBAR, MAP_MARKER_SIZES } from '@/common/constants';
import { defaultFileInfoFields } from '@/common/fileInfoFields';
import { SEEDVR2_DEFAULTS } from '@/common/seedvr2Studio';

export const useConfigStore = defineStore('configStore', {
  state: () => ({
    main: {
      sidebarIndex: SIDEBAR.ALBUM, // toolbar index
      diskTreeActive: false,       // left panel shows the disk tree instead of the album list
      diskAlbumIds: [],            // albums created only to browse a folder from the disk tree (hidden in the album list)
      watchedFolders: [],          // folder paths followed for new files (watched while the folder is open)
      albumRatingFilters: {},      // album id (0: all files) -> rating filter of the Albums view (-2 rated only, 1-5 stars)
      diskAlbumPaths: {},          // id -> folder path of those albums (guards the cleanup against reused ids)
      diskAlbumLibraryId: '',      // library the browse-only albums belong to
      maxLibraryCount: 20,        // max library count
      maxCollectionCount: 100,    // max collection count
      selectionChunkSize: 200,    // virtual list fetch chunk size
    },

    content: {
      filmStripPaneHeight: 160,   // film strip pane height (px)
    },

    leftPanel: {
      show: false,                // left content panel expanded
      width: 320,                 // left pane width
    },

    collectionTray: {
      expanded: false,            // show collection tray in left pane
      height: 220,                // expanded tray height (px)
    },

    rightPanel: {
      show: false,                // show right panel
      width: 360,                 // panel width in px
      mode: 'info',               // right panel mode ('info' | 'dedup')
    },

    dedup: {
      keepRules: { preferFormat: 'raw', preferredDate: 'modifiedEarliest', preferredSize: 'largestDimensions' },
      activeTab: 'duplicates',   // active dedup tab ('duplicates' | 'similar')
      duplicateSetsHeight: 50,   // duplicate sets section height as a percentage
    },

    infoPanel: {
      fields: [...defaultFileInfoFields],
      hideEmptyFields: false,
      showPreview: true,         // show preview thumbnail
      previewMode: 'thumbnail',  // preview section mode ('thumbnail' | 'histogram')
      previewScale: 1,           // preview thumbnail scale (1, 0.5, 0.25)
      histogramChannels: 15,     // histogram channel mask (L=1, R=2, G=4, B=8; 0=none, 15=all)
      showOrganization: true,   // show catalog organization
      showSourceMetadata: false, // show original file metadata
      showBasicInfo: true,       // show basic info
      showMetadata: true,        // show metadata
      showMap: true,             // show map
      mapTheme: 0,               // 0: standard, 2: satellite
    },

    search: {
      maxSearchHistory: 20,     // max search history
      favoritesOnly: false,    // limit the current view to favorite files
      upscaled: -1,            // upscaled filter: 1 = only photos with an upscaled result, 0 = only those without, -1 = all
      fileType: 0,              // filter file type bitmask (0: all, 1: image, 2: video, 4: raw)
      sortType: 0,              // sort type (default to time)
      sortOrder: 0,             // sort order(0: ascending, 1: descending)
      formats: [],              // file format filter (upper case labels such as JPG, PNG, PSD); empty: all formats
      sizeMin: 0,               // file size filter in MB (0: no limit); min inclusive, max exclusive
      sizeMax: 0,
      mpMin: 0,                 // resolution filter in megapixels (0: no limit)
      mpMax: 0,
      groupBy: 0,               // result grouping: 0=none, 1=folder, 2=day, 3=month, 4=rating, 5=location, 6=camera, 7=lens, 8=year, 9=file type, 10=culling
      folderViewBase: null,     // sort / grouping / filters a folder starts with (set from the values in use when the per-folder memory was first used)
      folderViews: {},          // sort / grouping / filters of the folders of Albums and the Library items that differ from the base: { [folder key]: { sortType, sortOrder, groupBy, formats, sizeMin, ... } }, 400 most recent
      perTab: {},               // filter/sort/group of the sidebar tabs that are not active: { [sidebarIndex]: { fileType, formats, sizeMin, sizeMax, mpMin, mpMax, favoritesOnly, upscaled, sortType, sortOrder, groupBy } }
    },

    calendar: {
      view: 'years',      // years | months | days
    },

    camera: {
      isCamera: true,    // show cameras or lens
    },

    mediaViewer: {
      showAfAreas: false,   // remember AF overlay visibility across viewer sessions
      isFullScreen: false,  // remember preview fullscreen independently of ImageViewer
      isZoomFit: true,      // true: zoom to fit container; false: original size(scale = 1)
      isPinned: true,       // pinned mode
      fullScreenToolbarPinned: false, // full screen: keep the floating top toolbar visible
      pinnedPosition: 'top', // 'top' | 'bottom'
    },

    video: {
      muted: false,           // video muted
      volume: 1.0,            // video volume (0.0-1.0)
    },

    // Upscale studio (SUPIR with a preview of a part of the photo); the last used settings.
    upscaleStudio: {
      engine: 'supir',         // 'supir' | 'seedvr2' (the sv* settings below, see common/seedvr2Studio.ts)
      variant: 'Q',            // 'Q' (quality) | 'F' (fidelity)
      scale: 2,
      seed: 1234,
      steps: 50,
      cfg: 7.5,                // s_cfg
      cfgStart: 4.0,           // spt_linear_CFG
      control: 1.0,            // s_stage2
      stage1: -1,              // s_stage1 (restoration; -1 = off)
      churn: 5,
      noise: 1.003,
      colorFix: 'Wavelet',     // 'Wavelet' | 'AdaIn' | 'None'
      tiled: 'auto',           // 'auto' | 'yes' | 'no'
      maxMp: 16,
      caption: '',
      aPrompt: null,           // null = the default positive prompt (see common/upscaleStudio.ts)
      nPrompt: null,           // null = the default negative prompt
      previewSize: 1024,       // edge of the preview in pixels of the result (512 / 1024 / 1536)
      presets: [],             // [{ name, params: { variant, steps, cfg, ... (seed, scale when chosen) } }]
      preset: '',              // the preset last loaded or saved ('' = none)
      promptStyles: [],        // own prompt pairs: [{ name, aPrompt, nPrompt }]
      captionModel: 'Qwen/Qwen2.5-VL-3B-Instruct', // describes the photo for the caption (Hugging Face id)
      captionSetsStyle: true,  // the description also chooses the prompts for the kind of picture
      ...SEEDVR2_DEFAULTS,     // SeedVR2: model, most megapixels (26) and all its settings (sv...)
    },

    imageEditor: {
      tab: 'edit',               // image editor active tab ('edit' | 'adjust')
      custom: {
        brightness: 0,
        contrast: 0,
        saturation: 100,
        hue: 0,
        blur: 0,
        filter: '',
      },
      cropShape: 0,             // image editor crop shape (0: Custom, 1: 1:1, 2: 1:2, 3: 2:3, 4: 3:4, 5: 9:16) 
      saveAs: 0,                // image editor save as (0: Overwrite existing file, 1: Save as new file)
      format: 0,                // image editor format (0: JPEG, 1: PNG, 2: WEBP)
      quality: 0,               // jpeg quality (0: High, 1: Medium, 2: Low), [90, 80, 60]
    },

    montage: {
      mode: 'grid',             // card | grid | mosaic | masonry | pile; default: grid
      pageKey: 'a4',            // a4 | photo (10 × 15 cm) | screen | square; default: a4
      landscape: true,          // true: landscape, false: portrait (ignored for square); default: true
      background: '#ffffff',   // background color in #RRGGBB; default: #ffffff (white)
      lastCustomBackground: '#7c2d12', // last custom swatch in #RRGGBB; default: #7c2d12
      spacing: 1,              // non-pile spacing: 0–5% of page width, step: 0.25%; default: 1%
      borderOn: true,          // border enabled: true | false; default: true
      border: 1.5,             // border width: 0–4% of page width, step: 0.25%; default: 1.5%
      scaling: 1,              // card/grid: 0: Fit, 1: Crop to fill, 2: Stretch; default: 1
      captionField: 1,         // card caption: 0: None, 1: Name, 2: Size, 3: Dimension, 4: Time,
                              // 5: Location, 6: Camera, 7: Lens, 8: Capture settings; default: 1
      maxRotation: 12,         // pile random rotation: ±0–30 degrees, step: 1; default: ±12 degrees
      shadow: true,            // shadow enabled: true | false; default: true
      format: 0,               // export format: 0: JPEG, 1: PNG, 2: WEBP; default: 0
      quality: 0,              // JPEG quality: 0: High (90), 1: Medium (80), 2: Low (60); default: 0
    },

    imageViewer: {
      isSyncViewport: false,    // sync viewport
      isFullScreen: false,      // native fullscreen in image viewer window
    },

    libraryChangedVersion: 0,

    // Regional locale (BCP-47, e.g. "en-GB"), fetched once at startup.
    // Used when dateTimeFormat follows the system region.
    systemLocale: '',

    settings: {
      tabIndex: 0,               // settings tab index (0: general, 2: grid, 3: viewer, 4: RAW, 5: search, 6: advanced, 7: shortcuts, 8: about, 9: metadata; 1 reserved)

      // general settings
      language: 'en',             // default language
      languageInitialized: false, // match system language once, then preserve the saved choice
      dateTimeFormat: 0,          // date/time locale source (0: follow system region, 1: follow app language)
      appearance: 1,              // appearance (0: light; 1: dark; 2: follow system)
      lightTheme: 0,              // light theme color index
      darkTheme: 0,               // dark theme color index
      scale: 1,                   // root font-size scale
      treeFontScale: 100,         // text size of the left panel (folder trees, album list ...) in percent
      titleBarHidden: true,       // hide the window title bar; window buttons move to the toolbar (Windows / Linux)
      showToolTip: true,          // show button tooltip
      statusBarFields: null,
      showStatusBar: true,        // show status bar
      syncLog: true,              // write the startup folder-sync diagnostic log (logs/startup-sync.log)
      autoHideBars: false,        // hide top bar + status bar; reveal at top edge of window or with key S
      activateMainOnViewerClose: false, // after closing the Image Viewer, bring the main window to front
      multipleImageViewers: false, // main window may open several Image Viewer windows
      preparedViewer: true, // a hidden Standalone Viewer is kept ready for photos opened from Windows Explorer
      autoCheckUpdates: false,     // automatically check for updates (off in this build)
      aiSearchEnabled: false,      // AI image search: load the models and build embeddings while indexing
      detectMotionPhotos: false,   // look for an embedded MP4 in every JPEG while indexing
      fileDeleteBehavior: 'trash',
      confirmFileDelete: true,    // ask for confirmation before deleting files (also single file to trash)
      debugMode: false,           // debug mode

      // navigation settings
      folderSort: 0,              // folder_sort_options: 0=name asc, 1=name desc, 2=date asc(oldest first), 3=date desc(newest first)
      calendarSort: 0,            // 0=taken asc, 1=taken desc, 2=created asc, 3=created desc, 4=modified asc, 5=modified desc
      // Per-view category sort (category_sort_options: 0=name asc, 1=name desc, 2=count asc, 3=count desc).
      // Lens shares cameraSort (the lens list is a tab of the Camera view).
      tagSort: 0,
      locationSort: 0,
      personSort: 0,
      cameraSort: 0,
      showSubfolderFiles: false,  // show subfolder files (in album folder view)

      // RAW display settings
      groupRawJpegPairs: false,   // group matching RAW and JPEG/HEIC files
      rawPairDisplaySource: 'jpeg', // jpeg | raw (used when pairs are grouped)
      rawPreviewSource: 'embedded', // embedded | rendered | brightened
      
      // grid view settings
      thumbnailSize: 512,         // gallery thumbnail quality: 256, 384, 512, or 1024
      mapProvider: 'global',      // global | tianditu
      tiandituToken: '',
      mapMarkerSize: 64,          // map photo marker size in px
      mapTheme: 0,                // full Map view theme (0: standard, 1: satellite); independent of infoPanel.mapTheme
      grid: {
        sizePosition: 0,         // grid size slider position (0-1); fallback for styles without their own value
        sizePositions: [],       // grid size slider position per style (index = style), unset = sizePosition
        sizePerFolder: true,     // remember the thumbnail size separately for every folder / library item
        sortPerFolder: true,     // remember sort order and grouping separately for every folder / library item
        filterPerFolder: true,   // remember the filters (format, size, resolution, favorites, upscaled) separately for every folder / library item
        libraryAlbumLink: 'select', // Library -> Albums: open the album of the selected photo and select it ('select'), only open the album ('album') or nothing ('off'); 'select' also selects the photo of Albums in Library
        folderSizes: {},         // { [album state key]: [position per style, null = follows the general value] }, most recent last
        style: 0,                // 0: card view, 1: tile view, 2: justified view, 3: masonry view
        viewMode: 'grid',        // grid | filmstrip | map
        scaling: 1,              // 0: Fit Entire Image, 1: Crop to Fill, 2: Stretch to Fill
        thumbnailCorners: 0,     // 0: Follow theme, 1: Square
        labelPrimary: 1,         // card view: primary label (1: Name)
        labelSecondary: 3,       // card view: secondary label (3: Dimension)
        cardBgEnabled: true,     // card view: custom background of content area, top bar and status bar
        cardBgColor: '#252525',  // card view: that background colour (RGB 37, 37, 37)
        cardAspect: 1,           // card view: width / height of the thumbnail box (1 = square)
        labelLines: 2,           // card view: lines available for the primary label (file name)
        justifiedLastRowMatch: true, // justified view: the last row has the height of the row above it
        upscaleBadges: true,     // thumbnails: sparkles badge for a photo with an upscaled result in the cache, below the viewport badge
        viewportBadges: true,    // thumbnails: badge for a saved (bookmark) / locked (lock) viewport, below the rating
        thumbnailBadge: 0,       // thumbnail badge (0: empty, 1: file format, 2: ISO, 3: shutter, 4: aperture, 5: focal length, 6: exposure)
        previewPosition: 1,      // filmstrip view: preview position (0: top, 1: bottom, 2: left, 3: right)
      },
      
      // image view settings
      standaloneGridSize: 240,   // standalone viewer: height of the thumbnails (px) in the folder grid (Enter / T)
      flickPan: true,            // Image Viewer: releasing a quick swipe lets the dragged photo coast on
      flickStrengthPct: 100,     // ... how far it coasts (100 = default)
      flickSpeedPct: 100,        // ... how fast it starts (100 = pen speed; higher = faster start, slows down sooner)
      flickPower: 1.5,           // ... 1 = distance proportional to pen speed, larger = fast flicks go disproportionately far
      flickWindowMs: 150,        // ... the pen speed is measured over the last this many ms of the drag
      flickHalfLifeMs: 40,       // ... older parts of that window count half after this many ms
      flickStaleMs: 100,         // ... pen paused this long before release = no flick
      flickMinSpeed: 0.1,        // ... slowest pen speed (px/ms) that still flicks
      fitDragLoupe: true,        // dragging on a fit-to-window image zooms to 100% under the cursor (release to go back)
      clickToZoom: false,        // a click on the photo zooms one step in around the click point (Ctrl+click: out)
      viewportLockMode: 0,       // viewport lock: 0 = block zoom / pan input, 1 = input stays free but the locked viewport is not changed (changes are dropped when the photo changes)
      viewportLockCarry: false,  // a locked viewport stays locked (and is carried) when moving to an image without its own saved viewport
      clickToZoomStandaloneInit: false,   // the standalone viewer has switched click to zoom on once (30 ms delay)
      infoTipStandaloneInit: false,       // the standalone viewer has set its info tooltip defaults once (separate boxes, flags on line 3)
      panKeyStepPct: 2,          // one tap of an arrow key moves a zoomed photo by this % of the window size
      clickToZoomDelayMs: 250,   // wait this long (ms) after a click so a double click can be recognised (0 = zoom immediately)
      mouseWheelMode: 1,         // 0: previous/next, 1: zoom in/out (default)
      slideShowInterval: 1,      // slide show interval in seconds [1, 3, 5, 10, 30, 60]
      slideShowTransition: 0,    // 0: Slide, 1: Fade, 2: None
      navigatorViewMode: 0,      // 0: Auto, 1: Always show, 2: Always hide, 3: With the mouse cursor (hidden together with it), 4: Always show when zoomed in, 5: Always show above a zoom threshold, otherwise Auto
      navigatorZoomThreshold: 125, // mode 5: zoom (percent of fit to width) from which the navigator is always shown
      navigatorPortraitVisibleThreshold: 50, // mode 5, portrait photos: visible part of the photo (percent of its area) up to which the navigator is always shown
      navigatorViewSize: 240,    // navigator view size (160, 240, 265, 300, 320, 400)
      navigatorAdaptiveSize: true, // wide / tall photos get a larger navigator (about the same area as a square one)
      navigatorSharpnessGrid: false,
      rasterWarm: false,        // invisible pre-rendering of neighbours / 1:1 zoom (off by default: measured slower)
      shortcutOverrides: {},    // user-defined keyboard shortcuts: { actionId: [binding] }
      infoTipSeparateBoxes: false, // info tooltip: every line in its own box sized to its content (false: one block)
      infoTipZoomDecimal: false, // info tooltip: show the zoom with one decimal (40.5 %) instead of a whole number
      infoTipEnabled: true,     // info tooltip (top left) in the viewers
      infoTipLine1: 'name',     // comma separated fields of the tooltip's first line
      infoTipLine2: 'dimensions,bitDepth,size,zoom,flags', // ... and second line (empty = no second line)
      infoTipLine3: '',         // ... and third line (empty by default = not shown)
      hybridDiskCache: true,    // keep hybrid fit previews on disk for faster reopening
      hybridDiskCacheAlbumsOnly: true, // ... but not for photos browsed via the Disk tab
      hybridFilter: 0,          // resize filter of the hybrid preview: 0 Lanczos, 1 Catmull-Rom (cubic), 2 Mitchell
      hybridSharpness: 40,      // sharpening (0-100) of the Lanczos-downscaled hybrid preview
      upscalerAuto: true,       // photos smaller than the screen are upscaled automatically (needs the program below)
      upscalerProgram: '',      // external upscaler (e.g. realesrgan-ncnn-vulkan.exe); empty = feature off
      upscalerArgs: '',         // command template; empty = the Real-ESRGAN ncnn one (see common/upscaler.ts)
      upscalerModel: '',        // {model} of the automatic (fast) mode; empty = realesrgan-x4plus
      upscalerModelManual: '',  // {model} of the manual mode (shortcut, button; quality); empty = same as the automatic one
      upscalerModelManual2: '', // a second {model} for the manual mode (e.g. seedvr2-3b); the button then offers both
      upscalerModelDir: '',     // {model_dir}; optional
      upscalerGpu: '',          // {gpu}: which graphics card; empty = the program's default
      upscalerScale: 4,         // {scale}
      upscalerServer: true,     // keep the program (and its models in the graphics card) running between photos, if it can
      upscaleStoreNextToPhotos: true,   // HQ upscaled results in a hidden subfolder next to the photos (.lap-upscaled), else in the cache folder of Lap
      upscaleMigratedToPhotos: false,   // the HQ results of the cache folder were moved next to the photos once
      upscaleCycleNotice: 'always',   // name of the result after [ / ] bottom right: 'always', 'never', 'noTooltip' (only when the info tooltip does not show it)
      upscalerIdleMinutes: 10,  // ... and end it after this many minutes without a photo (0 = never)
      upscaleStudioOutDir: 'V:\\upscale-test\\supir_test',   // Upscale studio: whole-photo results (PNG) go here
      upscaleSupirDir: '',      // Upscale studio: the SUPIR folder (venv, SUPIR-master, supir_studio.py); empty = "supir" next to lap_upscale.py
      toolbarSelectedNoBackground: true, // ... switched-on buttons without their square background (the accent color marks them)
      toolbarIconsShadow: false,    // ... with a narrow outline around the icons (opposite tone)
      toolbarToneThemeBelow: 100,     // ... background (grey level 0-255) up to which the icons keep the theme color
      toolbarToneBlackFrom: 135,      // ... from which they are black (between: white)
      toolbarToneDarkGreyFrom: 225,   // ... from which (white, very pale) they are dark grey instead of black
      toolbarToneDarkGreyColor: 80,   // ... the dark grey (grey level 0-255)
      toolbarIconsAdaptive: 'perIcon', // ... icons white / black by the photo under them: 'perIcon', 'all' (one color), 'off'
      toolbarHideOnLoupe: true,     // Image Viewer: hide the top toolbar while drag to 100 % (loupe) is active
      toolbarIconsOnlyPinned: true, // Image Viewer: the pinned full screen toolbar shows only its icons (no background) while the cursor is elsewhere
      hideCursorIdle: true,     // Image Viewer: hide the mouse cursor after it rests for a moment (shown again by moving it)
      zoomPixelated: true,      // zoom above 100 %: show hard pixel edges (nearest neighbour, like Photoshop) instead of smoothing
      hybridTileSharpness: 20,  // sharpening (0-100) of the zoomed tiles of big JPEG/TIFF/PSD (rendered 1:1, they need less than the preview)
      hybridTileHoverMs: 1000,    // cursor rests this long on the preview -> region under it is prepared (0 = off)
      hybridTileHoverRadius: 20,  // px the cursor may move during that wait
      focusGridAfterAlbumClick: true,  // after choosing an album/folder, move keyboard focus to the thumbnails (like ZPS)
      autoRescanOnOpen: true,  // scan an album when it (or one of its folders) is opened, to pick up new files
      accentColor: '',      // custom accent (primary) colour as #rrggbb; empty = the theme's own
      showLibrarySidebar: false,      // left toolbar: Library
      showSmartAlbumSidebar: false,   // left toolbar: Smart albums
      showLocationSidebar: false,     // left toolbar: Locations
      showCameraSidebar: false,       // left toolbar: Cameras
      infoInWindow: false,  // Image Info opens in its own window instead of the side panel
      hybridTileQuality: true,  // 100%-region tiles of JPEGs: full-resolution decode + Lanczos (sharper, slower)
      hybridTileCenter: false,  // also prepare the region around the photo centre (otherwise only under the cursor)
      jpegRam: true,           // keep big JPEGs decoded in RAM for tiles
      jpegRamMaxMp: 0,         // 0 = no limit
      jpegRamBudgetMb: 0,      // 0 = no limit
      testMtResize: true,  // Settings > Test switch (default on)
      testCropInResizer: true,  // Settings > Test switch (default on)
      testParSharpen: true,  // Settings > Test switch (default on)
      testHalfCopy: true,  // Settings > Test switch (default on)
      testRamWait: true,  // Settings > Test switch (default on)
      testParFit: true,  // Settings > Test switch (default on)
      testRamOnOpen: true,  // Settings > Test switch (default on)
      hybridTileProgressive: true,  // zoom: the visible part of a tile first, the margin after it
      hybridTilePrefetch: true,  // prepare the 100 % region around the photo centre / the cursor in advance (tiled photos)
      hybridTileMegapixels: 36, // JPEGs above this many megapixels are shown tiled (0 = off)
      hybridPreview: true,      // big JPEG/PNG shown as a screen-sized preview, full resolution only when zoomed in
      pngBackendMinMp: 4,       // from how many megapixels a PNG / BMP is shown via the backend JPEG
      pngBackendPreview: true,  // big lossless PNGs shown via backend JPEG (fast), instead of WebView decoding
      panBeyondEdges: 0,        // dragging a zoomed photo past the screen edges: 0 off, 1 vertical only, 2 free
      stageBeforeShow: true,    // keep the old photo until the new big photo is decoded and rendered
      loadingBackgroundColor: '#000000', // colour of a photo's area before its pixels are loaded
      albumCoverIcons: true,        // album list shows a photo thumbnail as the album icon (off: plain folder icon)
      scrollbarNarrow: true,        // thin (4 px) scrollbar in the main grid, without the page arrows
      thumbHighlightBar: true,      // thick bar on the bottom edge of the current thumbnail
      zoomStepAtCursor: true,       // Image Viewer: = / - zoom around the cursor instead of the window centre
      thumbInnerZoom: true,         // tile/justified views: image zooms slightly inside its tile on hover / selection
      thumbHoverEnlargePct: 100,    // thumbnail under the cursor drawn larger (100 = off)
      thumbEnlargePct: 100,         // selected thumbnail drawn larger than the others (100 = off)
      thumbHighlightEnabled: false, // use a custom colour for the current thumbnail's border
      thumbHighlightColor: '#f59e0b', // border colour of the current thumbnail (when enabled)
      loadTimingFields: 'fetch,decode,stage,show,total,size,full,tile,ramMode,ramInfo,lastTile,phases,path,sharp,jpeg',  // parts of the load-timing tooltip
      showLoadTiming: false,    // diagnostics: overlay with image load timings in the viewer
      shiftAdvanceMetadata: false, // Shift+rating/flag/favorite also advances to the next photo
      ratingRemovalNotice: true, // toast with Undo when a photo leaves a rating-filtered list after its rating changed
      thumbGenerationLimit: 8,       // thumbnails generated at the same time (1 - 16)
      thumbnailBackgroundLoad: true, // preload thumbnails of the rest of the album in the background after opening it
      diskKeepBrowseCache: false,    // keep data and thumbnails of folders browsed in the Disk tab (otherwise they are removed)
      fitNoUpscale: true,        // Fit to screen never enlarges photos smaller than the screen (stay at 100 %)
      viewerTitleInfo: false,    // Image Viewer window title also shows zoom, resolution, size and file name
      dblClickNewWindow: true,   // double-click on a thumbnail opens the Image Viewer in a new window (Shift/Ctrl/Cmd inverts)
      transparencyChecker: false,  // checkerboard instead of the solid transparency colour
      transparencyCheckerA: '#ffffff',
      transparencyCheckerB: '#cccccc',
      transparencyCheckerSize: 8,  // square size in screen pixels
      transparencyColor: '#5a5a5a', // color shown behind transparent areas of PNG/PSD/TIFF in the viewer (default RGB 90,90,90)
      viewBackground: 0,         // 0: default, 1: black, 2: dark gray, 3: medium gray, 4: light gray, 5: white
      autoPlayVideo: true,       // auto play video
      loopVideo: false,          // loop video (only effective when autoPlayVideo is off)
      // showComment: false,        // show comment
      externalApps: {
        image: { defaultId: null, apps: [] },
        video: { defaultId: null, apps: [] },
      },

      // image search settings
      imageSearch: {
        model: 0,                  // 0: default English-only model, 1: multilingual model
        thresholdIndex: 2,         // image search threshold index (default is Standard)
      },

      // similar photos settings
      similarPhotos: {
        groupingThresholdIndex: 1, // default: Strict
      },
      
      // face recognition settings
      face: {
        enabled: false, // enable face recognition in image search
        // Cluster threshold index: 0=Very High, 1=High, 2=Medium, 3=Low
        clusterThresholdIndex: 2, // Default: Medium
      },
      importXmpSidecars: true,
    },
  }),

  getters: {
    externalAppsFor: (state) => (kind) => state.settings.externalApps?.[kind]?.apps || [],
    defaultExternalApp: (state) => (kind) => {
      const group = state.settings.externalApps?.[kind];
      return group?.apps?.find((app) => app.id === group.defaultId) || group?.apps?.[0] || null;
    },
    // Image search threshold values: [Strict, Focused, Standard, Broad]
    imageSearchThresholds: () => [0.32, 0.29, 0.26, 0.255],

    // Fixed threshold for image-to-image "Find related photos" search.
    similarImageSearchThreshold: () => 0.7,

    // Fixed default threshold for Smart Tags.
    smartTagSearchThreshold: () => 0.25,

    // Similar photo grouping thresholds
    // [Very strict, Strict, Moderate, Relaxed]
    similarPhotoGroupingThresholds: () => [0.97, 0.93, 0.9, 0.85],
    
    // Cluster threshold values: cosine distance (lower = stricter, higher = looser)
    // [Very High, High, Medium, Low]
    faceClusterThresholds: () => [0.35, 0.45, 0.55, 0.65],

  },

  actions: {
    // general settings
    setAppearance(appearance) {
      this.settings.appearance = appearance;
    },
    setLightTheme(lightTheme) {
      this.settings.lightTheme = lightTheme;
    },
    setDarkTheme(darkTheme) {
      this.settings.darkTheme = darkTheme;
    },
    setScale(scale) {
      this.settings.scale = scale;
    },
    setExternalApps(externalApps) {
      const normalizeGroup = (kind) => {
        const paths = new Set();
        const apps = [];
        for (const app of externalApps?.[kind]?.apps || []) {
          const path = String(app?.path || '').trim();
          if (!path || paths.has(path) || apps.length >= 5) continue;
          paths.add(path);
          apps.push({
            id: `${kind}:${path}`,
            name: String(app?.name || ''),
            path,
          });
        }
        const requestedDefaultId = String(externalApps?.[kind]?.defaultId || '');
        return {
          apps,
          defaultId: apps.some((app) => app.id === requestedDefaultId)
            ? requestedDefaultId
            : apps[0]?.id || null,
        };
      };
      this.settings.externalApps = {
        image: normalizeGroup('image'),
        video: normalizeGroup('video'),
      };
    },
    async setLanguage(language, { fromUser = false } = {}) {
      if (!fromUser && pendingUserLanguageRequest) return;
      const request = ++languageRequest;
      if (fromUser) {
        // Protect user intent before loading, including while startup probes the OS.
        this.settings.languageInitialized = true;
        pendingUserLanguageRequest = request;
      }
      try {
        await loadLanguage(language);
        if (request !== languageRequest) return;
        this.settings.language = language;
        i18n.global.locale.value = language;
      } catch (error) {
        console.error('Failed to switch language:', error);
      } finally {
        if (pendingUserLanguageRequest === request) pendingUserLanguageRequest = 0;
      }
    },
    setDateTimeFormat(dateTimeFormat) {
      this.settings.dateTimeFormat = dateTimeFormat;
    },
    setSystemLocale(systemLocale) {
      this.systemLocale = systemLocale || '';
    },
    setShowToolTip(showToolTip) {
      this.settings.showToolTip = showToolTip;
    },
    setShowStatusBar(showStatusBar) {
      this.settings.showStatusBar = showStatusBar;
    },
    setAutoCheckUpdates(autoCheckUpdates) {
      this.settings.autoCheckUpdates = autoCheckUpdates;
    },
    setDebugMode(debugMode) {
      this.settings.debugMode = debugMode;
    },
    setSettingsTabIndex(tabIndex) {
      this.settings.tabIndex = tabIndex;
    },
    setFolderSort(folderSort) {
      this.settings.folderSort = folderSort;
    },
    setShowSubfolderFiles(showSubfolderFiles) {
      this.settings.showSubfolderFiles = showSubfolderFiles;
    },

    // video settings
    setVideoMuted(videoMuted) {
      this.video.muted = videoMuted;
    },
    setVideoVolume(videoVolume) {
      this.video.volume = videoVolume;
    },

    // grid view settings
    setThumbnailSize(thumbnailSize) {
      this.settings.thumbnailSize = thumbnailSize;
    },
    setRawPairDisplaySource(source) {
      this.settings.rawPairDisplaySource = source === 'raw' ? 'raw' : 'jpeg';
    },
    setRawPreviewSource(source) {
      this.settings.rawPreviewSource = source === 'rendered' || source === 'brightened' ? source : 'embedded';
    },
    setMapProvider(mapProvider) {
      this.settings.mapProvider = mapProvider === 'tianditu' ? 'tianditu' : 'global';
    },
    setTiandituToken(tiandituToken) {
      this.settings.tiandituToken = String(tiandituToken || '').trim();
    },
    setMapMarkerSize(mapMarkerSize) {
      const size = Number(mapMarkerSize);
      this.settings.mapMarkerSize = MAP_MARKER_SIZES.includes(size) ? size : 64;
    },
    setGridStyle(gridStyle) {
      this.settings.grid.style = gridStyle;
    },
    setGridScaling(gridScaling) {
      this.settings.grid.scaling = gridScaling;
    },
    setGridThumbnailCorners(thumbnailCorners) {
      this.settings.grid.thumbnailCorners = thumbnailCorners;
    },
    setGridLabelPrimary(gridLabelPrimary) {
      this.settings.grid.labelPrimary = gridLabelPrimary;
    },
    setGridLabelSecondary(gridLabelSecondary) {
      this.settings.grid.labelSecondary = gridLabelSecondary;
    },
    setGridThumbnailBadge(thumbnailBadge) {
      this.settings.grid.thumbnailBadge = thumbnailBadge;
    },

    // image view settings
    setFilmStripViewPreviewPosition(filmStripViewPreviewPosition) {
      this.settings.grid.previewPosition = filmStripViewPreviewPosition;
    },
    setMouseWheelMode(mouseWheelMode) {
      this.settings.mouseWheelMode = mouseWheelMode;
    },
    setSlideShowInterval(slideShowInterval) {
      this.settings.slideShowInterval = slideShowInterval;
    },
    setSlideShowTransition(slideShowTransition) {
      this.settings.slideShowTransition = slideShowTransition;
    },
    setAutoPlayVideo(autoPlayVideo) {
      this.settings.autoPlayVideo = autoPlayVideo;
    },
    setNavigatorViewMode(navigatorViewMode) {
      this.settings.navigatorViewMode = navigatorViewMode;
    },
    setNavigatorViewSize(navigatorViewSize) {
      this.settings.navigatorViewSize = navigatorViewSize;
    },
    setViewBackground(viewBackground) {
      this.settings.viewBackground = viewBackground;
    },
    cycleViewBackground() {
      this.settings.viewBackground = (Number(this.settings.viewBackground || 0) + 1) % 6;
    },
    // setShowComment(showComment) {
    //   this.settings.showComment = showComment;
    // },
    // image search settings
    setImageSearchModel(imageSearchModel) {
      this.settings.imageSearch.model = imageSearchModel;
    },
    setImageSearchThresholdIndex(imageSearchThresholdIndex) {
      this.settings.imageSearch.thresholdIndex = imageSearchThresholdIndex;
    },
    setSimilarPhotoGroupingThresholdIndex(index) {
      if (!this.settings.similarPhotos) this.settings.similarPhotos = { groupingThresholdIndex: 1 };
      this.settings.similarPhotos.groupingThresholdIndex = index;
    },

    // face recognition settings
    setFaceEnabled(enabled) {
      if (!this.settings.face) {
        this.settings.face = { enabled, clusterThresholdIndex: 2 };
      } else {
        this.settings.face.enabled = enabled;
      }
    },
    setFaceClusterThresholdIndex(index) {
      if (!this.settings.face) {
        this.settings.face = { enabled: true, clusterThresholdIndex: index };
      } else {
        this.settings.face.clusterThresholdIndex = index;
      }
    },

    notifyLibrariesChanged() {
      this.libraryChangedVersion++;
    },

  },
  persist: {
    serializer: {
      serialize: JSON.stringify,
      deserialize: (value) => {
        const state = JSON.parse(value);
        const settings = state?.settings;
        if (settings) {
          // Existing installations already have a language choice; do not replace it.
          if (typeof settings.languageInitialized !== 'boolean' && typeof settings.language === 'string' && settings.language) {
            settings.languageInitialized = true;
          }
          settings.rawPreviewSource = ['rendered', 'brightened'].includes(settings.rawPreviewSource) ? settings.rawPreviewSource : 'embedded';
          settings.rawPairDisplaySource = settings.rawPairDisplaySource === 'raw' ? 'raw' : 'jpeg';
          delete settings.rawPairClipboardMode;
          if (settings.fileDeleteBehavior !== 'trash' && settings.fileDeleteBehavior !== 'permanent') {
            settings.fileDeleteBehavior = settings.deletePermanently === true ? 'permanent' : 'trash';
          }
          delete settings.deletePermanently;
        }
        return state;
      },
    },
  }
});
