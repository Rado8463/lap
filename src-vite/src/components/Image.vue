<template>
  <div
    ref="container"
    class="relative isolate w-full h-full overflow-hidden"
    :class="cursorHidden ? 'cursor-none' : 'cursor-default'"
    style="touch-action: none;"
    @wheel="handleImageWheel"
    @mousemove="onViewerPointerMove"
    @mousedown="showViewerCursor"
    @mouseleave="onViewerPointerLeave"
  >

    <div
      v-if="infoTipLines.length > 0"
      class="absolute left-2 top-2 z-[60] max-w-[95%] flex flex-col items-start gap-1 pointer-events-none select-none"
    >
      <!-- separate tooltip above the info tooltip: load timings (diagnostics), only while enabled -->
      <div v-if="loadTimingShown" class="max-w-full px-2 py-1 rounded bg-black/70 text-amber-300 text-xs font-mono whitespace-nowrap overflow-hidden text-ellipsis">{{ loadTimingShown }}</div>
      <!-- separate boxes: every line is its own box without gaps; a line is at least as wide as the lines
           below it (their invisible copies reserve the width), so a long file name does not stretch the shorter lines -->
      <!-- invisible copy of the lines: measures their natural widths (the first line narrower than the
           second one => the tooltip is drawn as one block) -->
      <div ref="infoTipMeasureEl" class="absolute left-0 top-0 -z-10 invisible whitespace-nowrap text-xs font-mono pointer-events-none" aria-hidden="true">
        <span v-for="(line, i) in infoTipLines" :key="i" class="inline-block"><template v-for="(part, k) in line.split(VIEWPORT_LOCK_MARK)" :key="k"><IconLock v-if="k > 0" class="inline-block w-3 h-3 -mt-0.5 align-middle" />{{ part }}</template></span>
      </div>
      <div v-if="config.settings.infoTipSeparateBoxes === true && !infoTipFirstNarrower" class="max-w-full flex flex-col items-start">
        <div v-for="(line, i) in infoTipLines" :key="i" :class="infoTipLines.length === 1 ? 'py-1' : (i === 0 || i === infoTipLines.length - 1) ? 'py-[2px]' : 'py-0'"
          class="max-w-full px-2 bg-black/70 text-white text-xs font-mono first:rounded-t last:rounded-b">
          <div class="whitespace-nowrap overflow-hidden text-ellipsis"><template v-for="(part, k) in line.split(VIEWPORT_LOCK_MARK)" :key="k"><IconLock v-if="k > 0" class="inline-block w-3 h-3 -mt-0.5 align-middle" />{{ part }}</template></div>
          <div class="h-0 overflow-hidden invisible" aria-hidden="true">
            <div v-for="(below, j) in infoTipLines.slice(i + 1)" :key="j" class="whitespace-nowrap"><template v-for="(part, k) in below.split(VIEWPORT_LOCK_MARK)" :key="k"><IconLock v-if="k > 0" class="inline-block w-3 h-3 -mt-0.5 align-middle" />{{ part }}</template></div>
          </div>
        </div>
      </div>
      <!-- original look: one block -->
      <div v-else class="max-w-full px-2 py-1 rounded bg-black/70 text-white text-xs font-mono">
        <div v-for="(line, i) in infoTipLines" :key="i" class="whitespace-nowrap overflow-hidden text-ellipsis"><template v-for="(part, k) in line.split(VIEWPORT_LOCK_MARK)" :key="k"><IconLock v-if="k > 0" class="inline-block w-3 h-3 -mt-0.5 align-middle" />{{ part }}</template></div>
      </div>
    </div>

    <div
      v-if="loadTimingShown && infoTipLines.length === 0"
      class="absolute left-2 top-2 z-[60] max-w-[95%] px-2 py-1 rounded bg-black/70 text-amber-300 text-xs font-mono whitespace-nowrap overflow-hidden text-ellipsis pointer-events-none select-none"
    >{{ loadTimingShown }}</div>

    <!-- Loading overlay -->
    <transition name="fade">
      <div
        v-if="isLoading && !showInlineLoading && Number(fileType) !== 3"
        class="absolute inset-0 bg-base-100/50 flex items-center justify-center z-50 rounded-box"
      >
        <span class="loading loading-dots text-primary"></span>
      </div>
    </transition>

    <transition name="fade">
      <div
        v-if="isLoading && showInlineLoading && Number(fileType) !== 3"
        class="absolute left-2.5 bottom-2.5 z-50 pointer-events-none"
      >
        <span class="loading loading-spinner loading-xs text-primary/70"></span>
      </div>
    </transition>

    <transition name="fade">
      <div v-if="upscalePending && !offlinePreview" class="absolute left-4 bottom-4 z-60 flex items-center gap-2 rounded-box bg-base-100/70 px-3 py-2 text-sm shadow pointer-events-none" aria-live="polite">
        <span class="loading loading-spinner loading-xs text-primary/70"></span>
        <span>{{ $t('image_viewer.upscale_working') }}</span>
      </div>
    </transition>

    <div v-if="Number(fileType) === 3 && !offlinePreview" data-raw-preview-controls class="absolute left-4 bottom-4 z-60 flex items-center gap-2" @click.stop @dblclick.stop @mousedown.stop>
      <div class="inline-flex h-10 items-center gap-1 rounded-box bg-base-100/70 px-2 shadow" role="group" aria-label="RAW">
        <span class="px-1 text-sm font-medium">RAW</span>
        <button
          v-for="{ mode, icon } in rawPreviewButtons"
          :key="mode"
          type="button"
          class="inline-flex size-8 items-center justify-center rounded-box text-base-content/70 enabled:hover:bg-base-content/10 disabled:opacity-30 cursor-pointer"
          :class="{ 'bg-primary/15 text-primary': effectiveRawSource === mode }"
          :title="t(`settings.raw.source_${mode}`)"
          :aria-label="t(`settings.raw.source_${mode}`)"
          :aria-pressed="effectiveRawSource === mode"
          :disabled="rawModeDisabled(mode)"
          @click.stop="selectRawMode(mode)"
        >
          <span v-if="rawLoadingVisible && rawRequestPending && !rawModeDisabled(mode) && rawModeSource === mode && !requestedRawOptions.preferPair" class="loading loading-spinner loading-xs" aria-hidden="true"></span>
          <component v-else :is="icon" class="size-5" aria-hidden="true" />
        </button>
      </div>
      <button v-if="rawPairLabel && config.settings.groupRawJpegPairs" 
        class="inline-flex h-10 items-center rounded-box px-3 bg-base-100/70 hover:bg-base-100 text-sm font-medium shadow transition-colors cursor-pointer focus:outline-none"
        :class="effectiveRawSource === 'pair' ? 'text-primary hover:text-primary' : 'text-base-content/70 hover:text-base-content'" :aria-pressed="effectiveRawSource === 'pair'" :title="t('settings.raw.show_pair', { format: rawPairLabel })" @click.stop="selectRawPair">{{ rawPairLabel }}</button>
    </div>

    <!-- Error overlay -->
    <transition name="fade">
      <div v-if="loadError" class="absolute inset-0 bg-base-100/50 flex items-center justify-center z-50 rounded-box">
        <div class="h-full flex flex-col items-center justify-center text-base-content/30">
          <IconError class="w-8 h-8 mb-2" />
          <span>{{ $t(offlinePreview ? 'tooltip.not_found.files' : 'image_viewer.failed') }}</span>
        </div>
      </div>
    </transition>

    <!-- main image -->
    <TransitionGroup :name="transitionName" @after-leave="handleTransitionEnd">
      <div 
        v-for="(src, index) in imageSrc"
        v-show="activeImage === index"
        :key="`img-${imageFilePath[index] || 'empty'}-${index}`"
        class="slide-wrapper absolute inset-0 w-full h-full pointer-events-none overflow-hidden"
      >
        <img
          ref="activeImageEl"
          :src="src"
          :class="cursorHidden ? 'cursor-none' : isGrabbing ? (isDraggingImage ? 'cursor-grabbing' : 'cursor-grab') : 'cursor-default'"
          :style="getImageStyle(index)"
          draggable="false"
          @load="handleSlotLoad(index, $event)"
          @mousedown="handleImageMouseDown"
          @mousemove="handleImageMouseMove"
          @mouseup="handleImageMouseUp"
          @mouseleave="handleImageMouseLeave"
          @dblclick.stop="onImageDblClick"
          @contextmenu.prevent.stop="$emit('context-menu', $event)"
        />
        <!-- Result of the external upscaler: same box and transform as the photo, a bitmap with several times the pixels. -->
        <div v-if="upscaleLayer && upscaleLayer.path === imageFilePath[index]"
          :style="{ ...getImageStyle(index), imageRendering: 'auto', willChange: 'auto', backfaceVisibility: 'visible', pointerEvents: 'none', backgroundColor: 'transparent', backgroundImage: 'none' }" aria-hidden="true">
          <img :ref="setUpscaleImgEl" :src="upscaleLayer.url" draggable="false" class="absolute left-0 top-0 h-full w-full"
            :style="{ maxWidth: 'none', opacity: upscaleShown ? 1 : 0, transition: 'opacity 0.25s ease-out' }"
            @load="onUpscaleLoad" />
          <!-- The result reduced to the size on screen (good filter): the browser scales the big bitmap down with a
               simple filter, which makes moiré on fine patterns when it is much smaller than the result. -->
          <canvas :ref="setUpscaleCanvasEl" v-show="upscaleReduced.visible.value" class="absolute left-0 top-0 h-full w-full"
            :style="{ opacity: upscaleShown ? 1 : 0 }" />
        </div>
        <!-- Tiled mode (huge JPEG): the visible part decoded by the backend, over the preview. -->
        <!-- The layer stays mounted while the photo is tiled: a layer inserted in the middle of the
             0.3 s zoom transition would appear at its final transform while the preview is still moving. -->
        <div v-if="index === activeImage && tileLayerMounted(index)"
          :style="{ ...getImageStyle(index), willChange: 'auto', backfaceVisibility: 'visible', pointerEvents: 'none', backgroundColor: 'transparent', backgroundImage: 'none' }" aria-hidden="true">
          <!-- One <img> per tile (keyed by src): a new tile is decoded invisibly on top, and the previous one stays
               in its own geometry until it is ready, so a src swap never shows an old bitmap in a new box. -->
          <img v-for="t in tileRenderList" :key="t.src" :src="t.src" draggable="false"
            :style="{ ...tileOverlayImgStyle(index, t), opacity: tileLayerVisible(t) ? 1 : 0 }"
            @load="onTileImgLoad($event, t)" />
        </div>
        <!-- AF areas share the image buffer's layout and outer transition. -->
        <div v-if="showAfAreas && !loadError && index === activeImage && imageFilePath[index] === filePath"
          class="absolute inset-0 pointer-events-none overflow-hidden" aria-hidden="true">
          <div :style="{ ...getImageStyle(index), pointerEvents: 'none', filter: 'none', backgroundColor: 'transparent', backgroundImage: 'none' }">
            <div v-for="(region, regionIndex) in afAreas" :key="regionIndex"
              class="absolute box-border"
              :style="{
                left: `${region.x * 100}%`, top: `${region.y * 100}%`,
                width: `${region.width * 100}%`, height: `${region.height * 100}%`,
                border: `${2 / (scale[index] * layoutShrink(index))}px solid ${region.focused === true ? '#22c55e' : region.focused === false ? '#ef4444' : '#94a3b8'}`,
              }" />
          </div>
        </div>
      </div>
    </TransitionGroup>

    <!-- Faces Overlay -->
    <div 
      v-if="showFaceOverlay && faces.length > 0 && !isDraggingImage && !isSlideShow"
      class="absolute inset-0 w-full h-full pointer-events-none overflow-hidden"
    >
      <div
        class="absolute"
        :style="{
          width: `${imageSize[activeImage].width}px`,
          height: `${imageSize[activeImage].height}px`,
          transform: `translate(${position[activeImage].x}px, ${position[activeImage].y}px) 
                      scale(${scale[activeImage]}) 
                      rotate(${imageRotate[activeImage]}deg)`,
          transition: (!isDraggingImage || loupeAnimating) && !isFlicking && !noTransition && !isResizingContainer ? (isDraggingNavBox ? 'transform 0.2s ease-out' : (loupeAnimating ? 'transform 0.15s ease-out' : 'transform 0.3s ease-in-out')) : 'none',
        }"
      >
        <div
          v-for="face in faces"
          :key="face.id"
          v-show="face.person_id === libConfig.person.id"
          class="absolute group"
          :style="{
            left: `${face.bbox.x}px`,
            top: `${face.bbox.y}px`,
            width: `${face.bbox.width}px`,
            height: `${face.bbox.height}px`,
          }"
        >
          <!-- Corner: Top Left -->
          <div 
            class="absolute top-0 left-0 w-1/8 h-1/8 border-secondary/50 rounded-tl-lg"
            :style="{ 
              borderTopWidth: `${2 / scale[activeImage]}px`, 
              borderLeftWidth: `${2 / scale[activeImage]}px` 
            }"
          ></div>
          
          <!-- Corner: Top Right -->
          <div 
            class="absolute top-0 right-0 w-1/8 h-1/8 border-secondary/50 rounded-tr-lg"
            :style="{ 
              borderTopWidth: `${2 / scale[activeImage]}px`, 
              borderRightWidth: `${2 / scale[activeImage]}px` 
            }"
          ></div>

          <!-- Corner: Bottom Left -->
          <div 
            class="absolute bottom-0 left-0 w-1/8 h-1/8 border-secondary/50 rounded-bl-lg"
            :style="{ 
              borderBottomWidth: `${2 / scale[activeImage]}px`, 
              borderLeftWidth: `${2 / scale[activeImage]}px` 
            }"
          ></div>

          <!-- Corner: Bottom Right -->
          <div 
            class="absolute bottom-0 right-0 w-1/8 h-1/8 border-secondary/50 rounded-br-lg"
            :style="{ 
              borderBottomWidth: `${2 / scale[activeImage]}px`, 
              borderRightWidth: `${2 / scale[activeImage]}px` 
            }"
          ></div>

          <!-- Person Name Tag (Hover) -->
          <!-- <div 
            class="hidden group-hover:flex absolute left-1/2 -translate-x-1/2 
                   bg-black/60 backdrop-blur-sm text-white text-xs font-medium 
                   px-2 py-1 rounded shadow-sm whitespace-nowrap z-10 pointer-events-none"
            :style="{
              bottom: '100%',
              marginBottom: `${8 / scale[activeImage]}px`,
              transform: `translateX(-50%) scale(${1 / scale[activeImage]})`,
              transformOrigin: 'bottom center',
            }"
          >
            {{ face.person_id ? `Person ${face.person_id}` : 'Unknown' }}
          </div> -->
        </div>
      </div>
    </div>

    <!-- Navigator view -->
    <transition name="fade">
      <div v-if="showNavigator" class="absolute right-4 bottom-4 z-20"
        :style="{ width: `${navContainerSize.width}px`, height: `${navContainerSize.height}px` }">
      <ImageNavigator
        class="h-full w-full outline outline-gray-50 shadow-lg shadow-gray-500"
        :style="{ width: `${navContainerSize.width}px`, height: `${navContainerSize.height}px` }"
        :source="displayThumbnailSrc || getThumbUrl(props.fileId, false, config.settings.thumbnailSize, props.fileVersion)"
        :viewport="navigatorViewport"
        :sharpness="config.settings.navigatorSharpnessGrid"
        @mouseenter="pauseNavigatorAutoHide"
        @mouseleave="resetNavigatorAutoHide"
        @navigate="navigateImage"
        @zoom="zoomNavigator"
        @toggle-fit="toggleZoomFit"
        @dragging="isDraggingNavBox = $event"
      />
      </div>
    </transition>

  </div>
</template>

<script setup lang="ts">
import { ref, shallowRef, toRaw, triggerRef, watch, onMounted, onBeforeUnmount, computed, nextTick } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { useUIStore } from '@/stores/uiStore';
import { config, libConfig } from '@/common/config';
import { zoomLocked } from '@/common/zoomLock';
import { standaloneViewer, standaloneMark, standaloneImageShown } from '@/common/standalone';
import { launchImageSrc, takeLaunchImage } from '@/common/standalonePreload';
import { BMP_PREVIEW_MAX_PIXELS, fitEdge, fitQuery, fullResolutionSrc, getFfmpegBackedPreviewExtensions, isExactPicture, isHybridPhoto, withQuery } from '@/common/hybridPreview';
import { normalizePanMode, PAN_FREE, PAN_VERTICAL } from '@/common/panBeyondEdges';
import { followViewport } from '@/common/viewportFollow';
import { parseLoadTimingFields, filterLoadTiming, parseInfoTipFields, formatZoomPercent, INFO_TIP_DEFAULT_LINE1, INFO_TIP_DEFAULT_LINE2, type InfoTipField } from '@/common/infoTip';
import { SIDEBAR, GESTURE_LOCK_THRESHOLD, HORIZONTAL_NAV_THRESHOLD, MOUSE_DRAG_NAV_THRESHOLD } from '@/common/constants';
import {
  getAssetSrc,
  getPreviewUrl,
  getFullPictureUrl,
  isFullPictureUrl,
  shouldUseBackendPreview,
  getFileExtension,
  getThumbUrl,
  getThumbnailDataUrl,
  getThumbnailDataUrlInflight,
  isWin,
  setThumbnailDataUrlInflight,
  formatTimestamp,
} from '@/common/utils';
import { getFacesForFile, getFileThumbById } from '@/common/api';
import { RawFace, Face } from '@/common/types';
import { rawDisplayKey, getRawDisplayOptions, appendRawDisplayParams, type RawPreviewSource, type RawDisplayOptions } from '@/common/rawDisplay';
import { useI18n } from 'vue-i18n';
import { useToast } from '@/common/toast';
import { createDragPreview, isWindowDragEdge, startNativeFileDrag } from '@/common/nativeDrag';
import { getSavedViewport, setSavedViewport, removeSavedViewport, setViewportLocked, type SavedViewport } from '@/common/savedViewports';
import { announceUpscaleLevel } from '@/common/upscaleBadges';
import { isUpscalablePath, upscalerConfigured, upscalerHasQualityModel, upscalerQualityModels, upscalerModelLabel, getLastUpscalerModel, setLastUpscalerModel, getUpscaleChoice, setUpscaleChoice, forgetUpscaleChoice, getUpscalerSettings, UPSCALER_SETTING_KEYS } from '@/common/upscaler';

import { checkFileAccessibility, setPngAlphaBackground } from '@/common/api';
import { setFileAccessibility } from '@/common/availability';
import { IconError, IconBrightness, IconEmbedded, IconRender, IconLock } from '@/common/icons';
import ImageNavigator from '@/components/ImageNavigator.vue';

const { t } = useI18n();
const toast = useToast();
// Props
const props = defineProps({
  showAfAreas: { type: Boolean, default: false },
  afAreaFeedbackRequest: { type: Object, default: null },
  originalUnavailable: { type: Boolean, default: false },
  filePath: {
    type: String,
    required: false,
  },
  nextFilePath: {
    type: String,
    default: '',
  },
  // Paths of nearby images in preload priority order (next first, then previous).
  neighborFilePaths: {
    type: Array as () => Array<string | { path: string; id?: number; version?: number }>,
    default: () => [],
  },
  rotate: {
    type: Number,
    default: 0,
  },  
  isZoomFit: {
    type: Boolean,
    default: false,
  },
  isSlideShow: {
    type: Boolean,
    default: false,
  },
  // Image Viewer / Standalone Viewer only: hide the mouse cursor after it rests for a moment (setting hideCursorIdle).
  hideCursorWhenIdle: {
    type: Boolean,
    default: false,
  },
  slideShowTransitionMode: {
    type: Number,
    default: 0,
  },
  fileId: {
    type: Number,
    required: false,
  },
  fileType: {
    type: Number,
    default: 1,
  },
  rawPairPath: {
    type: String,
    default: '',
  },
  fileVersion: {
    type: Number,
    default: 0,
  },
  fileAlbumId: {
    type: Number,
    default: 0,
  },
  // A favourite or rated photo: its fit preview on disk is never pruned.
  fileKeepPreview: {
    type: Boolean,
    default: false,
  },
  // Image Viewer window only: Save Viewport also carries the viewport to the following images.
  allowViewportFollow: {
    type: Boolean,
    default: false,
  },
  fileSize: {
    type: Number,
    default: 0,
  },
  fileCreatedAt: {
    type: Number,
    default: 0,
  },
  fileBitDepth: {
    type: Number,
    default: 0,
  },
  imageWidth: {
    type: Number,
    default: 0,
  },
  imageHeight: {
    type: Number,
    default: 0,
  },
  thumbnailSrc: {
    type: String,
    default: '',
  },
  showThumbnailPlaceholder: {
    type: Boolean,
    default: false,
  },
  suppressAutoNavigator: { type: Boolean, default: false },
  showInlineLoading: {
    type: Boolean,
    default: false,
  },
});

const emit = defineEmits(['message-from-image-viewer', 'scale', 'update:isZoomFit', 'viewport-change', 'context-menu', 'saved-viewport-change', 'viewport-lock-change', 'upscale-change', 'loupe-change']);

type AfArea = { x: number; y: number; width: number; height: number; focused: boolean | null };
const afAreas = ref<AfArea[]>([]);
let afAreaRequest = 0;
let afAreaTimer: ReturnType<typeof setTimeout> | undefined;
let afAreaBusy = false;
let pendingAfArea: { request: number; filePath: string; notify: boolean } | null = null;
const loadAfAreas = async () => {
  if (afAreaBusy || !pendingAfArea) return;
  const target = pendingAfArea;
  pendingAfArea = null;
  afAreaBusy = true;
  try {
    const regions = await invoke<AfArea[]>('get_af_areas', { filePath: target.filePath });
    if (target.request === afAreaRequest) {
      afAreas.value = regions;
      if (target.notify && regions.length === 0) {
        toast.info(t('image_viewer.af_unavailable'), { placement: 'bottom-right' });
      }
    }
  } catch {
    // Unsupported or unreadable metadata must never interrupt image viewing.
  } finally {
    afAreaBusy = false;
    // Only the latest settled image may follow an in-flight request.
    if (pendingAfArea) void loadAfAreas();
  }
};
watch(() => [props.showAfAreas, props.filePath, props.fileVersion, props.originalUnavailable, props.afAreaFeedbackRequest], (_values, previousValues) => {
  const request = ++afAreaRequest;
  clearTimeout(afAreaTimer);
  pendingAfArea = null;
  afAreas.value = [];
  if (!props.showAfAreas || !props.filePath || props.originalUnavailable) return;
  const filePath = props.filePath;
  const feedback = props.afAreaFeedbackRequest;
  const notify = Boolean(previousValues && feedback && feedback !== previousValues[4]
    && feedback.filePath === filePath && feedback.fileVersion === props.fileVersion);
  // Holding an arrow key must not launch an unbounded number of RAW parses.
  afAreaTimer = setTimeout(() => {
    pendingAfArea = { request, filePath, notify };
    void loadAfAreas();
  }, 120);
}, { immediate: true });
onBeforeUnmount(() => {
  ++afAreaRequest;
  clearTimeout(afAreaTimer);
  pendingAfArea = null;
});

const uiStore = useUIStore();

// container
const container = ref(null);
// Stages of the first photo for the start-up log of the standalone viewer (used by the watcher that runs during the setup).
let firstImageMarked = false;
let firstImageReadyMarked = false;
const containerSize = ref({ width: 0, height: 0 });
const containerPos = ref({ x: 0, y: 0 });
const isZoomFit = ref(props.isZoomFit);     // Zoom to fit image in container

// image
const activeImage = ref(1);                 // which image is active (0 or 1)
const imageSrc = ref(['', '']);             // image source
const imageFilePath = ref(['', '']);        // source file path for each buffer image
const position = shallowRef([{ x: 0, y: 0 }, { x: 0, y: 0 }]); // Image position (top-left corner)
const scale = ref([1, 1]);                  // Image scale (zoom level)
const minScale = ref(0.1);                    // Minimum zoom level
const maxScale = ref(10);                   // Maximum zoom level
// 100 % = one real pixel of the picture per screen pixel. With an upscaled result on screen the picture is the
// upscaled one (several times the pixels of the photo), so 100 % is a proportionally larger scale of the photo.
const getActualSizeScale = () => (upscaledView.value?.factor || 1) / (window.devicePixelRatio || 1);
const getDisplayScale = (scaleValue: number) => scaleValue * (window.devicePixelRatio || 1);
const imageRotate = ref([0, 0]);            // Image rotation
const imageNaturalSize = ref([{ width: 0, height: 0 }, { width: 0, height: 0 }]);
const imageSize = ref([{ width: 0, height: 0 }, { width: 0, height: 0 }]);       // actual image size
const imageSizeRotated = ref([{ width: 0, height: 0 }, { width: 0, height: 0 }]); // image size after rotation

const isDraggingImage = ref(false);         // Dragging state
const isFlicking = ref(false);              // Coasting after a quick flick of the dragged photo

// Saved viewport (per-file zoom + position) state; see savedViewports.ts
const hasSavedViewport = ref(false);
// Viewport lock: protects the shown viewport (zoom + position) against accidental changes. It is stored
// with the saved viewport of the file (so it survives closing the viewer and the app); in the standalone
// viewer, which has no saved viewports, it only lasts while the image is shown.
const viewportLocked = ref(false);
// Lock mode (setting): 0 = zoom / pan input is blocked; 1 = input stays free, but the locked viewport is
// neither saved nor carried on, so every temporary change is dropped when the photo is changed.
const viewportInputBlocked = computed(() => viewportLocked.value && config.settings.viewportLockMode !== 1);
let lockedSnapshot: { scale: number; normX: number; normY: number } | null = null;   // standalone viewer only
watch(viewportLocked, (value) => emit('viewport-lock-change', value), { immediate: true });
// Upscaled result of a small photo (external program, see the upscale block near the end of the script).
type UpscaleLayer = { path: string; url: string; quality: boolean; model: string; width: number; height: number };   // quality: made by a manual (better) model; model: the {model} that made it; width/height: pixels of the result (known once decoded)
const upscaleLayer = ref<UpscaleLayer | null>(null);
const upscaleShown = ref(false);          // the result is decoded and fades in
const upscalePending = ref(false);        // the program is working on the current photo
const upscaleBoost = computed(() => !!upscaleLayer.value && upscaleLayer.value.path === props.filePath);
// Pixels of the upscaled result on screen, and how many times it has more pixels than the photo (null = none shown).
const upscaledView = computed(() => {
  const layer = upscaleLayer.value;
  if (!layer || !upscaleShown.value || layer.width <= 0 || layer.path !== imageFilePath.value[activeImage.value]) return null;
  const original = imageSizeRotated.value[activeImage.value];
  if (!original?.width) return null;
  return { width: layer.width, height: layer.height, factor: layer.width / original.width };
});
const VIEWPORT_LOCK_MARK = '\uE000';   // placeholder for the lock icon inside the info tooltip text
let skipNextZoomFitWatch = false;
// Non-null while the displayed image comes from a saved viewport; holds the
// zoom-fit mode that was active before the restore.
let zoomFitBeforeRestore: boolean | null = null;

const isGrabbing = ref(false);              // Grabbing state
const navigatorAutoVisible = ref(true);
const showNavigator = computed(() =>
  config.settings.navigatorViewMode === 1
  || (config.settings.navigatorViewMode === 0 && !props.suppressAutoNavigator && isGrabbing.value && navigatorAutoVisible.value)
  // 3: with the mouse cursor - shown (when zoomed in) while the cursor is visible, hidden together with it
  || (config.settings.navigatorViewMode === 3 && !props.suppressAutoNavigator && isGrabbing.value && !cursorHidden.value)
  // 4: always shown while the photo is zoomed in beyond fit to screen (larger than the window), no auto-hide
  || (config.settings.navigatorViewMode === 4 && !props.suppressAutoNavigator && isGrabbing.value)
  // 5: always shown above the zoom threshold (percent of fit to width), below it like Auto
  || (config.settings.navigatorViewMode === 5 && !props.suppressAutoNavigator && isGrabbing.value && (navigatorAboveThreshold.value || navigatorAutoVisible.value))
);
// Mode 5: the zoom is above the threshold. Switched on at the threshold and off 5 points below it, so the navigator
// does not flicker while zooming around the threshold. A photo in portrait orientation (taller than wide, after
// rotation) is mostly seen with its whole width and moved up and down: there the visible part of its area decides
// (shown below its own threshold, hidden again 5 points above it).
const navigatorAboveThreshold = ref(false);
const NAVIGATOR_THRESHOLD_HYSTERESIS = 5;   // percent of fit to width
function navigatorThresholdPercent(): number {
  const value = Number(config.settings.navigatorZoomThreshold);
  return Number.isFinite(value) && value > 0 ? value : 125;
}
function navigatorPortraitThresholdPercent(): number {
  const value = Number(config.settings.navigatorPortraitVisibleThreshold);
  return Number.isFinite(value) && value > 0 ? value : 50;
}
function updateNavigatorThreshold() {
  if (config.settings.navigatorViewMode !== 5) { navigatorAboveThreshold.value = false; return; }
  const fitWidth = getFitWidthScale();
  const current = scale.value[activeImage.value];
  if (!(fitWidth > 0) || !(current > 0)) { navigatorAboveThreshold.value = false; return; }
  const rotated = imageSizeRotated.value[activeImage.value];
  const container = containerSize.value;
  if (rotated.height > rotated.width && container.height > 0) {
    const shownW = rotated.width * current, shownH = rotated.height * current;
    const visible = Math.min(1, container.width / shownW) * Math.min(1, container.height / shownH) * 100;
    const limit = navigatorPortraitThresholdPercent();
    if (visible <= limit + 1e-6) navigatorAboveThreshold.value = true;
    else if (visible > limit + NAVIGATOR_THRESHOLD_HYSTERESIS) navigatorAboveThreshold.value = false;
    return;
  }
  const percent = current / fitWidth * 100;
  const threshold = navigatorThresholdPercent();
  if (percent >= threshold - 1e-6) navigatorAboveThreshold.value = true;
  else if (percent < threshold - NAVIGATOR_THRESHOLD_HYSTERESIS) navigatorAboveThreshold.value = false;
}
let navigatorAutoHideTimer: ReturnType<typeof setTimeout> | null = null;
const isResizingContainer = ref(false);
let resizeTransitionFrame = 0;
const noTransition = ref(false);            // Disable transition temporarily
const lastMousePosition = ref({ x: 0, y: 0 }); // Last mouse position for drag calculations
const mousePosition = ref({ x: 0, y: 0 });  // Current mouse position
// Mouse cursor hidden after it has rested for a moment over the viewer (setting hideCursorIdle).
const cursorHidden = ref(false);
const HIDE_CURSOR_DELAY_MS = 2000;
let cursorHideTimer: ReturnType<typeof setTimeout> | null = null;
let lastPointerScreen = { x: NaN, y: NaN };

function clearCursorHideTimer() {
  if (cursorHideTimer) { clearTimeout(cursorHideTimer); cursorHideTimer = null; }
}

function showViewerCursor() {
  cursorHidden.value = false;
  clearCursorHideTimer();
}

function armCursorHide() {
  clearCursorHideTimer();
  if (!props.hideCursorWhenIdle || config.settings.hideCursorIdle === false) return;
  cursorHideTimer = setTimeout(() => {
    cursorHideTimer = null;
    // Not while the photo is being dragged: look again a moment later.
    if (isDraggingImage.value) { armCursorHide(); return; }
    cursorHidden.value = true;
  }, HIDE_CURSOR_DELAY_MS);
}

function onViewerPointerMove(event: MouseEvent) {
  // The browser repeats a mouse move with the same position after layout changes; that is not a real move.
  if (event.screenX === lastPointerScreen.x && event.screenY === lastPointerScreen.y) return;
  lastPointerScreen = { x: event.screenX, y: event.screenY };
  cursorHidden.value = false;
  armCursorHide();
}

function onViewerPointerLeave() {
  lastPointerScreen = { x: NaN, y: NaN };
  showViewerCursor();
}

watch(() => [config.settings.hideCursorIdle, props.hideCursorWhenIdle], ([on, allowed]) => {
  if (on === false || !allowed) showViewerCursor();
});

onBeforeUnmount(() => clearCursorHideTimer());

let pointerInsideImage = false;             // cursor currently over the viewer (set by mouse move / leave)
const mouseDragNavDeltaX = ref(0);
const mouseDragNavDeltaY = ref(0);
const mouseDragNavTriggered = ref(false);

const faces = ref<any[]>([]); // Store faces for the current image
const showFaceOverlay = computed(() =>
  config.settings.face.enabled && config.main.sidebarIndex === SIDEBAR.PERSON
);

let animationFrameId: number | null = null;
const latestMouseEvent = ref<MouseEvent | null>(null);

// macOS touchpad wheel - accumulate delta values until they reach a threshold
let wheelDeltaAccumulator = 0;
let wheelThreshold = 10;
// Improved gesture handling for touchpad
const gestureType = ref<'none' | 'zoom' | 'nav'>('none');
let horizontalDeltaAccumulator = 0;
let verticalDeltaAccumulator = 0;
let gestureResetTimeout: NodeJS.Timeout | null = null;
let hasNavigatedThisGesture = false;
let lastDeltaX = 0;

const isWheelZooming = ref(false);
let wheelZoomTimeout: NodeJS.Timeout | null = null;

// Touchpad detection - sticky once detected
let isTouchpadDevice = false;

// Touchscreen gesture state
const activeTouchPointers = new Map<number, { x: number; y: number }>();
let pinchStartDistance = 0;
let pinchStartScale = 1;
let pinchCenter = { x: 0, y: 0 };
let isPinching = false;
// Single-finger pan
let panPointerId: number | null = null;
let panLastPos = { x: 0, y: 0 };
// Single-finger swipe navigation (only used when image fits / cannot pan)
let touchSwipeStart = { x: 0, y: 0 };
let touchSwipeTriggered = false;
// Suppresses synthesized mouse events while any touch is active so the
// existing mouse drag handler doesn't double-pan with our pointer logic.
const isTouchActive = ref(false);

// Swipe state
const navDirection = ref<'next' | 'prev' | ''>('');
const isSliding = computed(() => {
  if (props.isSlideShow) {
    return props.slideShowTransitionMode === 0;
  }
  return navDirection.value !== '';
});
const transitionName = computed(() => {
  if (props.isSlideShow) {
    if (props.slideShowTransitionMode === 1) return 'slideshow-fade';
    if (props.slideShowTransitionMode === 2) return '';
    return 'slide-next';
  }
  if (navDirection.value) {
    return navDirection.value === 'next' ? 'slide-next' : 'slide-prev';
  }
  return '';
});

// A slot shows the transparency colour only once its pixels are decoded; before
// that it shows the "unloaded photo" colour so the two are never confused.
const slotDecoded = ref<boolean[]>([false, false]);
function handleSlotLoad(index: number, event: Event) {
  const el = event.target as HTMLImageElement | null;
  if (!el) return;
  const key = imageFilePath.value[index];
  const done = () => {
    if (imageFilePath.value[index] === key) slotDecoded.value[index] = true;
    if (!firstImageMarked) { firstImageMarked = true; standaloneMark('first image decoded'); }
  };
  el.decode().then(done, done);
}

// Waits until the element of the hidden slot has its picture. It normally takes the one that is loaded already (then there is
// nothing to wait for); if the browser loads it again, switching the slots at once would show an empty (black) screen.
async function slotPictureReady(src: string) {
  await nextTick();
  const elements: HTMLImageElement[] = [activeImageEl.value].flat().filter(Boolean);
  const el = elements.find((element) => element.getAttribute('src') === src);
  if (!el || (el.complete && el.naturalWidth > 0)) return;
  await Promise.race([el.decode().catch(() => {}), new Promise<void>((resolve) => setTimeout(resolve, 1500))]);
}

// A will-change: transform layer keeps the highest raster scale it has had, so after a zoom to 100 %
// a huge photo at fit would be rasterised at full size (160 MP+ of tiles: black blocks, vanishing overlays).
const isHugeLayout = (index: number) => imageSize.value[index].width * imageSize.value[index].height >= 60_000_000;
// Chrome cannot rasterise a layout box wider/taller than ~20 000 px smoothly (stutter, black areas while
// the 0.3 s zoom animation runs). For such photos the box is drawn smaller and the scale is raised by the
// same factor; the transform below keeps the picture exactly where it was. All zoom/position maths keeps
// using the full-size layout (imageSize), only the rendered element differs.
const LAYOUT_CAP_TRIGGER = 16_000;  // boxes with a longer edge are shrunk ...
const LAYOUT_CAP_EDGE = 8_000;      // ... to this longest edge
const layoutShrink = (index: number) => {
  const { width, height } = imageSize.value[index];
  const longest = Math.max(width, height);
  return longest > LAYOUT_CAP_TRIGGER ? longest / LAYOUT_CAP_EDGE : 1;
};
// Checkerboard behind transparent pixels (Settings > Viewer); only photos the browser decodes itself keep
// their alpha, big PNG / TIFF / PSD come from the backend already flattened over the solid colour.
const checkerOn = computed(() => config.settings.transparencyChecker === true);
const checkerA = computed(() => String(config.settings.transparencyCheckerA || '#ffffff'));
const checkerB = computed(() => String(config.settings.transparencyCheckerB || '#cccccc'));
const checkerSize = computed(() => Math.min(64, Math.max(2, Number(config.settings.transparencyCheckerSize) || 8)));
const getImageStyle = (index: number) => {
  const size = imageSize.value[index];
  const pixelated = pixelatedMain(index);
  const k = layoutShrink(index);
  // Box of size/k scaled about its centre by s*k; the translation compensates the moved centre.
  const comp = 1 - 1 / k;
  let tx = position.value[index].x + (size.width / 2) * comp;
  let ty = position.value[index].y + (size.height / 2) * comp;
  // At 1:1 (one photo pixel = one screen pixel) the picture must sit on whole screen pixels: a half-pixel
  // position (e.g. an odd-sized photo centred in a window of odd leftover size) makes the browser blend
  // every pixel with its neighbours and the photo looks blurred. Snap the top-left corner to the pixel grid.
  const dpr = window.devicePixelRatio || 1;
  const turn = ((imageRotate.value[index] % 360) + 360) % 360;
  if (k === 1 && turn % 90 === 0 && Math.abs(scale.value[index] * dpr - 1) < 0.001) {
    const sideways = turn % 180 !== 0;
    const halfW = (sideways ? size.height : size.width) * scale.value[index] / 2;
    const halfH = (sideways ? size.width : size.height) * scale.value[index] / 2;
    const left = containerPos.value.x + tx + size.width / 2 - halfW;   // screen position of the visible top-left corner
    const top = containerPos.value.y + ty + size.height / 2 - halfH;
    tx += Math.round(left * dpr) / dpr - left;
    ty += Math.round(top * dpr) / dpr - top;
  }
  return {
  position: 'absolute',
  // RAW placeholders and full previews can have different intrinsic sizes.
  // Use the same layout box as the centering, zoom and rotation calculations.
  width: `${size.width / k}px`,
  height: `${size.height / k}px`,
  maxWidth: 'none', // Override Tailwind's img max-width: 100%; zoom handles fitting.
  // Pixelated mode: the original enlarged beyond 100 % shows hard pixel edges (tiles do the same in tileOverlayImgStyle).
  imageRendering: pixelated ? 'pixelated' : undefined,
  transform: `translate3d(${tx}px, ${ty}px, 0)
              scale(${scale.value[index] * k})
              rotate(${imageRotate.value[index]}deg)`,
  transition: !isSliding.value && (!isDraggingImage.value || loupeAnimating.value) && !isFlicking.value && !noTransition.value && !isResizingContainer.value && !isWheelZooming.value
    ? (isDraggingNavBox.value ? 'transform 0.2s ease-out' : (loupeAnimating.value ? 'transform 0.15s ease-out' : 'transform 0.3s ease-in-out'))
    : 'none',
  // A layer promoted with will-change: transform is rasterised once and then only scaled by the GPU (bilinear), which
  // ignores image-rendering: the pixelated picture would stay smooth. Without the hint the browser rasterises it again
  // at the zoom shown, with hard pixel edges (the tile layer does the same).
  willChange: isHugeLayout(index) || pixelated ? 'auto' : 'transform',
  backfaceVisibility: isHugeLayout(index) || pixelated ? 'visible' : 'hidden',
  pointerEvents: 'auto',
  // Visible only through transparent pixels (PNG, PSD, TIFF ...).
  backgroundColor: slotDecoded.value[index]
    ? (checkerOn.value ? checkerB.value : (config.settings.transparencyColor || '#5a5a5a'))
    : (config.settings.loadingBackgroundColor || '#000000'),
  // Checkerboard with squares of a fixed size on the screen: the element is scaled by scale*k, so the
  // pattern is drawn at size / (scale*k) layout pixels.
  ...(checkerOn.value && slotDecoded.value[index]
    ? {
        backgroundImage: `conic-gradient(${checkerA.value} 25%, ${checkerB.value} 0 50%, ${checkerA.value} 0 75%, ${checkerB.value} 0)`,
        backgroundSize: `${(checkerSize.value * 2) / Math.max(0.0001, scale.value[index] * k)}px ${(checkerSize.value * 2) / Math.max(0.0001, scale.value[index] * k)}px`,
      }
    : {}),
  filter: adjustmentStyle.value(index === activeImage.value ? imageSrc.value[activeImage.value] : imageSrc.value[index]),
  };
};
// loading and error overlays
const isLoading = ref(false);
const loadError = ref(false);
const offlinePreview = ref(false);
let loadingTimeout: NodeJS.Timeout | null = null;

// Show the RAW spinner only after loading has persisted for a moment, so fast
// loads don't flash it. Resets immediately when loading finishes.
const rawLoadingVisible = ref(false);
const currentLoadingId = ref(0);
let rawLoadingTimer: ReturnType<typeof setTimeout> | null = null;
watch([isLoading, currentLoadingId], ([loading]) => {
  if (rawLoadingTimer) { clearTimeout(rawLoadingTimer); rawLoadingTimer = null; }
  rawLoadingVisible.value = false;
  if (loading) {
    rawLoadingTimer = setTimeout(() => { rawLoadingVisible.value = true; rawLoadingTimer = null; }, 200);
  }
});

const activeImageEl = ref<HTMLImageElement | null>(null);
type LoadedImage = { src: string; naturalWidth: number; naturalHeight: number; layout?: { width: number; height: number }; img?: HTMLImageElement; perf?: { start: number; loaded: number; decoded: number }; raw?: { source: RawPreviewSource; unavailable: boolean; pair: string | null } };
const preloadCache = new Map<string, Promise<LoadedImage>>();
const rawOverride = ref<RawDisplayOptions | null>(null);
const rawSource = ref<RawPreviewSource>('');
const rawRequestPending = ref(false);
const rawSelectionVersion = ref(0);
const resolvedRawPairLabel = ref<string | null>(null);
const rawPairLabel = computed(() => resolvedRawPairLabel.value ?? (props.rawPairPath ? /\.(heic|heif|hif)$/i.test(props.rawPairPath) ? 'HEIC' : 'JPEG' : ''));
const rawEmbeddedUnavailable = ref(false);
const rawFullSize = ref(false);
let rawUpgradeFailed = false;
let rawUpgradeRetryAt = 0;
const rawViewerId = crypto.randomUUID();
let rawUpgradeTimer: ReturnType<typeof setTimeout> | null = null;
const requestedRawOptions = computed(() => rawOverride.value || getRawDisplayOptions());
// The RAW's own preview mode, independent of whether the paired JPEG/HEIC is
// the source currently on screen — the RAW button always shows this mode.
const rawModeSource = computed<'embedded' | 'rendered' | 'brightened'>(() => {
  const o = requestedRawOptions.value;
  const actual = rawSource.value;
  // While a mode switch is in flight, show the requested mode right away (the
  // spinner already signals loading) instead of waiting for the response.
  const switching = rawRequestPending.value && !!rawOverride.value;
  if (!switching && (actual === 'embedded' || actual === 'rendered' || actual === 'brightened')) {
    return actual;
  }
  if (o.mode === 'embedded' && !rawEmbeddedUnavailable.value) return 'embedded';
  return o.autoBright ? 'brightened' : 'rendered';
});
// Highlight the source confirmed by the preview response. A new file can
// fall back from embedded to rendered before its first preview is available.
const effectiveRawSource = rawSource;
const rawPreviewButtons = [
  { mode: 'embedded', icon: IconEmbedded },
  { mode: 'rendered', icon: IconRender },
  { mode: 'brightened', icon: IconBrightness },
] as const;
type RawMode = typeof rawPreviewButtons[number]['mode'];
const failedRawModes = ref(new Set<RawMode>());
function rawModeDisabled(mode: RawMode) {
  return failedRawModes.value.has(mode)
    || (mode === 'embedded' && (!rawSource.value || rawEmbeddedUnavailable.value));
}
function cycleRawPreview() {
  if (Number(props.fileType) !== 3 || props.originalUnavailable || offlinePreview.value || loadError.value) return false;
  if (rawRequestPending.value || isLoading.value) return true;

  const modes = rawPreviewButtons.filter(({ mode }) => !rawModeDisabled(mode));
  if (!modes.length) return true;
  const current = modes.findIndex(({ mode }) => mode === effectiveRawSource.value);
  const preferred = modes.find(({ mode }) => mode === rawModeSource.value);
  const next = current < 0 ? preferred ?? modes[0] : modes[(current + 1) % modes.length];
  selectRawMode(next.mode);
  return true;
}
function selectRawMode(mode: RawMode) {
  if (rawModeDisabled(mode) || (!rawRequestPending.value && effectiveRawSource.value === mode)) return;
  rawRequestPending.value = true;
  rawSelectionVersion.value++;
  rawOverride.value = { mode: mode === 'embedded' ? 'embedded' : 'rendered', autoBright: mode === 'embedded' ? getRawDisplayOptions().autoBright : mode === 'brightened', preferPair: false };
}
function selectRawPair() {
  if (rawSource.value === 'pair' && !rawRequestPending.value) return;
  rawRequestPending.value = true;
  rawSelectionVersion.value++;
  rawOverride.value = { ...requestedRawOptions.value, preferPair: true };
}
let rawAbortController: AbortController | null = null;
const rawObjectUrls = new Set<string>();
watch([() => props.filePath, () => props.fileVersion], () => {
  rawEmbeddedUnavailable.value = false;
  failedRawModes.value.clear();
}, { flush: 'sync' });
watch(() => props.filePath, () => {
  stopFlick();
  rawOverride.value = null;
  rawSource.value = '';
  resolvedRawPairLabel.value = null;
  rawRequestPending.value = false;
  rawFullSize.value = false;
}, { flush: 'sync' });
watch([rawDisplayKey, rawSelectionVersion, () => props.fileVersion, () => props.filePath], () => {
  rawFullSize.value = false;
  rawUpgradeFailed = false;
  rawUpgradeRetryAt = 0;
}, { flush: 'sync' });
watch(rawDisplayKey, () => { rawOverride.value = null; }, { flush: 'sync' });

async function loadRawImage(filePath: string, fullSize = false): Promise<LoadedImage> {
  rawAbortController?.abort();
  const controller = new AbortController();
  rawAbortController = controller;
  const url = new URL(getPreviewUrl(props.fileId, filePath, false, props.fileVersion));
  const options = requestedRawOptions.value;
  appendRawDisplayParams(url.searchParams, options);
  url.searchParams.set('rawViewerId', rawViewerId);
  if (fullSize) url.searchParams.set('rawFullSize', 'true');
  const response = await fetch(url.toString(), { signal: controller.signal });
  if (!response.ok) throw new Error('RAW preview failed');
  const blob = await response.blob();
  if (controller.signal.aborted) throw new Error('RAW preview cancelled');
  const src = URL.createObjectURL(blob);
  rawObjectUrls.add(src);
  try {
    const img = new Image();
    img.src = src;
    await img.decode();
    if (controller.signal.aborted) throw new Error('RAW preview cancelled');
    return { src, naturalWidth: img.naturalWidth, naturalHeight: img.naturalHeight, raw: {
      source: (response.headers.get('X-Raw-Source') || '') as RawPreviewSource,
      unavailable: response.headers.get('X-Raw-Embedded-Unavailable') === 'true',
      pair: options.preferPair ? response.headers.get('X-Raw-Pair') || '' : null,
    } };
  } catch (error) {
    URL.revokeObjectURL(src);
    rawObjectUrls.delete(src);
    throw error;
  }
}

watch(() => [scale.value[activeImage.value], rawSource.value, rawRequestPending.value, containerSize.value.width, containerSize.value.height], (current, previous) => {
  if (rawUpgradeTimer) clearTimeout(rawUpgradeTimer);
  if (rawUpgradeRetryAt && Date.now() >= rawUpgradeRetryAt
    && [0, 3, 4].some(index => current[index] !== previous[index])) {
    rawUpgradeFailed = false;
    rawUpgradeRetryAt = 0;
  }
  const index = activeImage.value;
  const natural = imageNaturalSize.value[index];
  const layout = imageSize.value[index];
  const pixelScale = scale.value[index] * (window.devicePixelRatio || 1);
  if (Number(props.fileType) !== 3 || !['rendered', 'brightened'].includes(rawSource.value)
    || rawFullSize.value || rawUpgradeFailed || rawRequestPending.value || isLoading.value
    || imageFilePath.value[index] !== props.filePath || props.originalUnavailable
    || (layout.width * pixelScale <= natural.width && layout.height * pixelScale <= natural.height)) return;
  const loadingId = currentLoadingId.value;
  const selectionVersion = rawSelectionVersion.value;
  const filePath = String(props.filePath);
  rawUpgradeTimer = setTimeout(async () => {
    rawUpgradeTimer = null;
    if (loadingId !== currentLoadingId.value || selectionVersion !== rawSelectionVersion.value || isLoading.value || rawRequestPending.value) return;
    rawRequestPending.value = true;
    try {
      const loaded = await loadRawImage(filePath, true);
      if (loadingId !== currentLoadingId.value || selectionVersion !== rawSelectionVersion.value) {
        URL.revokeObjectURL(loaded.src);
        rawObjectUrls.delete(loaded.src);
        return;
      }
      // A full-size render that fell back to the embedded preview must not
      // replace the sharper rendered preview or flip the user's selected mode.
      if (loaded.raw && loaded.raw.source !== 'rendered' && loaded.raw.source !== 'brightened') {
        URL.revokeObjectURL(loaded.src);
        rawObjectUrls.delete(loaded.src);
        rawUpgradeFailed = true;
        rawUpgradeRetryAt = Date.now() + 5000;
        return;
      }
      const slot = activeImage.value;
      const size = imageSize.value[slot];
      const previous = imageSrc.value[slot];
      const rotate = imageRotate.value[slot];
      // setImageSlot recomputes imageSizeRotated from props.rotate; preserve the
      // viewer's in-place rotation (and its rotated box) across the swap.
      const rotated = imageSizeRotated.value[slot];
      setImageSlot(slot, filePath, loaded.src, loaded.naturalWidth, loaded.naturalHeight, size.width, size.height);
      imageRotate.value[slot] = rotate;
      imageSizeRotated.value[slot] = rotated;
      if (loaded.raw) {
        rawSource.value = loaded.raw.source;
        rawEmbeddedUnavailable.value ||= loaded.raw.unavailable;
        rawFullSize.value = loaded.raw.source === 'rendered' || loaded.raw.source === 'brightened';
      }
      if (rawObjectUrls.delete(previous)) URL.revokeObjectURL(previous);
    } catch {
      if (loadingId === currentLoadingId.value && selectionVersion === rawSelectionVersion.value) {
        rawUpgradeFailed = true;
        rawUpgradeRetryAt = Date.now() + 5000;
        toast.warning(t('image_viewer.raw_render_unavailable'), { placement: 'bottom-right' });
      }
    } finally {
      if (loadingId === currentLoadingId.value && selectionVersion === rawSelectionVersion.value) rawRequestPending.value = false;
    }
  }, 150);
});

let resizeObserver: ResizeObserver | null = null;
const suppressViewportEmit = ref(false);
let warmImageTimeout: NodeJS.Timeout | null = null;
let warmImageIdleId: number | null = null;
const resolvedThumbnailSrc = ref('');
const resolvedThumbnailFileId = ref(0);
const displayThumbnailSrc = computed(() => props.thumbnailSrc || resolvedThumbnailSrc.value);

function waitForNextPaint() {
  return new Promise<void>((resolve) => {
    requestAnimationFrame(() => resolve());
  });
}

// Big lossless PNGs are decoded by the backend (Rust) and served in full resolution without compression (BMP),
// which WebView2 displays far faster than a 50-megapixel PNG.
// From how many megapixels (setting, 4 by default; the backend uses the same value).
const backendPngMinPixels = () => Math.max(0.5, Number(config.settings.pngBackendMinMp) || 4) * 1_000_000;
function usesBackendPreviewFor(filePath: string, fileType: number, meta?: { width?: number; height?: number }): boolean {
  if (shouldUseBackendPreview(filePath, fileType)) return true;
  if (config.settings.pngBackendPreview === false) return false;
  const backendExt = getFileExtension(filePath).toLowerCase();
  if (backendExt !== 'png' && backendExt !== 'bmp') return false;
  const sameAsCurrent = filePath === props.filePath;
  const w = Number(sameAsCurrent ? props.imageWidth : meta?.width) || 0;
  const h = Number(sameAsCurrent ? props.imageHeight : meta?.height) || 0;
  return w * h >= backendPngMinPixels();
}

// Backend previews that are already full resolution (big PNG, TIFF): no blurry thumbnail placeholder.
function isBackendPngPath(filePath: string): boolean {
  const ext = getFileExtension(filePath).toLowerCase();
  if (ext === 'tif' || ext === 'tiff') return true;
  return !shouldUseBackendPreview(filePath, Number(props.fileType || 0)) && usesBackendPreviewFor(filePath, Number(props.fileType || 0));
}

// The backend flattens transparent PNG pixels over the viewer's transparency colour.
function syncPngAlphaBackground() {
  const hex = String(config.settings.transparencyColor || '#5a5a5a').replace('#', '');
  const rgb = parseInt(hex.length === 3 ? hex.split('').map(c => c + c).join('') : hex, 16);
  if (Number.isFinite(rgb)) setPngAlphaBackground(rgb).catch(() => {});
}
watch(() => config.settings.transparencyColor, syncPngAlphaBackground, { immediate: true });

// inline loading for formats that require backend preview decoding
const showInlineLoading = computed(() =>
  props.showInlineLoading || (shouldUseBackendPreview(props.filePath, Number(props.fileType || 0)) && !!displayThumbnailSrc.value)
);

async function getEffectiveThumbnailSrc() {
  if (props.thumbnailSrc) return props.thumbnailSrc;
  const fileId = props.fileId;
  if (!fileId) return '';
  const thumbUrl = getThumbUrl(fileId, false, config.settings.thumbnailSize, props.fileVersion);
  if (!isWin) return thumbUrl;
  if (thumbUrl.startsWith('data:')) {
    resolvedThumbnailSrc.value = thumbUrl;
    resolvedThumbnailFileId.value = fileId;
    return thumbUrl;
  }
  if (resolvedThumbnailSrc.value && resolvedThumbnailFileId.value === fileId) return resolvedThumbnailSrc.value;

  const inflight = getThumbnailDataUrlInflight(fileId, config.settings.thumbnailSize);
  const dataUrl = await (inflight || setThumbnailDataUrlInflight(
    fileId,
    config.settings.thumbnailSize,
    getFileThumbById(fileId, config.settings.thumbnailSize, false)
      .then(thumb => getThumbnailDataUrl(thumb, '', false, config.settings.thumbnailSize, props.fileVersion))
  ));
  if (props.fileId === fileId && !props.thumbnailSrc && dataUrl) {
    resolvedThumbnailSrc.value = dataUrl;
    resolvedThumbnailFileId.value = fileId;
  }
  return props.fileId === fileId ? dataUrl || thumbUrl : '';
}

// navigator view mode
// Adaptive size: the long side grows with the aspect ratio so that the navigator keeps about the same area as
// for a square photo (long side = size x sqrt(ratio)), but at most NAV_ADAPTIVE_MAX_GROWTH x the chosen size
// and at most a third of the viewer.
const NAV_ADAPTIVE_MAX_GROWTH = 1.6;
// Ultra wide (or ultra tall) photos get a bigger navigator on top of that: from 2.8:1 on, growing evenly between
// these points (aspect ratio, extra size); beyond the last one it stays there.
const NAV_ULTRAWIDE_BOOST: Array<[number, number]> = [[2.8, 0.25], [3, 0.30], [3.5, 0.35], [4, 0.40]];
function navUltraWideBoost(ratio: number): number {
  const points = NAV_ULTRAWIDE_BOOST;
  if (ratio < points[0][0]) return 0;
  for (let i = 1; i < points.length; i++) {
    if (ratio <= points[i][0]) {
      const [x0, y0] = points[i - 1];
      const [x1, y1] = points[i];
      return y0 + (y1 - y0) * (ratio - x0) / (x1 - x0);
    }
  }
  return points[points.length - 1][1];
}
const navContainerSize = computed(() => {
  const max_size = config.settings.navigatorViewSize;
  const aspectRatio = imageSizeRotated.value[activeImage.value].width / imageSizeRotated.value[activeImage.value].height;
  let longSide = max_size;
  if (config.settings.navigatorAdaptiveSize !== false && Number.isFinite(aspectRatio) && aspectRatio > 0) {
    const ratio = aspectRatio >= 1 ? aspectRatio : 1 / aspectRatio;
    longSide = max_size * Math.min(Math.sqrt(ratio), NAV_ADAPTIVE_MAX_GROWTH) * (1 + navUltraWideBoost(ratio));
    const room = aspectRatio >= 1 ? containerSize.value.width : containerSize.value.height;
    if (room > 0) longSide = Math.max(max_size, Math.min(longSide, room / 3));
  }
  if(aspectRatio >= 1) {
    return {
      width: Math.round(longSide),
      height: Math.round(longSide / aspectRatio),
    };
  } else {
    return {
      width: Math.round(longSide * aspectRatio),
      height: Math.round(longSide),
    };
  }
});

const adjustmentStyle = computed(() => (src: string) => {
  if (!uiStore.activeAdjustments.filePath) return '';
  if (uiStore.isInputActive('EditImage')) return '';
  
  // Check if current image matches the one being edited
  // We need to compare paths. The src might be a full URL (asset://...) while filePath is absolute path
  // But usually we can check if src contains the filePath or if we have the original filePath prop
  
  // Simpler: Check if the currently viewing file path matches the one in adjustment
  // defined in props.filePath or we can use the passed in src if we can decode it.
  
  // Actually, props.filePath is dependable for the *current* image, but we have two images in the DOM (previous and current).
  // The 'src' in the v-for loop is the asset URL.
  // Let's try to match loosely or use props.filePath if activeImage index matches
  
  // Better approach:
  // calculated adjustments should only apply if the source file matches the edited file.
  // However, mapping src (asset url) back to file path is tricky without util.
  // But we know 'src-vite' uses 'asset://' + filepath or similar.
  // Let's use a simpler heuristic: if props.filePath matches store's filePath, apply to the active image.
  
  if (uiStore.activeAdjustments.filePath === props.filePath) {
     const adj = uiStore.activeAdjustments;
     const parts = [];
     if (adj.brightness !== 0) parts.push(`brightness(${100 + adj.brightness}%)`);
     if (adj.contrast !== 0) parts.push(`contrast(${100 + adj.contrast}%)`);
     if (adj.saturation !== 100) parts.push(`saturate(${adj.saturation}%)`);
     if (adj.hue !== 0) parts.push(`hue-rotate(${adj.hue}deg)`);
     if (adj.blur > 0) parts.push(`blur(${adj.blur}px)`);
     if (adj.filter === 'grayscale') parts.push('grayscale(100%)');
     if (adj.filter === 'sepia') parts.push('sepia(100%)');
     if (adj.filter === 'invert') parts.push('invert(100%)');
     
     return parts.join(' ');
  }
  return '';
});

// ---- Hybrid mode (big JPEG / PNG) ----------------------------------------------
// A screen-sized preview made by the backend is shown at the photo's real layout size, so
// zoom and pan keep working in real pixels. The full-resolution file is swapped in only
// when the zoom needs more pixels than the preview has, and swapped out again at fit.
type HybridInfo = {
  path: string;
  meta?: { id?: number; version?: number; width?: number; height?: number; albumId?: number; keep?: boolean };
  layoutWidth: number;
  bitmapWidth: number;
  fitSrc: string;
  fullSrc: string | null;
  loadingFull: boolean;
  prefetchTimer: ReturnType<typeof setTimeout> | null;
};
const hybridSlot = ref<(HybridInfo | null)[]>([null, null]);
const fullCache = new Map<string, Promise<LoadedImage>>();
const FULL_CACHE_LIMIT = 4;
// Photos wider or taller than this render broken at full resolution (missing tiles, even the
// overlays disappear; 19190 x 7971 is fine, 34092 x 7887 is not). They are not prefetched and not kept
// after zooming back to fit. The cache of full-resolution copies stays within a decoded-pixel budget.
const HUGE_FULL_EDGE = 20_000;
const FULL_CACHE_PIXEL_BUDGET = 500_000_000;
const fullPixels = new Map<string, number>();

function releaseFull(path: string) {
  fullCache.delete(path);
  fullPixels.delete(path);
}

function isHugeFull(info: { path: string; meta?: HybridInfo['meta'] }): boolean {
  // Photos shown tiled never load their original in the browser.
  if (usesTiles(info.path, info.meta)) return true;
  const { w, h } = hybridDims(info.path, info.meta);
  return Math.max(w, h) >= HUGE_FULL_EDGE;
}

// ---- Tiled mode (very big photos) ----------------------------------------------------
// The browser never decodes the original. When the zoom needs more pixels than the fit preview
// has, the backend decodes just the visible part (plus a margin) at the needed resolution and it is
// shown over the preview; it is replaced a moment after zooming or panning stops.
type TileOverlay = { path: string; src: string; x0: number; y0: number; x1: number; y1: number; outW: number };
const tileOverlay = ref<TileOverlay | null>(null);
let tileTimer: ReturnType<typeof setTimeout> | null = null;
let tileBusy = false;
let tileDirty = false;
let tileSeq = 0;
const TILE_MARGIN = 0.25;

function usesTiles(filePath: string, meta?: { width?: number; height?: number }): boolean {
  const mp = Number(config.settings.hybridTileMegapixels ?? 36);
  if (!(mp > 0)) return false;
  const ext = getFileExtension(filePath).toLowerCase();
  if (!['jpg', 'jpeg', 'jpe', 'tif', 'tiff', 'psd', 'psb', 'png', 'bmp'].includes(ext)) return false;
  const { w, h } = hybridDims(filePath, meta);
  return w * h >= Math.max(mp, 12) * 1_000_000;
}

function tileLayerMounted(index: number): boolean {
  const info = hybridSlot.value[index];
  return !!info && imageFilePath.value[index] === info.path && usesTiles(info.path, info.meta);
}

// The tile layer has no will-change: transform on purpose. Such a layer keeps the raster scale it got when it
// was mounted, and a viewport restored without animation (saved viewport, lock) left the tile bitmap stretched
// from that old raster scale (blocky, nearest-neighbour look) until a zoom animation refreshed it.
// Tile <img> elements: the one on screen (ready) plus the one being decoded.
const tileReadySrc = ref('');
const tileShownPrev = ref<TileOverlay | null>(null);
const tileRenderList = computed<TileOverlay[]>(() => {
  const target = tileOverlay.value;
  if (!target) return [];
  const path = imageFilePath.value[activeImage.value];
  const list: TileOverlay[] = [];
  const prev = tileShownPrev.value;
  if (prev && prev.path === path && prev.src !== target.src) list.push(prev);
  if (target.path === path) list.push(target);
  return list;
});
function tileLayerVisible(t: TileOverlay): boolean {
  const target = tileOverlay.value;
  if (!target) return false;
  if (t.src === target.src) return tileReadySrc.value === t.src;
  return true; // the previous tile stays until the new one is ready
}
function onTileImgLoad(event: Event, t: TileOverlay) {
  const el = event.target as HTMLImageElement | null;
  if (!el) return;
  const done = () => {
    if (tileOverlay.value?.src !== t.src) return;
    tileReadySrc.value = t.src;
    tileShownPrev.value = t;
  };
  el.decode().then(done, done);
}
watch(tileOverlay, (o) => {
  if (!o) { tileReadySrc.value = ''; tileShownPrev.value = null; }
});

// Zoomed beyond 100 %: pixelated mode (like Photoshop's nearest neighbour) shows every source pixel as a hard-edged
// block instead of letting the browser smooth the enlargement.
function pixelatedZoom(): boolean {
  return config.settings.zoomPixelated !== false;
}
// Pixelated mode, main picture of a slot: the original shown beyond 100 % (not a preview bitmap: switching it at the
// swap from the preview to the full resolution changed the layer and blurred a photo opened with a saved viewport).
function pixelatedMain(index: number): boolean {
  if (!pixelatedZoom()) return false;
  const shown = scale.value[index] * (window.devicePixelRatio || 1);
  const info = hybridSlot.value[index];
  if (info && !(info.fullSrc && imageSrc.value[index] === info.fullSrc)) return false;
  return shown > 1.02;
}

function tileOverlayImgStyle(index: number, tile?: TileOverlay | null) {
  const o = tile ?? tileOverlay.value;
  const size = imageSize.value[index];
  if (!o || !(size.width > 0) || !(size.height > 0)) return {};
  // The tile holds ~1 pixel per screen pixel, but its box sits at a fractional screen position, so the
  // browser's smoothing would blur it by up to half a pixel. At ~1:1 use nearest-neighbour instead: it
  // just snaps to the pixel grid and stays crisp. Far from 1:1 keep normal smoothing (no aliasing).
  const dpr = window.devicePixelRatio || 1;
  const density = o.outW / Math.max(1, o.x1 - o.x0);   // tile pixels per source pixel
  const wanted = (scale.value[index] || 1) * dpr;     // screen pixels per source pixel
  const crisp = wanted > 0 && Math.abs(density / wanted - 1) < 0.02;
  // Pixelated mode: a tile the browser has to enlarge (zoom above 100 %) keeps hard pixel edges.
  const enlargedByBrowser = pixelatedZoom() && wanted > density * 1.02;
  return {
    position: 'absolute',
    maxWidth: 'none',
    imageRendering: crisp || enlargedByBrowser ? 'pixelated' : 'auto',
    left: `${(o.x0 / size.width) * 100}%`,
    top: `${(o.y0 / size.height) * 100}%`,
    width: `${((o.x1 - o.x0) / size.width) * 100}%`,
    height: `${((o.y1 - o.y0) / size.height) * 100}%`,
  };
}

// Region (layout = source pixels) the viewer needs now, or 'hide' when the preview is sharp enough.
function computeTileRequest(slot: number, margin: number = TILE_MARGIN): 'hide' | { x0: number; y0: number; x1: number; y1: number; outW: number; vx0: number; vy0: number; vx1: number; vy1: number } {
  const info = hybridSlot.value[slot];
  const size = imageSize.value[slot];
  const cont = containerSize.value;
  const s = scale.value[slot];
  const p = position.value[slot];
  if (!info || !(size.width > 0) || !(size.height > 0) || !(cont.width > 0) || !(s > 0)) return 'hide';
  if ((imageRotate.value[slot] || 0) % 360 !== 0) return 'hide';
  const dpr = window.devicePixelRatio || 1;
  if (s * dpr * size.width <= info.bitmapWidth * 1.02) return 'hide';
  // Layout x of container x: u = (X - p.x - W / 2) / s + W / 2 (the box is scaled about its centre).
  const toU = (X: number) => (X - p.x - size.width / 2) / s + size.width / 2;
  const toV = (Y: number) => (Y - p.y - size.height / 2) / s + size.height / 2;
  const clampX = (v: number) => Math.min(size.width, Math.max(0, v));
  const clampY = (v: number) => Math.min(size.height, Math.max(0, v));
  const vx0 = clampX(toU(0));
  const vx1 = clampX(toU(cont.width));
  const vy0 = clampY(toV(0));
  const vy1 = clampY(toV(cont.height));
  if (!(vx1 > vx0) || !(vy1 > vy0)) return 'hide';
  const mx = cont.width * margin / s;
  const my = cont.height * margin / s;
  const x0 = Math.floor(clampX(toU(0) - mx));
  const x1 = Math.ceil(clampX(toU(cont.width) + mx));
  const y0 = Math.floor(clampY(toV(0) - my));
  const y1 = Math.ceil(clampY(toV(cont.height) + my));
  if (x1 - x0 < 1 || y1 - y0 < 1) return 'hide';
  const outW = Math.max(1, Math.min(x1 - x0, Math.round((x1 - x0) * s * dpr)));
  return { x0, y0, x1, y1, outW, vx0, vy0, vx1, vy1 };
}

// A tile is only reused when its pixel density is practically the one the view needs. It used to be accepted when it
// had at least 95 % of the needed density, so zooming in by single percent steps kept showing the tile of an earlier
// step, stretched by up to 5 % by the browser (blurred), and only every few steps a new exact tile (sharp): 40 % blurred,
// 41 % sharp, 42 % blurred ... A denser tile is no better, the browser would shrink it by a fraction.
const TILE_DENSITY_TOLERANCE = 0.005;
function tileDensityMatches(have: number, need: number): boolean {
  return need > 0 && Math.abs(have / need - 1) <= TILE_DENSITY_TOLERANCE;
}

function tileCovers(req: Exclude<ReturnType<typeof computeTileRequest>, 'hide'>): boolean {
  const o = tileOverlay.value;
  if (!o) return false;
  if (req.vx0 < o.x0 || req.vy0 < o.y0 || req.vx1 > o.x1 || req.vy1 > o.y1) return false;
  return tileDensityMatches(o.outW / (o.x1 - o.x0), req.outW / (req.x1 - req.x0));
}

function scheduleTileOverlay(delayMs = 120) {
  if (tileTimer) clearTimeout(tileTimer);
  tileTimer = setTimeout(() => { tileTimer = null; void runTileOverlay(); }, delayMs);
}

function onTileViewChange() {
  const slot = activeImage.value;
  const info = hybridSlot.value[slot];
  if (tileOverlay.value && tileOverlay.value.path !== imageFilePath.value[slot]) tileOverlay.value = null;
  if (tilePre && tilePre.path !== imageFilePath.value[slot]) { tilePre = null; tilePreImg = null; }
  if (!info || imageFilePath.value[slot] !== info.path || !usesTiles(info.path, info.meta)) return;
  if (computeTileRequest(slot) === 'hide') {
    tileOverlay.value = null;
    if (tileTimer) { clearTimeout(tileTimer); tileTimer = null; }
    // At rest in the fit view: prepare the 100 % region around the centre.
    if (tilePreTimer) clearTimeout(tilePreTimer);
    tilePreTimer = setTimeout(() => {
      tilePreTimer = null;
      if (config.settings.hybridTileCenter === true) {
        const size = imageSize.value[activeImage.value];
        prefetchTileAround(size.width / 2, size.height / 2);
      } else if (tileLastCursor) {
        // Not the centre: the region under the cursor (if it rests on the photo).
        prefetchTileAtCursor(tileLastCursor);
      }
    }, 400);
    return;
  }
  // A view below 100 % that is shown in a tile already (a saved or locked viewport): prepare the 100 % region as well.
  if (tilePreTimer) { clearTimeout(tilePreTimer); tilePreTimer = null; }
  if (tileBelowFull(slot)) {
    tilePreTimer = setTimeout(() => {
      tilePreTimer = null;
      const req = computeTileRequest(activeImage.value, 0);
      if (req === 'hide' || !tileBelowFull(activeImage.value)) return;
      if (tileLastCursor && config.settings.hybridTileCenter !== true) prefetchTileAtCursor(tileLastCursor);
      else prefetchTileAround((req.x0 + req.x1) / 2, (req.y0 + req.y1) / 2);
    }, 400);
  }
  if (useTilePrefetched()) return;
  // The first tile of a photo opened from its locked viewport: no waiting for the view to settle,
  // it is known (and its picture may already be on disk).
  scheduleTileOverlay(!tileOverlay.value && viewportCacheWanted() ? 0 : 120);
}

// ---- Tiled mode: regions prepared in advance ------------------------------------
// One region of twice the window size at 100 % (1 source pixel per device pixel) is kept ready, made
// around the photo centre at rest and around the cursor when the button goes down. It serves any zoom
// whose visible part lies inside it, so the first zoom shows sharp pixels at once.
let tilePre: TileOverlay | null = null;
let tilePreImg: HTMLImageElement | null = null; // keeps the decoded bitmap alive
let tilePrePromise: Promise<void> | null = null;
let tilePreBusyKey = '';
let tilePreBusyRegion: TileOverlay | null = null; // the region being prepared now
let tilePreTimer: ReturnType<typeof setTimeout> | null = null;

// Sharpening of the zoomed tiles (rendered 1:1, the browser does not resample them): its own setting, separate from the
// preview's, which the browser shrinks or stretches afterwards.
function tileSharpness(): number {
  return Math.min(100, Math.max(0, Number(config.settings.hybridTileSharpness ?? 20)));
}

// Tiles are uncompressed. Those of a JPEG file only at 100 % and more (its pixels are not compressed a second time there), and
// not the first one of a view that is being waited for (`quick`: a JPEG is here sooner, the exact tile follows).
// `keepView`: the view of a locked viewport, a JPEG that the backend also keeps on disk (vp=1) for a quick next opening.
function tileRegionUrl(info: HybridInfo, x0: number, y0: number, x1: number, y1: number, outW: number, keepView = false, quick = false): string {
  const version = info.meta?.version ?? props.fileVersion;
  const lossless = !keepView && (isExactPicture(info.path) || (!quick && outW >= x1 - x0));
  const base = (lossless && getFullPictureUrl(info.path, version))
    || getPreviewUrl(info.meta?.id ?? props.fileId, info.path, false, version);
  if (!base) return '';
  const sharp = tileSharpness();
  const filter = Math.min(2, Math.max(0, Number(config.settings.hybridFilter ?? 0)));
  return withQuery(base, `region=${x0},${y0},${x1},${y1}&out=${outW}&sharp=${sharp}&filter=${filter}${config.settings.hybridTileQuality === false ? '' : '&hq=1'}${keepView ? '&vp=1' : ''}`);
}

// The photo is shown smaller than 100 % (a zoom to 100 % may follow).
function tileBelowFull(slot: number): boolean {
  return scale.value[slot] * (window.devicePixelRatio || 1) < 0.98;
}

function tileHolds(o: TileOverlay, r: { x0: number; y0: number; x1: number; y1: number }): boolean {
  return r.x0 >= o.x0 && r.x1 <= o.x1 && r.y0 >= o.y0 && r.y1 <= o.y1;
}

// `pressed`: the button went down at this point of the window (container pixels) and the zoom may come in a moment: first
// only the part that will be visible (a quarter of the data), then the whole region.
function prefetchTileAround(u: number, v: number, pressed: { x: number; y: number } | null = null) {
  const slot = activeImage.value;
  const info = hybridSlot.value[slot];
  if (config.settings.hybridTilePrefetch === false || !info || imageFilePath.value[slot] !== info.path || !usesTiles(info.path, info.meta)) return;
  if ((imageRotate.value[slot] || 0) % 360 !== 0) return;
  const size = imageSize.value[slot];
  const cont = containerSize.value;
  if (!(size.width > 0) || !(size.height > 0) || !(cont.width > 0)) return;
  const dpr = window.devicePixelRatio || 1;
  const w = Math.min(Math.round(size.width), Math.round(2 * cont.width * dpr));
  const h = Math.min(Math.round(size.height), Math.round(2 * cont.height * dpr));
  // What a 100 % view around this point needs.
  const needW = cont.width * dpr;
  const needH = cont.height * dpr;
  const nx0 = Math.max(0, u - needW / 2);
  const nx1 = Math.min(size.width, u + needW / 2);
  const ny0 = Math.max(0, v - needH / 2);
  const ny1 = Math.min(size.height, v + needH / 2);
  if (tilePre && tilePre.path === info.path && nx0 >= tilePre.x0 && nx1 <= tilePre.x1 && ny0 >= tilePre.y0 && ny1 <= tilePre.y1) return;
  const x0 = Math.round(Math.min(Math.max(0, u - w / 2), size.width - w));
  const y0 = Math.round(Math.min(Math.max(0, v - h / 2), size.height - h));
  if (pressed) {
    // The point under the cursor stays where it is during the zoom.
    const border = 64;
    const left = Math.max(0, Math.floor(u - pressed.x * dpr - border));
    const top = Math.max(0, Math.floor(v - pressed.y * dpr - border));
    const vw = Math.min(Math.round(size.width), Math.ceil(needW + 2 * border));
    const vh = Math.min(Math.round(size.height), Math.ceil(needH + 2 * border));
    const vx = Math.min(left, Math.round(size.width) - vw);
    const vy = Math.min(top, Math.round(size.height) - vh);
    const view = { x0: vx, y0: vy, x1: vx + vw, y1: vy + vh };
    const busy = tilePreBusyRegion;
    if ((tilePre?.path === info.path && tileHolds(tilePre, view)) || (busy?.path === info.path && tileHolds(busy, view))) return;
    prepareTileRegion(info, vx, vy, vw, vh, true)?.then(() => {
      if (imageFilePath.value[activeImage.value] === info.path) prepareTileRegion(info, x0, y0, w, h);
    });
    return;
  }
  prepareTileRegion(info, x0, y0, w, h);
}

function prepareTileRegion(info: HybridInfo, x0: number, y0: number, w: number, h: number, quick = false): Promise<void> | null {
  const key = `${info.path}|${x0},${y0},${w},${h}`;
  if (tilePreBusyKey === key) return tilePrePromise;
  const src = tileRegionUrl(info, x0, y0, x0 + w, y0 + h, w, false, quick);
  if (!src) return null;
  const region: TileOverlay = { path: info.path, src, x0, y0, x1: x0 + w, y1: y0 + h, outW: w };
  tilePreBusyKey = key;
  tilePreBusyRegion = region;
  const startedAt = performance.now();
  const img = new Image();
  img.decoding = 'async';
  img.src = src;
  const promise: Promise<void> = img.decode().then(() => {
    if (imageFilePath.value[activeImage.value] !== info.path) return;
    noteTileTiming('ahead', startedAt, w, h, w, w);
    tilePre = region;
    tilePreImg = img;
    // The exact region in place of a quick tile that is on screen meanwhile.
    if (tileOverlay.value && !isFullPictureUrl(tileOverlay.value.src) && isFullPictureUrl(src)) useTilePrefetched();
  }).catch(() => {}).finally(() => {
    if (tilePreBusyKey === key) { tilePreBusyKey = ''; tilePreBusyRegion = null; }
    if (tilePrePromise === promise) tilePrePromise = null;
  });
  tilePrePromise = promise;
  return promise;
}

// Shows the prepared region when it holds what the view needs; true when it is (now) on screen.
function useTilePrefetched(): boolean {
  const slot = activeImage.value;
  const o = tilePre;
  if (!o || o.path !== imageFilePath.value[slot]) return false;
  const req = computeTileRequest(slot);
  if (req === 'hide') return false;
  // On screen already: it stays only while it fits the view. (After a return from 100 % to a zoomed or locked view it used to
  // stay, shrunk by the browser: broken thin lines, and no tile outside of it.)
  if (tileOverlay.value?.src === o.src && tileCovers(req)) return true;
  // The overlay on screen already does the job (but an exact region replaces a quick JPEG).
  if (tileCovers(req) && (isFullPictureUrl(tileOverlay.value!.src) || !isFullPictureUrl(o.src))) return false;
  if (req.vx0 < o.x0 || req.vy0 < o.y0 || req.vx1 > o.x1 || req.vy1 > o.y1) return false;
  if (!tileDensityMatches(o.outW / (o.x1 - o.x0), req.outW / (req.x1 - req.x0))) return false;
  tileOverlay.value = o;
  return true;
}

// Cursor resting on the preview of a tiled photo: prepare the 100 % region under it.
let tileHoverTimer: ReturnType<typeof setTimeout> | null = null;
let tileHoverArmed = false;
let tileLastCursor: { clientX: number; clientY: number } | null = null;
let tileHoverStart = { x: 0, y: 0 };
function clearTileHover() {
  if (tileHoverTimer) { clearTimeout(tileHoverTimer); tileHoverTimer = null; }
  tileHoverArmed = false;
}
function onTileHover(event: MouseEvent) {
  tileLastCursor = { clientX: event.clientX, clientY: event.clientY };
  const ms = Number(config.settings.hybridTileHoverMs ?? 1000);
  if (!(ms > 0) || config.settings.hybridTilePrefetch === false || isDraggingImage.value) { clearTileHover(); return; }
  tileLastCursor = { clientX: event.clientX, clientY: event.clientY };
  const radius = Math.max(1, Number(config.settings.hybridTileHoverRadius ?? 20));
  // Still inside the radius of the point where the wait started: keep waiting (or stay done).
  if (tileHoverArmed && Math.hypot(event.clientX - tileHoverStart.x, event.clientY - tileHoverStart.y) <= radius) return;
  clearTileHover();
  const slot = activeImage.value;
  const info = hybridSlot.value[slot];
  if (!info || imageFilePath.value[slot] !== info.path || !usesTiles(info.path, info.meta)) return;
  if (computeTileRequest(slot) !== 'hide' && !tileBelowFull(slot)) return; // only below 100 %
  tileHoverArmed = true;
  tileHoverStart = { x: event.clientX, y: event.clientY };
  const point = { clientX: event.clientX, clientY: event.clientY };
  tileHoverTimer = setTimeout(() => {
    tileHoverTimer = null;
    if (computeTileRequest(activeImage.value) === 'hide' || tileBelowFull(activeImage.value)) prefetchTileAtCursor(point);
  }, ms);
}

// Duration of the last tile region, shown with the load timings.
// outW / srcW describe the tile being timed (not the one currently shown, which is set only afterwards).
function noteTileTiming(kind: string, startedAt: number, w: number, h: number, outW: number, srcW: number) {
  if (!config.settings.showLoadTiming) return;
  const geom = ` ${Math.round((scale.value[activeImage.value] || 0) * (window.devicePixelRatio || 1) * 100)}% dpr ${window.devicePixelRatio || 1} tile ${outW}px/${srcW}src`;
  const part = `TILE ${kind} ${Math.round(performance.now() - startedAt)} ms ${w}x${h}${geom}`;
  const base = loadTimingText.value.replace(/ ?\| TILE .*$|^TILE .*$/, '');
  loadTimingText.value = base ? `${base} | ${part}` : part;
  void appendJpegRamStatus(part);
}

// JPEG kept decoded in RAM: how it was decoded (parallel with restart markers or sequential) and how long.
async function appendJpegRamStatus(part: string, attempt = 0) {
  const path = imageFilePath.value[activeImage.value];
  if (!path) return;
  try {
    const status = await invoke<string>('get_jpeg_ram_status', { path });
    if (!status || !loadTimingText.value.includes(part)) return;
    const base = loadTimingText.value.replace(/ ?\| TILE .*$|^TILE .*$/, '');
    const text = `${part} | ${status}`;
    loadTimingText.value = base ? `${base} | ${text}` : text;
    // Still decoding in the background: look again until it is done (about 40 s at most).
    if (status.startsWith('RAM: decoding') && attempt < 80) setTimeout(() => { void appendJpegRamStatus(part, attempt + 1); }, 500);
  } catch {
    // not available: the timing line stays as it is
  }
}

// A big JPEG shown tiled gets its whole-picture RAM copy decoded as soon as it has stayed open for a
// moment (not with the first tile): by the time the user zooms it is ready. The short delay keeps
// quick browsing through big photos from decoding every one of them.
let jpegRamPrepareTimer: ReturnType<typeof setTimeout> | null = null;
watch(() => [activeImage.value, imageFilePath.value[activeImage.value], hybridSlot.value[activeImage.value]?.path], () => {
  if (jpegRamPrepareTimer) { clearTimeout(jpegRamPrepareTimer); jpegRamPrepareTimer = null; }
  const slot = activeImage.value;
  const info = hybridSlot.value[slot];
  if (!info || imageFilePath.value[slot] !== info.path) return;
  if (!usesTiles(info.path, info.meta)) return;
  const path = info.path;
  if (!/\.(jpe?g|jpe)$/i.test(path)) {
    // The fit preview may come from disk: decode the photo itself too, so that the first zoom does not wait for it.
    jpegRamPrepareTimer = setTimeout(() => {
      jpegRamPrepareTimer = null;
      if (imageFilePath.value[activeImage.value] === path) invoke('prepare_tile_source', { path }).catch(() => {});
    }, 100);
    return;
  }
  if (config.settings.testRamOnOpen === false) return;
  jpegRamPrepareTimer = setTimeout(() => {
    jpegRamPrepareTimer = null;
    if (imageFilePath.value[activeImage.value] !== path) return;
    invoke('start_jpeg_ram', { path }).catch(() => {});
  }, 400);
});

// Button pressed on the photo: a zoom to 100 % around the cursor may follow.
function prefetchTileAtCursor(event: { clientX: number; clientY: number }, pressed = false) {
  const slot = activeImage.value;
  const size = imageSize.value[slot];
  const s = scale.value[slot];
  const p = position.value[slot];
  if (!(s > 0) || !(size.width > 0)) return;
  const X = event.clientX - containerPos.value.x;
  const Y = event.clientY - containerPos.value.y;
  prefetchTileAround((X - p.x - size.width / 2) / s + size.width / 2, (Y - p.y - size.height / 2) / s + size.height / 2, pressed ? { x: X, y: Y } : null);
}

// Locked viewport of a big photo (library window): the picture of the view on screen is kept
// on disk by the backend (its own small cache), so the next opening shows it sharp at once.
// True only while the view on screen is the locked one (with free-input lock it may be changed).
function viewportCacheWanted(): boolean {
  if (standaloneViewer.value || !viewportLocked.value) return false;
  const slot = activeImage.value;
  const path = imageFilePath.value[slot];
  if (!path || path !== props.filePath || !/\.(jpe?g|jpe|psd|psb|tiff?|png|bmp)$/i.test(path)) return false;
  const saved = getSavedViewport(path);
  const width = imageSize.value[slot].width;
  if (!saved || saved.locked !== true || !(width > 0)) return false;
  const savedScale = (saved.displayScale * (saved.sourceWidth > 0 ? saved.sourceWidth / width : 1)) / (window.devicePixelRatio || 1);
  const state = getViewportState();
  return Math.abs(state.scale / savedScale - 1) < 0.001
    && Math.abs(state.normX - saved.normX) < 0.0001
    && Math.abs(state.normY - saved.normY) < 0.0001;
}

// Right after locking: asks for the view once more with the keep flag (the picture is discarded here).
function storeLockedView() {
  if (!viewportCacheWanted()) return;
  const slot = activeImage.value;
  const info = hybridSlot.value[slot];
  if (!info || imageFilePath.value[slot] !== info.path || !usesTiles(info.path, info.meta)) return;
  if ((imageRotate.value[slot] || 0) % 360 !== 0) return;
  const r = computeTileRequest(slot, 0);
  if (r === 'hide') return;
  const src = tileRegionUrl(info, r.x0, r.y0, r.x1, r.y1, r.outW, true);
  if (!src) return;
  const img = new Image();
  img.src = src;
}

async function runTileOverlay() {
  const slot = activeImage.value;
  const info = hybridSlot.value[slot];
  if (!info || imageFilePath.value[slot] !== info.path || !usesTiles(info.path, info.meta)) return;
  const req = computeTileRequest(slot);
  if (req === 'hide') { tileOverlay.value = null; return; }
  if (tileCovers(req)) return;
  // A region being prepared may be just what is needed: wait for it a moment instead of decoding twice. (Not longer: it is
  // four times as big as the view, which can be here sooner.)
  const coming = tilePreBusyRegion;
  if (tilePrePromise && coming?.path === info.path && tileHolds(coming, { x0: req.vx0, y0: req.vy0, x1: req.vx1, y1: req.vy1 })
    && tileDensityMatches(coming.outW / (coming.x1 - coming.x0), req.outW / (req.x1 - req.x0))) {
    await Promise.race([tilePrePromise, new Promise<void>((resolve) => setTimeout(resolve, 150))]);
    if (useTilePrefetched()) return;
    if (computeTileRequest(slot) === 'hide') return;
  }
  if (tileBusy) { tileDirty = true; return; }
  tileBusy = true;
  const seq = ++tileSeq;
  const fetchTile = async (r: Exclude<ReturnType<typeof computeTileRequest>, 'hide'>, kind: string, keepView = false) => {
    const src = tileRegionUrl(info, r.x0, r.y0, r.x1, r.y1, r.outW, keepView, kind === 'view');
    if (!src) return;
    const startedAt = performance.now();
    const img = new Image();
    img.decoding = 'async';
    img.src = src;
    try {
      await img.decode();
    } catch (e) {
      if (config.settings.showLoadTiming) loadTimingText.value = `TILE failed: region ${r.x0},${r.y0}-${r.x1},${r.y1} out ${r.outW}px`;
      throw e;
    }
    noteTileTiming(kind, startedAt, r.outW, Math.round(r.outW * (r.y1 - r.y0) / (r.x1 - r.x0)), r.outW, r.x1 - r.x0);
    // The backend sharpens only a really downscaled region (more than 5 % fewer pixels than the source).
    if (seq === tileSeq && imageFilePath.value[activeImage.value] === info.path) {
      tileOverlay.value = { path: info.path, src, x0: r.x0, y0: r.y0, x1: r.x1, y1: r.y1, outW: r.outW };
    }
  };
  try {
    // Progressive: the visible part alone first (about 2x fewer pixels, so it appears sooner), then
    // the region with the margin around it for panning.
    const keepView = viewportCacheWanted();
    let viewKept = false;
    if (config.settings.hybridTileProgressive !== false) {
      const first = computeTileRequest(slot, 0);
      if (first !== 'hide' && (first.x1 - first.x0) * (first.y1 - first.y0) < 0.8 * (req.x1 - req.x0) * (req.y1 - req.y0)) {
        await fetchTile(first, 'view', keepView);
        viewKept = keepView;
        // Moved meanwhile? Then the next round handles the new view.
        const now = computeTileRequest(slot, 0);
        if (now === 'hide' || now.x0 !== first.x0 || now.y0 !== first.y0 || now.x1 !== first.x1 || now.y1 !== first.y1 || now.outW !== first.outW) return;
      }
    }
    await fetchTile(req, 'view+margin', keepView && !viewKept);
  } catch {
    // The region could not be made: the preview stays.
  } finally {
    tileBusy = false;
    // Always look again: the view may have moved while the region was decoded.
    tileDirty = false;
    scheduleTileOverlay();
  }
}

function hybridDims(filePath: string, meta?: { width?: number; height?: number }): { w: number; h: number } {
  const sameAsCurrent = filePath === props.filePath;
  return {
    w: Number(sameAsCurrent ? props.imageWidth : meta?.width) || 0,
    h: Number(sameAsCurrent ? props.imageHeight : meta?.height) || 0,
  };
}

function isHybridCandidate(filePath: string, meta?: { id?: number; width?: number; height?: number }): boolean {
  if (!((filePath === props.filePath ? props.fileId : meta?.id) > 0)) return false;
  if (Number(props.fileType || 0) === 3) return false;
  const { w, h } = hybridDims(filePath, meta);
  return isHybridPhoto(filePath, w, h);
}

// Longest side (device pixels) a fit preview needs: the photo fitted into the screen. (It used to be the largest
// screen dimension: a portrait photo on a wide screen, 3597 x 3936 on 3840 x 1600, got a 3509 x 3840 preview, close
// enough to the original to be taken for it, and the browser scaled that down 2.4 times at fit, with moire.)
function hybridFitEdge(filePath?: string, meta?: { width?: number; height?: number }): number {
  const dpr = window.devicePixelRatio || 1;
  // The area the photo is fitted into: the viewer itself (device pixels), else the screen.
  const box = containerSize.value;
  const areaW = (box.width > 0 ? box.width : (window.screen?.width || 1920)) * dpr;
  const areaH = (box.height > 0 ? box.height : (window.screen?.height || 1080)) * dpr;
  const longest = Math.max((window.screen?.width || 1920), (window.screen?.height || 1080)) * dpr;
  const { w, h } = filePath ? hybridDims(filePath, meta) : { w: 0, h: 0 };
  if (w > 0 && h > 0) return fitEdge(w, h, areaW, areaH);
  return Math.min(8192, Math.max(2048, Math.ceil(longest / 256) * 256));
}

// Should the backend keep this photo's fit preview on disk? Optionally not for photos browsed
// through the Disk tab (browse-only albums), only for photos in real albums.
function hybridDiskCacheFor(filePath: string, meta?: { albumId?: number }): boolean {
  if (config.settings.hybridDiskCache === false) return false;
  if (config.settings.hybridDiskCacheAlbumsOnly === false) return true;
  const albumId = Number(filePath === props.filePath ? props.fileAlbumId : meta?.albumId) || 0;
  if (albumId <= 0) return true;
  const diskAlbums = ((config.main as any).diskAlbumIds || []).map(Number);
  return !diskAlbums.includes(albumId);
}

// True layout size of a photo whose preview bitmap is bw x bh; the database size may be
// stored before EXIF orientation, so a swapped aspect is accepted.
function resolveHybridLayout(bw: number, bh: number, dbW: number, dbH: number): { width: number; height: number } | null {
  if (!(bw > 0) || !(bh > 0) || !(dbW > 0) || !(dbH > 0)) return null;
  let w = dbW;
  let h = dbH;
  if ((bw >= bh) !== (w >= h) && Math.abs(bw / bh - 1) > 0.02) [w, h] = [h, w];
  if (Math.abs(bw / bh - w / h) / (w / h) > 0.02) return null;
  return { width: w, height: h };
}

const hybridLayouts = new Map<string, { path: string; layout: { width: number; height: number }; meta?: HybridInfo['meta'] }>();

function markHybridSlot(slot: number, filePath: string, src: string, bitmapWidth: number) {
  const previous = hybridSlot.value[slot];
  if (previous?.prefetchTimer) clearTimeout(previous.prefetchTimer);
  const entry = hybridLayouts.get(src);
  if (!entry || entry.path !== filePath) {
    // Not a hybrid fit preview (could be the full-resolution swap itself).
    if (!(previous && previous.path === filePath && previous.fullSrc === src)) hybridSlot.value[slot] = null;
    return;
  }
  const info: HybridInfo = {
    path: filePath,
    meta: entry.meta,
    layoutWidth: entry.layout.width,
    bitmapWidth,
    fitSrc: src,
    fullSrc: null,
    loadingFull: false,
    prefetchTimer: null,
  };
  hybridSlot.value[slot] = info;
  // A moment after the photo is shown, prepare the full resolution so zooming in is instant.
  info.prefetchTimer = setTimeout(() => {
    info.prefetchTimer = null;
    // hybridSlot is a ref: reading it returns a reactive proxy, so compare the raw objects.
    if (toRaw(hybridSlot.value[slot]) === info && !isHugeFull(info)) void loadHybridFull(info);
  }, 0);
}

// Called when a zoom to a high magnification is likely (press on the photo): start loading the
// full resolution right away so the swap is as early as possible.
function prefetchActiveHybridFull() {
  const info = hybridSlot.value[activeImage.value];
  if (info && imageFilePath.value[activeImage.value] === info.path && !isHugeFull(info)) void loadHybridFull(info);
}

function loadHybridFull(info: HybridInfo): Promise<LoadedImage> {
  let promise = fullCache.get(info.path);
  if (!promise) {
    promise = loadImageResource(info.path, info.meta, { full: true });
    fullCache.set(info.path, promise);
    promise.then((loaded) => {
      if (fullCache.get(info.path) !== promise) return;
      fullPixels.set(info.path, loaded.naturalWidth * loaded.naturalHeight);
      let total = 0;
      for (const px of fullPixels.values()) total += px;
      // Evict the oldest entries (never the one just loaded) while over the count or pixel budget.
      for (const key of Array.from(fullCache.keys())) {
        if (key === info.path) continue;
        if (fullCache.size <= FULL_CACHE_LIMIT && total <= FULL_CACHE_PIXEL_BUDGET) break;
        total -= fullPixels.get(key) || 0;
        releaseFull(key);
      }
    }).catch(() => releaseFull(info.path));
    while (fullCache.size > FULL_CACHE_LIMIT) {
      const oldest = fullCache.keys().next().value;
      if (oldest === undefined) break;
      releaseFull(oldest);
    }
  }
  return promise;
}

function updateHybridResolution() {
  const slot = activeImage.value;
  const info = hybridSlot.value[slot];
  if (!info || imageFilePath.value[slot] !== info.path) return;
  const dpr = window.devicePixelRatio || 1;
  const displayed = scale.value[slot] * dpr * info.layoutWidth;
  // Tiled mode: handled by onTileViewChange. A rotated view has no tiles: it gets the whole picture (as far as the browser
  // can show it).
  const { w, h } = hybridDims(info.path, info.meta);
  const wholeWhenRotated = isExactPicture(info.path) && (imageRotate.value[slot] || 0) % 360 !== 0
    && w * h <= BMP_PREVIEW_MAX_PIXELS && Math.max(w, h) < HUGE_FULL_EDGE;
  if (usesTiles(info.path, info.meta) && !wholeWhenRotated) return;
  const showingFull = info.fullSrc !== null && imageSrc.value[slot] === info.fullSrc;
  if (!showingFull && displayed > info.bitmapWidth * 1.05) {
    if (info.loadingFull) return;
    info.loadingFull = true;
    const tNeed = performance.now();
    const alreadyRequested = fullCache.has(info.path);
    loadHybridFull(info).then((full) => {
      info.loadingFull = false;
      if (config.settings.showLoadTiming) {
        const tReady = performance.now();
        const p = full.perf;
        const backend = p ? `fetch ${Math.round(p.loaded - p.start)} ms, decode ${Math.round(p.decoded - p.loaded)} ms` : 'n/a';
        const waited = Math.round(tReady - tNeed);
        const ago = p ? Math.round(tNeed - p.start) : 0;
        requestAnimationFrame(() => requestAnimationFrame(() => {
          const painted = Math.round(performance.now() - tNeed);
          loadTimingText.value = `FULL: ${alreadyRequested ? 'prefetched' : 'requested late'} ${ago} ms before need | ${backend} | waited ${waited} ms | painted +${painted} ms | ${full.naturalWidth}x${full.naturalHeight}`;
          console.info('[lap-full]', info.path, loadTimingText.value);
        }));
      }
      if (hybridSlot.value[slot] !== info || imageFilePath.value[slot] !== info.path) return;
      info.fullSrc = full.src;
      const stillNeeded = scale.value[slot] * dpr * info.layoutWidth > info.bitmapWidth * 1.05;
      if (stillNeeded) {
        imageNaturalSize.value[slot] = { width: full.naturalWidth, height: full.naturalHeight };
        imageSrc.value[slot] = full.src;
      }
    }).catch(() => { info.loadingFull = false; });
  } else if (showingFull && displayed <= info.bitmapWidth * 1.02) {
    // Back at fit: the fit preview is sharper and consistent than a GPU-downscaled original.
    // The preview is about as wide as the screen, so at fit the displayed width is ~100 % of the
    // bitmap width (it used to need < 90 %, which a photo fitted to the screen never reaches).
    // Swapping forward needs > 105 %, so there is no flapping in between.
    imageNaturalSize.value[slot] = { width: info.bitmapWidth, height: Math.round(info.bitmapWidth * (imageSize.value[slot].height / imageSize.value[slot].width)) };
    imageSrc.value[slot] = info.fitSrc;
    // A huge original is dropped at fit (its decoded copy would stay in memory); zooming in loads it again.
    if (isHugeFull(info)) {
      releaseFull(info.path);
      info.fullSrc = null;
    }
  }
}
watch(() => [activeImage.value, scale.value[activeImage.value], imageRotate.value[activeImage.value]], updateHybridResolution);
watch(() => [
  activeImage.value,
  imageFilePath.value[activeImage.value],
  scale.value[activeImage.value],
  position.value[activeImage.value]?.x,
  position.value[activeImage.value]?.y,
  imageRotate.value[activeImage.value],
  containerSize.value.width,
  containerSize.value.height,
  hybridSlot.value[activeImage.value]?.path,
], onTileViewChange);

// ---- Info tooltip (top left): file name and details ------------------------------
function formatInfoTipSize(bytes: number): string {
  if (!(bytes > 0)) return '';
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  const i = Math.min(units.length - 1, Math.floor(Math.log(bytes) / Math.log(1024)));
  const value = bytes / Math.pow(1024, i);
  return `${i === 0 ? value.toFixed(0) : value.toLocaleString(undefined, { minimumFractionDigits: 1, maximumFractionDigits: 1 })} ${units[i]}`;
}

// The photo is shown as a full-resolution picture made by the app (big PNG / BMP, TIFF, PSD, HEIC ...), not as the file itself.
// (A scaled-down hybrid preview is the PREVIEW flag instead.)
function shownAsAppPicture(index: number): boolean {
  const src = imageSrc.value[index] || '';
  const ext = getFileExtension(imageFilePath.value[index] || '').toLowerCase();
  if (isFullPictureUrl(src)) return true;
  return /^(http:\/\/preview\.localhost|preview:\/\/localhost)\//.test(src) && !/[?&]fit=/.test(src) && !['jpg', 'jpeg', 'jpe'].includes(ext);
}

// ... and it is not exact: a JPEG. (PNG, BMP, TIFF, PSD up to a certain size come uncompressed, pixel for pixel.)
function shownAsAppJpeg(index: number): boolean {
  if (!shownAsAppPicture(index)) return false;
  const ext = getFileExtension(imageFilePath.value[index] || '').toLowerCase();
  if (!['png', 'bmp', 'tif', 'tiff', 'psd', 'psb'].includes(ext)) return true;
  const { width, height } = imageNaturalSize.value[index];
  return width * height > BMP_PREVIEW_MAX_PIXELS;
}

// JPEG qualities of the backend (PNG_VIEWER_JPEG_QUALITY and FIT_PREVIEW_JPEG_QUALITY in t_image.rs): keep them in step.
const JPEG_QUALITY_FULL = 97;
const JPEG_QUALITY_FIT = 92;
// What is on screen: a tile or the fit preview of the backend (JPEG q92), a full-resolution picture made by the app
// (uncompressed or JPEG q97 for PNG, BMP, TIFF, PSD), or '' when the file itself is shown.
function jpegInfoText(index: number): string {
  const path = imageFilePath.value[index];
  const tile = tileOverlay.value;
  // A 1:1 tile (zoom 100 % or more) has the higher quality, a downscaled one the quality of the fit preview.
  if (tile && tile.path === path && isFullPictureUrl(tile.src)) return 'tile BMP (lossless)';
  if (tile && tile.path === path) return `tile JPEG q${tile.outW >= tile.x1 - tile.x0 ? JPEG_QUALITY_FULL : JPEG_QUALITY_FIT}`;
  const info = hybridSlot.value[index];
  if (info && info.path === path && !(info.fullSrc && imageSrc.value[index] === info.fullSrc)) return `preview JPEG q${JPEG_QUALITY_FIT}`;
  if (!shownAsAppPicture(index)) return '';
  if (!shownAsAppJpeg(index)) return 'full-res BMP (lossless)';
  const ext = getFileExtension(path || '').toLowerCase();
  return ['png', 'bmp', 'tif', 'tiff', 'psd', 'psb'].includes(ext) ? `full-res JPEG q${JPEG_QUALITY_FULL}` : 'JPEG (made by the app)';
}

// Resolution of the picture that is on screen now (what the GPU draws): the zoomed tile, the upscaled result or its
// reduced copy, the fit preview, or the full image.
function screenBitmapText(index: number): string {
  const path = imageFilePath.value[index];
  if (!path) return '';
  const upscaled = upscaledView.value;
  if (upscaled && upscaleLayer.value) {
    const reduced = upscaleReduced.shownSize.value;
    if (reduced) return `screen ${reduced.width}x${reduced.height} (reduced upscale)`;
    return `screen ${Math.round(upscaled.width)}x${Math.round(upscaled.height)} (upscale)`;
  }
  const tile = tileOverlay.value;
  if (tile && tile.path === path && tile.x1 > tile.x0) {
    const outH = Math.round(tile.outW * (tile.y1 - tile.y0) / (tile.x1 - tile.x0));
    return `screen ${tile.outW}x${outH} (tile)`;
  }
  const natural = imageNaturalSize.value[index];
  if (!(natural?.width > 0 && natural?.height > 0)) return '';
  const info = hybridSlot.value[index];
  const preview = info && info.path === path && !(info.fullSrc && imageSrc.value[index] === info.fullSrc);
  return `screen ${natural.width}x${natural.height}${preview ? ' (preview)' : ''}`;
}

function buildInfoTipLine(fields: InfoTipField[]): string {
  const segments: string[] = [];
  const index = activeImage.value;
  for (const field of fields) {
    switch (field) {
      case 'name': {
        const path = String(props.filePath || '');
        const name = path.split(/[\\/]/).pop() || '';
        if (name) segments.push(name);
        break;
      }
      case 'path':
        if (props.filePath) segments.push(String(props.filePath));
        break;
      case 'dimensions': {
        // An upscaled photo on screen: the size of the upscaled picture.
        const size = upscaledView.value ?? imageSizeRotated.value[index];
        const w = Math.round(size?.width || props.imageWidth || 0);
        const h = Math.round(size?.height || props.imageHeight || 0);
        if (w > 0 && h > 0) segments.push(`${w} x ${h}`);
        break;
      }
      case 'bitDepth':
        if (props.fileBitDepth > 0) {
          const text = `${props.fileBitDepth}b`;
          // Next to the dimensions it reads "10378 x 4900 x 8b".
          if (fields.includes('dimensions') && segments.length > 0 && /^\d+ x \d+$/.test(segments[segments.length - 1])) {
            segments[segments.length - 1] += ` x ${text}`;
          } else {
            segments.push(text);
          }
        }
        break;
      case 'size': {
        const text = formatInfoTipSize(props.fileSize);
        if (text) segments.push(text);
        break;
      }
      case 'created': {
        const text = props.fileCreatedAt > 0 ? formatTimestamp(props.fileCreatedAt, 'date_time') : '';
        if (text) segments.push(text);
        break;
      }
      case 'zoom':
        if (scale.value[index] > 0) segments.push(`${formatZoomPercent(scale.value[index] * (window.devicePixelRatio || 1) * 100 / (upscaledView.value?.factor || 1), config.settings.infoTipZoomDecimal === true)}%`);
        break;
      case 'jpeg':
        if (shownAsAppJpeg(index)) segments.push('JPEG');
        break;
      case 'flags':
        // Hybrid mode: the screen-sized preview is shown (full resolution not swapped in yet).
        if (tileOverlay.value && tileOverlay.value.path === imageFilePath.value[index]) segments.push('TILES');
        else if (imageNaturalSize.value[index].width > 0 && imageNaturalSize.value[index].width < imageSize.value[index].width * 0.98) segments.push('PREVIEW');
        if (hasSavedViewport.value || viewportLocked.value) segments.push(viewportLocked.value ? `VIEWPORT ${VIEWPORT_LOCK_MARK}` : 'VIEWPORT');
        if (zoomLocked.value) segments.push('LOCK');
        break;
      case 'upscale':
        // Result of the external upscaler on screen: HQ = the better (manual) model, LQ = the fast (automatic) one.
        if (upscaleLayer.value && upscaleLayer.value.path === imageFilePath.value[index]) {
          const manyModels = upscalerQualityModels(config.settings).length > 1;
          // HQ result: "UPSCALE <model>" (a custom result: its name without "custom:"), LQ: "UPSCALE LQ".
          const shownModel = upscaleLayer.value.model || '';
          const customShown = shownModel.startsWith('custom:');
          const modelLabel = customShown ? shownModel.slice('custom:'.length) : upscalerModelLabel(shownModel);
          segments.push(!upscalerHasQualityModel(config.settings) && !customShown ? 'UPSCALE'
            : upscaleLayer.value.quality || customShown ? ((manyModels || customShown) && modelLabel ? `UPSCALE ${modelLabel}` : 'UPSCALE')
            : 'UPSCALE LQ');
        }
        break;
    }
  }
  return segments.join(' | ');
}

const infoTipLines = computed<string[]>(() => {
  if (config.settings.infoTipEnabled === false || props.isSlideShow) return [];
  if (!props.filePath || loadError.value) return [];
  const line1 = buildInfoTipLine(parseInfoTipFields(config.settings.infoTipLine1, INFO_TIP_DEFAULT_LINE1));
  const line2 = buildInfoTipLine(parseInfoTipFields(config.settings.infoTipLine2, INFO_TIP_DEFAULT_LINE2));
  const line3 = buildInfoTipLine(parseInfoTipFields(config.settings.infoTipLine3, ''));
  return [line1, line2, line3].filter((line) => line.length > 0);
});

// Separate boxes: when the first line is narrower than the second one the stair shape looks odd,
// so the tooltip is then drawn as one block (like with the setting off).
const infoTipMeasureEl = ref<HTMLElement | null>(null);
const infoTipFirstNarrower = ref(false);
function measureInfoTip() {
  const el = infoTipMeasureEl.value;
  const spans = el ? Array.from(el.children) as HTMLElement[] : [];
  infoTipFirstNarrower.value = spans.length > 1 && spans[0].offsetWidth + 1 < spans[1].offsetWidth;
}
watch(() => [infoTipLines.value.join('\n'), config.settings.infoTipSeparateBoxes], () => {
  void nextTick(measureInfoTip);
}, { flush: 'post' });
onMounted(() => { void nextTick(measureInfoTip); });

// ---- Load timing (diagnostics, enabled by settings.showLoadTiming) ----------
const loadTimingText = ref('');
// Sharpening really applied to what is on screen (last part of the tooltip), worked out from what is shown now:
// the zoomed tile, the fit preview, or the original (not sharpened).
const sharpInfo = computed(() => {
  const slot = activeImage.value;
  const path = imageFilePath.value[slot];
  const tile = tileOverlay.value;
  if (tile && tile.path === path) return tileSharpInfo(tile.x1 - tile.x0, tile.outW);
  const info = hybridSlot.value[slot];
  if (info && info.path === path && !(info.fullSrc && imageSrc.value[slot] === info.fullSrc)) {
    return `sharp ${Math.min(100, Math.max(0, Number(config.settings.hybridSharpness ?? 40)))} (preview)`;
  }
  return 'sharp off (full resolution)';
});
const loadTimingShown = computed(() => {
  if (!config.settings.showLoadTiming) return '';
  const fields = parseLoadTimingFields(config.settings.loadTimingFields);
  const base = filterLoadTiming(loadTimingText.value, fields);
  const extra: string[] = [];
  if (sharpInfo.value && fields.includes('sharp')) extra.push(sharpInfo.value);
  const screen = fields.includes('screen') ? screenBitmapText(activeImage.value) : '';
  if (screen) extra.push(screen);
  const jpeg = fields.includes('jpeg') ? jpegInfoText(activeImage.value) : '';
  if (jpeg) extra.push(jpeg);
  return [base, ...extra].filter(Boolean).join(' | ');
});
// The timing text is kept up to date also while the tooltip is hidden (it is cheap), so switching it on shows the
// photo that is on screen now, not only the next one.
function tileSharpInfo(srcW: number, outW: number): string {
  if (srcW > outW * 1.05) return `sharp ${tileSharpness()} (tile)`;
  return pixelatedZoom() ? 'sharp off (tile 1:1, pixelated when enlarged)' : 'sharp off (tile 1:1)';
}
function reportLoadTiming(path: string, t0: number, loaded: LoadedImage, tSlot: number, tPaint: number, fromCache: boolean, stageMs = 0) {
  const r = (n: number) => Math.round(n);
  const p = loaded.perf;
  const parts = [
    p && !fromCache ? `fetch+header ${r(p.loaded - p.start)} ms` : 'preloaded (cache)',
    p && !fromCache ? `decode ${r(p.decoded - p.loaded)} ms` : '',
    stageMs > 0 ? `stage ${r(stageMs)} ms` : '',
    `show ${r(tPaint - tSlot)} ms`,
    `TOTAL ${r(tPaint - t0)} ms`,
    loaded.layout ? `${loaded.layout.width}x${loaded.layout.height} (fit ${loaded.naturalWidth}px)` : `${loaded.naturalWidth}x${loaded.naturalHeight}`,
  ].filter(Boolean);
  loadTimingText.value = parts.join(' | ');
  if (config.settings.showLoadTiming) console.info('[lap-load]', path, loadTimingText.value);
}

function loadImageResource(filePath?: string, meta?: { id?: number; version?: number; width?: number; height?: number; albumId?: number }, opts: { full?: boolean } = {}) {
  if (!filePath) {
    return Promise.reject(new Error('Missing file path'));
  }

  if (Number(props.fileType) === 3) return loadRawImage(filePath);

  const full = !!opts.full;
  const hybrid = !full && isHybridCandidate(filePath, meta);
  const cached = full ? undefined : preloadCache.get(filePath);
  if (cached) {
    return cached;
  }

  const loadPromise = new Promise<LoadedImage>((resolve, reject) => {
    let src = '';
    const perfStart = performance.now();
    let perfLoaded = 0;

    let img = new Image();
    img.decoding = 'async';

    // The element is kept in the result so a decoded neighbour stays in memory.
    const onLoaded = () => {
      perfLoaded = performance.now();
      let layout: { width: number; height: number } | undefined;
      if (hybrid) {
        const dims = hybridDims(filePath, meta);
        const resolved = resolveHybridLayout(img.naturalWidth, img.naturalHeight, dims.w, dims.h);
        if (resolved && resolved.width > img.naturalWidth * 1.05) {
          layout = resolved;
          hybridLayouts.set(src, { path: filePath, layout, meta });
          while (hybridLayouts.size > 24) {
            const oldest = hybridLayouts.keys().next().value;
            if (oldest === undefined) break;
            hybridLayouts.delete(oldest);
          }
        }
      }
      img.decode()
        .then(() => {
          resolve({
            src,
            naturalWidth: img.naturalWidth,
            naturalHeight: img.naturalHeight,
            layout,
            img,
            perf: { start: perfStart, loaded: perfLoaded, decoded: performance.now() },
          });
        })
        .catch(() => {
          resolve({
            src,
            naturalWidth: img.naturalWidth,
            naturalHeight: img.naturalHeight,
            layout,
            img,
          });
        });
    };

    const onFailed = () => {
      if (!full) preloadCache.delete(filePath);
      reject(new Error(`Error loading image: ${filePath}`));
    };
    // The opened photo of the standalone viewer may be on its way already: then that element is taken over.
    const load = () => {
      const ahead = takeLaunchImage(src);
      if (ahead) img = ahead;
      if (ahead?.complete && ahead.naturalWidth > 0) { onLoaded(); return; }
      img.addEventListener('load', onLoaded, { once: true });
      img.addEventListener('error', onFailed, { once: true });
      if (!ahead || ahead.complete) img.src = src;
    };

    if (hybrid) {
      const base = getPreviewUrl(meta?.id ?? props.fileId, filePath, false, meta?.version ?? props.fileVersion);
      if (base) {
        // A favourite or rated photo: its preview on disk is never pruned.
        const keep = filePath === props.filePath ? props.fileKeepPreview : meta?.keep === true;
        src = launchImageSrc(filePath, withQuery(base, fitQuery(hybridFitEdge(filePath, meta), hybridDiskCacheFor(filePath, meta), !!keep)));
        load();
        return;
      }
    }

    if (usesBackendPreviewFor(filePath, Number(props.fileType || 0), meta)) {
      src = fullResolutionSrc(Number(meta?.id ?? props.fileId) || 0, filePath, meta?.version ?? props.fileVersion);
      if (!src) {
        if (!full) preloadCache.delete(filePath);
        reject(new Error(`Failed to resolve RAW/TIFF preview source: ${filePath}`));
        return;
      }
      load();
      return;
    }

    try {
      src = getAssetSrc(filePath, props.fileVersion);
    } catch (error) {
      preloadCache.delete(filePath);
      reject(error);
      return;
    }

    if (!src) {
      preloadCache.delete(filePath);
      reject(new Error('Failed to resolve asset source'));
      return;
    }

    load();
  });

  if (!full) preloadCache.set(filePath, loadPromise);
  return loadPromise;
}

// ---- Neighbour preloading --------------------------------------------------
// Up to PRELOAD_AHEAD following and PRELOAD_BEHIND previous images are decoded
// and kept in memory (via preloadCache) so stepping through a folder is instant.
// A pixel budget keeps very large photos from using too much RAM.
const PRELOAD_PIXEL_BUDGET = 350_000_000;   // ~1.4 GB of decoded RGBA
let warmImageRequest = 0;

const neighborMeta = new Map<string, { id?: number; version?: number; width?: number; height?: number; albumId?: number; keep?: boolean }>();
function getNeighborPaths(): string[] {
  const list: Array<string | { path: string; id?: number; version?: number; width?: number; height?: number; album_id?: number; keep?: boolean }> =
    props.neighborFilePaths.length > 0 ? props.neighborFilePaths : [props.nextFilePath];
  const seen = new Set<string>();
  const out: string[] = [];
  neighborMeta.clear();
  for (const entry of list) {
    const path = typeof entry === 'string' ? entry : entry?.path;
    if (!path || path === props.filePath || seen.has(path)) continue;
    seen.add(path);
    out.push(path);
    if (typeof entry !== 'string') neighborMeta.set(path, { id: entry.id, version: entry.version, width: entry.width, height: entry.height, albumId: entry.album_id, keep: entry.keep });
  }
  return out;
}

// ---- Raster / decode pre-warming ---------------------------------------------
// A big photo shown through a CSS scale() makes the browser decode it and
// rasterise tiles lazily (black screen / thin strip, ~0.5 s delay on the first
// zoom to 100 %). Invisible, almost transparent copies of the image force that
// work to happen early: neighbours at fit size (instant navigation) and the
// current image at 1:1 (instant first zoom to 100 %).
const PRELOAD_BACKEND_COUNT = 6;
const NEIGHBOR_FULL_COUNT = 2;
const RASTER_WARM_MIN_PIXELS = 4_000_000;
const RASTER_WARM_NEIGHBORS = 4;
let rasterWarmHost: HTMLDivElement | null = null;
const rasterWarmFit = new Map<string, HTMLImageElement>();
let rasterWarmZoom: HTMLImageElement | null = null;
let rasterWarmZoomPath = '';
let rasterWarmZoomTimer: ReturnType<typeof setTimeout> | null = null;

function getRasterWarmHost(): HTMLDivElement | null {
  const parent = container.value as HTMLElement | null;
  if (!parent) return null;
  if (!rasterWarmHost || rasterWarmHost.parentElement !== parent) {
    rasterWarmHost = document.createElement('div');
    rasterWarmHost.setAttribute('aria-hidden', 'true');
    rasterWarmHost.style.cssText = 'position:absolute;left:0;top:0;width:100%;height:100%;overflow:hidden;opacity:0.004;pointer-events:none;z-index:-1;';
    parent.appendChild(rasterWarmHost);
  }
  return rasterWarmHost;
}

function makeWarmImage(src: string, width: number, height: number, left: number, top: number) {
  const el = new Image();
  el.decoding = 'async';
  el.alt = '';
  el.draggable = false;
  el.style.cssText = `position:absolute;max-width:none;width:${width}px;height:${height}px;left:${left}px;top:${top}px;`;
  el.src = src;
  return el;
}

function isWarmEligible(loaded: LoadedImage) {
  return !loaded.raw && (loaded.naturalWidth || 0) * (loaded.naturalHeight || 0) >= RASTER_WARM_MIN_PIXELS;
}

function pruneFitWarm(keepPaths: string[]) {
  const keep = new Set(keepPaths);
  for (const [path, el] of rasterWarmFit) {
    if (!keep.has(path)) {
      el.remove();
      rasterWarmFit.delete(path);
    }
  }
}

function warmFitRaster(path: string, loaded: LoadedImage) {
  if (!config.settings.rasterWarm) return;
  if (rasterWarmFit.has(path) || !isWarmEligible(loaded)) return;
  const host = getRasterWarmHost();
  const cw = containerSize.value.width;
  const ch = containerSize.value.height;
  if (!host || cw <= 0 || ch <= 0) return;
  const fit = Math.min(cw / loaded.naturalWidth, ch / loaded.naturalHeight, 1);
  const w = loaded.naturalWidth * fit;
  const h = loaded.naturalHeight * fit;
  const el = makeWarmImage(loaded.src, w, h, (cw - w) / 2, (ch - h) / 2);
  host.appendChild(el);
  rasterWarmFit.set(path, el);
}

function clearZoomWarm() {
  if (rasterWarmZoomTimer) { clearTimeout(rasterWarmZoomTimer); rasterWarmZoomTimer = null; }
  rasterWarmZoom?.remove();
  rasterWarmZoom = null;
  rasterWarmZoomPath = '';
}

function scheduleZoomWarm(path: string, loaded: LoadedImage) {
  if (rasterWarmZoomPath === path && rasterWarmZoom) return;
  clearZoomWarm();
  if (!config.settings.rasterWarm || !isWarmEligible(loaded)) return;
  rasterWarmZoomTimer = setTimeout(() => {
    rasterWarmZoomTimer = null;
    if (path !== props.filePath) return;
    const host = getRasterWarmHost();
    const cw = containerSize.value.width;
    const ch = containerSize.value.height;
    if (!host || cw <= 0 || ch <= 0) return;
    // 1:1 device pixels, centred, so the visible part is rasterised at 100 %.
    const dpr = window.devicePixelRatio || 1;
    const w = loaded.naturalWidth / dpr;
    const h = loaded.naturalHeight / dpr;
    rasterWarmZoom = makeWarmImage(loaded.src, w, h, (cw - w) / 2, (ch - h) / 2);
    rasterWarmZoomPath = path;
    host.appendChild(rasterWarmZoom);
  }, 250);
}

watch(() => config.settings.rasterWarm, (enabled) => {
  if (!enabled) disposeRasterWarm();
});

// Just before a new big photo replaces the current one, a probe that mirrors the
// real display layout (natural-size box scaled to fit) is attached almost
// transparently. Waiting for its decode and a few frames lets the browser do the
// expensive work while the previous photo is still on screen, so the new photo
// appears complete instead of building up from a thin strip.
async function stageForDisplay(loaded: LoadedImage, loadingId: number) {
  if (config.settings.stageBeforeShow === false) return;
  // Pictures made by the backend decode quickly and never build up as a strip, so no staging needed.
  if (isFullPictureUrl(loaded.src) || /^(https?:\/\/preview\.localhost|preview:\/\/)/.test(loaded.src)) return;
  if (!isWarmEligible(loaded)) return;
  const host = getRasterWarmHost();
  const cw = containerSize.value.width;
  const ch = containerSize.value.height;
  if (!host || cw <= 0 || ch <= 0) return;
  const fit = Math.min(cw / loaded.naturalWidth, ch / loaded.naturalHeight, 1);
  const el = new Image();
  el.decoding = 'async';
  el.alt = '';
  el.style.cssText = `position:absolute;max-width:none;left:50%;top:50%;width:${loaded.naturalWidth}px;height:${loaded.naturalHeight}px;margin-left:${-loaded.naturalWidth / 2}px;margin-top:${-loaded.naturalHeight / 2}px;transform:scale(${fit});will-change:transform;backface-visibility:hidden;`;
  el.src = loaded.src;
  host.appendChild(el);
  try {
    await Promise.race([el.decode(), new Promise<void>((resolve) => setTimeout(resolve, 2500))]);
    // The first photo of the standalone viewer replaces only a black window: nothing to hide the work behind, so no waiting.
    const frames = standaloneViewer.value && !firstImageReadyMarked ? 0 : 3;
    for (let i = 0; i < frames && loadingId === currentLoadingId.value; i++) await waitForNextPaint();
  } catch {
    // The real display path surfaces decode errors.
  } finally {
    el.remove();
  }
}

function disposeRasterWarm() {
  clearZoomWarm();
  rasterWarmFit.clear();
  rasterWarmHost?.remove();
  rasterWarmHost = null;
}

function warmNeighbors() {
  cancelWarmImageScheduling();
  const request = warmImageRequest;
  const paths = getNeighborPaths();
  pruneFitWarm(paths.slice(0, RASTER_WARM_NEIGHBORS));
  if (paths.length === 0) return;

  const isStale = () => request !== warmImageRequest;
  const step = async () => {
    let pixels = 0;
    for (const path of paths) {
      if (isStale()) return;
      if (Number(props.fileType) === 3) return;
      const meta = neighborMeta.get(path);
      // Backend-decoded formats (PSD, TIFF ...) are expensive to produce, so only
      // the nearest few are prepared, and only when their file id is known.
      if (usesBackendPreviewFor(path, 1, meta) && (!meta?.id || paths.indexOf(path) >= PRELOAD_BACKEND_COUNT)) continue;
      try {
        if (isStale()) return;
        const loaded = await loadImageResource(path, meta);
        pixels += (loaded.naturalWidth || 0) * (loaded.naturalHeight || 0);
        if (!isStale() && paths.indexOf(path) < RASTER_WARM_NEIGHBORS) warmFitRaster(path, loaded);
        // The nearest neighbours also get their full resolution prepared, so a drag to 100 % right
        // after stepping to them does not show the enlarged preview first.
        if (!isStale() && paths.indexOf(path) < NEIGHBOR_FULL_COUNT && isHybridCandidate(path, meta)
          && hybridLayouts.has(loaded.src) && !isHugeFull({ path, meta })) {
          void loadHybridFull({ path, meta } as HybridInfo).catch(() => {});
        } else if (!isStale() && paths.indexOf(path) < NEIGHBOR_FULL_COUNT && /\.(png|bmp)$/i.test(path) && usesTiles(path, meta)) {
          invoke('prepare_tile_source', { path }).catch(() => {});
        }
      } catch {
        // Ignore preload failures and let the main load path surface errors.
      }
      if (pixels > PRELOAD_PIXEL_BUDGET) return;
      // Yield between images so the UI thread is never starved.
      await new Promise<void>((resolve) => {
        if (typeof window !== 'undefined' && 'requestIdleCallback' in window) {
          warmImageIdleId = window.requestIdleCallback(() => { warmImageIdleId = null; resolve(); }, { timeout: 300 });
        } else {
          setTimeout(resolve, 0);
        }
      });
    }
  };

  warmImageTimeout = setTimeout(() => {
    warmImageTimeout = null;
    if (isStale()) return;
    void step();
  }, 150);
}

function cancelWarmImageScheduling() {
  warmImageRequest++;
  if (warmImageTimeout) {
    clearTimeout(warmImageTimeout);
    warmImageTimeout = null;
  }
  if (warmImageIdleId !== null && typeof window !== 'undefined' && 'cancelIdleCallback' in window) {
    window.cancelIdleCallback(warmImageIdleId);
    warmImageIdleId = null;
  }
}

function clearStalePreloadEntries(activeFilePath?: string, neighborPaths: string[] = []) {
  const keep = new Set<string>(neighborPaths);
  if (activeFilePath) keep.add(activeFilePath);

  for (const key of preloadCache.keys()) {
    if (!keep.has(key)) {
      preloadCache.delete(key);
    }
  }

}

function loadPlaceholderResource(src?: string) {
  return new Promise<{ src: string; naturalWidth: number; naturalHeight: number }>((resolve, reject) => {
    if (!src) {
      reject(new Error('Missing placeholder src'));
      return;
    }

    const img = new Image();
    img.decoding = 'async';
    img.onload = () => {
      img.decode()
        .then(() => resolve({ src, naturalWidth: img.naturalWidth, naturalHeight: img.naturalHeight }))
        .catch(() => resolve({ src, naturalWidth: img.naturalWidth, naturalHeight: img.naturalHeight }));
    };
    img.onerror = () => reject(new Error('Failed to load placeholder image'));
    img.src = src;
  });
}

function getCompatibleLayout(
  naturalWidth: number,
  naturalHeight: number,
  preferredWidth: number,
  preferredHeight: number,
) {
  if (!preferredWidth || !preferredHeight || !naturalWidth || !naturalHeight) {
    return { width: naturalWidth, height: naturalHeight };
  }

  const naturalRatio = naturalWidth / naturalHeight;
  const preferredRatio = preferredWidth / preferredHeight;
  return Math.abs(naturalRatio - preferredRatio) / naturalRatio <= 0.01
    ? { width: preferredWidth, height: preferredHeight }
    : { width: naturalWidth, height: naturalHeight };
}

function setImageSlot(
  slotIndex: number,
  filePath: string,
  src: string,
  naturalWidth: number,
  naturalHeight: number,
  layoutWidth: number = naturalWidth,
  layoutHeight: number = naturalHeight,
) {
  const hybridEntry = hybridLayouts.get(src);
  if (hybridEntry && hybridEntry.path === filePath) {
    layoutWidth = hybridEntry.layout.width;
    layoutHeight = hybridEntry.layout.height;
  }
  markHybridSlot(slotIndex, filePath, src, naturalWidth);
  imageNaturalSize.value[slotIndex] = { width: naturalWidth, height: naturalHeight };
  if (imageSrc.value[slotIndex] !== src) slotDecoded.value[slotIndex] = false;
  imageSrc.value[slotIndex] = src;
  imageFilePath.value[slotIndex] = filePath;
  imageRotate.value[slotIndex] = props.rotate;
  imageSize.value[slotIndex] = {
    width: layoutWidth,
    height: layoutHeight,
  };

  if (Math.abs(props.rotate % 180) === 90) {
    imageSizeRotated.value[slotIndex] = {
      width: layoutHeight,
      height: layoutWidth,
    };
  } else {
    imageSizeRotated.value[slotIndex] = {
      width: layoutWidth,
      height: layoutHeight,
    };
  }
}

const isDraggingNavBox = ref(false);
const navigatorViewport = computed(() => ({
  ...getViewportState(),
  viewportWidth: containerSize.value.width,
  viewportHeight: containerSize.value.height,
  rotate: imageRotate.value[activeImage.value],
  pannable: isGrabbing.value,
}));
function navigateImage(point: { normX: number; normY: number }) {
  if (viewportInputBlocked.value) return;
  noTransition.value = true;
  applyViewportState({ ...getViewportState(), ...point });
  requestAnimationFrame(() => { noTransition.value = false; });
}
function zoomNavigator(factor: number) {
  if (viewportInputBlocked.value) return;
  const size = containerSize.value;
  zoomImage(size.width / 2, size.height / 2,
    Math.min(maxScale.value, Math.max(minScale.value, scale.value[activeImage.value] * factor)));
}

onMounted(() => {
  // observe container size changes
  resizeObserver = new ResizeObserver(entries => {
    for (let entry of entries) {
      containerSize.value = {
        width: entry.contentRect.width,
        height: entry.contentRect.height,
      };
      mousePosition.value = { x: entry.contentRect.width / 2, y: entry.contentRect.height / 2 };
    }
  });

  if (container.value) {
    resizeObserver.observe(container.value);  // Observe container size changes
    updatePosition();   // Initial position calculation
    const el = container.value as HTMLElement;
    el.addEventListener('pointerdown', handlePinchPointerDown);
    el.addEventListener('pointermove', handlePinchPointerMove, { passive: false });
    el.addEventListener('pointerup', handlePinchPointerEnd);
    el.addEventListener('pointercancel', handlePinchPointerEnd);
    el.addEventListener('pointerleave', handlePinchPointerEnd);
  }
  // Global capture-phase fallback: in WebView2 some touchpad pinch events can
  // be intercepted before they bubble to the container element. Listening at
  // window with capture+passive:false guarantees we see them and can preventDefault.
  window.addEventListener('wheel', handleGlobalPinchWheel, { capture: true, passive: false });
});

onBeforeUnmount(() => {
  disposeRasterWarm();
  document.removeEventListener('mousemove', trackImageDragOut, true);
  document.documentElement.removeEventListener('mouseleave', trackImageDragOut);
  document.removeEventListener('mouseup', handleImageMouseUp, true);
  cancelClickZoom();
  endLoupe();
  rawAbortController?.abort();
  for (const url of rawObjectUrls) URL.revokeObjectURL(url);
  if (rawUpgradeTimer) clearTimeout(rawUpgradeTimer);
  rawObjectUrls.clear();
  cancelAnimationFrame(resizeTransitionFrame);
  if (debounceTimeout) clearTimeout(debounceTimeout);
  if (rawLoadingTimer) clearTimeout(rawLoadingTimer);
  if (resizeObserver && container.value) {
    resizeObserver.unobserve(container.value);
    resizeObserver.disconnect();
  }
  if (container.value) {
    const el = container.value as HTMLElement;
    el.removeEventListener('pointerdown', handlePinchPointerDown);
    el.removeEventListener('pointermove', handlePinchPointerMove);
    el.removeEventListener('pointerup', handlePinchPointerEnd);
    el.removeEventListener('pointercancel', handlePinchPointerEnd);
    el.removeEventListener('pointerleave', handlePinchPointerEnd);
  }
  window.removeEventListener('wheel', handleGlobalPinchWheel, { capture: true });
  if (loadingTimeout) { // Clear timeout on unmount
    clearTimeout(loadingTimeout);
  }
  if (navigatorAutoHideTimer) {
    clearTimeout(navigatorAutoHideTimer);
  }
  cancelWarmImageScheduling();
});

function handleGlobalPinchWheel(event: WheelEvent) {
  if (!event.ctrlKey) return;
  if (!container.value) return;
  const rect = (container.value as HTMLElement).getBoundingClientRect();
  if (
    event.clientX < rect.left || event.clientX > rect.right ||
    event.clientY < rect.top || event.clientY > rect.bottom
  ) return;
  event.preventDefault();
  event.stopPropagation();
  if (viewportInputBlocked.value) return;
  isWheelZooming.value = true;
  if (wheelZoomTimeout) clearTimeout(wheelZoomTimeout);
  wheelZoomTimeout = setTimeout(() => { isWheelZooming.value = false; }, 200);
  applyZoomFromWheel(event);
}

// Touchpad pinch is dispatched by Chromium as small-delta ctrl+wheel events
// (deltaY = -log(scale_change) * 96), while Ctrl+mouse-wheel sends deltaY ~100
// per notch. Use the browser-matching exp formula for pinch and the gentler
// notch-based wheelZoom for mouse so each input feels native.
function applyZoomFromWheel(event: WheelEvent) {
  if (viewportInputBlocked.value) return;
  const isPinch = event.ctrlKey && event.deltaMode === 0 && Math.abs(event.deltaY) < 50;
  if (!isPinch) {
    wheelZoom(event, 1);
    return;
  }
  const currentScale = scale.value[activeImage.value];
  let newScale = currentScale * Math.exp(-event.deltaY / 96);
  newScale = Math.min(Math.max(newScale, minScale.value), maxScale.value);
  if (container.value) {
    const rect = (container.value as HTMLElement).getBoundingClientRect();
    const containerSizeVal = containerSize.value;
    const x = ((event.clientX - rect.left) * containerSizeVal.width) / rect.width;
    const y = ((event.clientY - rect.top) * containerSizeVal.height) / rect.height;
    zoomImage(x, y, newScale);
  }
}

function handlePinchPointerDown(event: PointerEvent) {
  if (event.pointerType !== 'touch') return;
  stopFlick();
  activeTouchPointers.set(event.pointerId, { x: event.clientX, y: event.clientY });
  isTouchActive.value = true;
  if (activeTouchPointers.size === 1) {
    // Single-finger pan: track this pointer. Mark isDraggingImage so the
    // 0.3s CSS transform transition is suppressed and the image follows the
    // finger in real time (the existing mouse drag relies on the same flag).
    panPointerId = event.pointerId;
    panLastPos = { x: event.clientX, y: event.clientY };
    touchSwipeStart = { x: event.clientX, y: event.clientY };
    touchSwipeTriggered = false;
    isDraggingImage.value = true;
  } else if (activeTouchPointers.size === 2) {
    // Promote to pinch: cancel any in-flight pan
    panPointerId = null;
    const pts = Array.from(activeTouchPointers.values());
    pinchStartDistance = Math.hypot(pts[0].x - pts[1].x, pts[0].y - pts[1].y);
    pinchStartScale = scale.value[activeImage.value];
    pinchCenter = {
      x: (pts[0].x + pts[1].x) / 2,
      y: (pts[0].y + pts[1].y) / 2,
    };
    isPinching = true;
    isDraggingImage.value = false;
    // Suppress CSS transitions so the image tracks fingers in real time.
    isWheelZooming.value = true;
    if (wheelZoomTimeout) {
      clearTimeout(wheelZoomTimeout);
      wheelZoomTimeout = null;
    }
  }
}

function handlePinchPointerMove(event: PointerEvent) {
  if (event.pointerType !== 'touch') return;
  if (!activeTouchPointers.has(event.pointerId)) return;
  activeTouchPointers.set(event.pointerId, { x: event.clientX, y: event.clientY });

  // Pinch path
  if (isPinching && activeTouchPointers.size === 2 && pinchStartDistance > 0) {
    event.preventDefault();
    if (viewportInputBlocked.value) return;
    const pts = Array.from(activeTouchPointers.values());
    const distance = Math.hypot(pts[0].x - pts[1].x, pts[0].y - pts[1].y);
    if (distance < 1) return;
    let newScale = pinchStartScale * (distance / pinchStartDistance);
    newScale = Math.min(Math.max(newScale, minScale.value), maxScale.value);
    if (container.value) {
      const rect = (container.value as HTMLElement).getBoundingClientRect();
      const containerSizeVal = containerSize.value;
      const x = ((pinchCenter.x - rect.left) * containerSizeVal.width) / rect.width;
      const y = ((pinchCenter.y - rect.top) * containerSizeVal.height) / rect.height;
      zoomImage(x, y, newScale);
    }
    return;
  }

  // Single-finger path: pan when the image is bigger than the container,
  // otherwise interpret horizontal motion as a swipe to navigate prev/next.
  if (panPointerId === event.pointerId && activeTouchPointers.size === 1) {
    event.preventDefault();
    const imgIndex = activeImage.value;

    if (!isGrabbing.value && !props.isSlideShow) {
      if (touchSwipeTriggered) return;
      const totalX = event.clientX - touchSwipeStart.x;
      const totalY = event.clientY - touchSwipeStart.y;
      const absX = Math.abs(totalX);
      const absY = Math.abs(totalY);
      if (absX >= MOUSE_DRAG_NAV_THRESHOLD && absX > absY) {
        const direction = totalX < 0 ? 'next' : 'prev';
        navDirection.value = direction;
        emit('message-from-image-viewer', { message: direction });
        touchSwipeTriggered = true;
        isDraggingImage.value = false;
      }
      return;
    }

    if (viewportInputBlocked.value) return;
    const scaleVal = scale.value[imgIndex];
    const imgRotatedSize = imageSizeRotated.value[imgIndex];
    const containerSizeVal = containerSize.value;
    const scaledWidth = imgRotatedSize.width * scaleVal;
    const scaledHeight = imgRotatedSize.height * scaleVal;
    const dx = scaledWidth <= containerSizeVal.width ? 0 : event.clientX - panLastPos.x;
    const dy = scaledHeight <= containerSizeVal.height ? 0 : event.clientY - panLastPos.y;
    panLastPos = { x: event.clientX, y: event.clientY };
    if (dx === 0 && dy === 0) return;
    position.value[imgIndex].x += dx;
    position.value[imgIndex].y += dy;
    clampPosition();
  }
}

function handlePinchPointerEnd(event: PointerEvent) {
  if (event.pointerType !== 'touch') return;
  activeTouchPointers.delete(event.pointerId);
  if (event.pointerId === panPointerId) panPointerId = null;
  if (activeTouchPointers.size < 2) {
    pinchStartDistance = 0;
  }
  if (activeTouchPointers.size === 0) {
    isPinching = false;
    isTouchActive.value = false;
    isDraggingImage.value = false;
    if (wheelZoomTimeout) clearTimeout(wheelZoomTimeout);
    wheelZoomTimeout = setTimeout(() => {
      isWheelZooming.value = false;
    }, 50);
  }
}

const updatePosition = () => {
  if (container.value) {
    const rect = (container.value as HTMLElement).getBoundingClientRect();
    containerPos.value = { x: rect.left, y: rect.top };
  }
};

// Preloaded next images must not retain a different RAW display policy.
watch(rawDisplayKey, () => { preloadCache.clear(); fullCache.clear(); fullPixels.clear(); hybridLayouts.clear(); }, { flush: 'sync' });
watch(() => [config.settings.hybridPreview, config.settings.hybridSharpness, config.settings.hybridFilter], () => { preloadCache.clear(); fullCache.clear(); fullPixels.clear(); hybridLayouts.clear(); });
// Tiles made with another sharpening are dropped; the view asks for new ones.
watch(() => [config.settings.hybridTileSharpness, config.settings.hybridFilter, config.settings.zoomPixelated], () => {
  tilePre = null;
  tilePreImg = null;
  tileOverlay.value = null;
  onTileViewChange();
});

async function showOfflinePreview(filePath: string, loadingId: number) {
  if (loadingId !== currentLoadingId.value) return;
  if (loadingTimeout) { clearTimeout(loadingTimeout); loadingTimeout = null; }
  isLoading.value = false;
  rawRequestPending.value = false;
  if (imageFilePath.value[activeImage.value] === filePath && imageSrc.value[activeImage.value]) {
    offlinePreview.value = true;
    const size = imageNaturalSize.value[activeImage.value];
    maxScale.value = Math.max(scale.value[activeImage.value], Math.min(1, size.width / (imageSize.value[activeImage.value].width || 1)));
    return;
  }
  let loaded: LoadedImage | null = null;
  try {
    const cached = await preloadCache.get(filePath);
    if (cached) loaded = await loadPlaceholderResource(cached.src);
  } catch { /* Try thumbnail next. */ }
  if (!loaded && props.fileId) {
    const preview = getPreviewUrl(props.fileId, filePath, false, props.fileVersion);
    try { loaded = await loadPlaceholderResource(`${preview}${preview.includes('?') ? '&' : '?'}cachedOnly=true`); } catch { /* Try thumbnail next. */ }
  }
  if (!loaded) {
    try { loaded = await loadPlaceholderResource(await getEffectiveThumbnailSrc()); } catch { /* No local preview. */ }
  }
  if (loadingId !== currentLoadingId.value) return;
  offlinePreview.value = true;
  if (!loaded) {
    imageSrc.value = ['', ''];
    imageFilePath.value = ['', ''];
    loadError.value = true;
    return;
  }
  const slot = activeImage.value ^ 1;
  setImageSlot(slot, filePath, loaded.src, loaded.naturalWidth, loaded.naturalHeight);
  scale.value[slot] = 1;
  position.value[slot] = { x: 0, y: 0 };
  isZoomFit.value = true;
  maxScale.value = 1;
  onImageReady(slot);
}

// Watch file changes and the selected RAW preview source.
watch([
  () => props.filePath,
  () => props.fileVersion,
  () => Number(props.fileType || 0) === 3 ? `${rawDisplayKey()}:${rawSelectionVersion.value}:${JSON.stringify(rawOverride.value)}` : '',
  () => props.originalUnavailable,
], async ([newFilePath, newFileVersion, newRawThumbnailSource], [oldFilePath, oldFileVersion, oldRawThumbnailSource, oldUnavailable]) => {
  // Cancel previous loading
  if (rawUpgradeTimer) { clearTimeout(rawUpgradeTimer); rawUpgradeTimer = null; }
  rawAbortController?.abort();
  currentLoadingId.value++;
  const loadingId = currentLoadingId.value;
  cancelWarmImageScheduling();
  if (rasterWarmZoomPath !== String(newFilePath || '')) clearZoomWarm();
  if (
    newFilePath
    && newFilePath === oldFilePath
    && (newFileVersion !== oldFileVersion || newRawThumbnailSource !== oldRawThumbnailSource || (oldUnavailable && !props.originalUnavailable))
  ) {
    preloadCache.delete(newFilePath);
  }
  clearStalePreloadEntries(newFilePath || '', getNeighborPaths());

  if (loadingTimeout) {
    clearTimeout(loadingTimeout);
    loadingTimeout = null;
  }

  loadError.value = false; // Reset error state
  offlinePreview.value = false;
  maxScale.value = 10;

  if (!newFilePath) {
    isLoading.value = false;
    return;
  }

  if (props.originalUnavailable) {
    await showOfflinePreview(String(newFilePath), loadingId);
    return;
  }
  if (Number(props.fileType) === 3) isLoading.value = true;

  // Set timeout to show loading overlay if loading takes too long
  loadingTimeout = setTimeout(() => {
    isLoading.value = true;
  }, 500);

  const perfT0 = performance.now();
  // Only the first photo of the standalone viewer is written to its start-up log.
  const markStart = (stage: string) => { if (!firstImageReadyMarked) standaloneMark(stage); };
  markStart('photo requested');
  const wasPreloaded = preloadCache.has(String(newFilePath));
  const usesBackendPreview = usesBackendPreviewFor(String(newFilePath), Number(props.fileType || 0));
  const ffmpegExtensionsPromise = getFfmpegBackedPreviewExtensions();
  const isRawPreview = Number(props.fileType || 0) === 3;
  const requested = requestedRawOptions.value;
  const attemptedMode: RawMode | null = isRawPreview && !requested.preferPair
    ? requested.mode === 'embedded' ? 'embedded' : requested.autoBright ? 'brightened' : 'rendered'
    : null;

  try {
    const usesRealtimePreview = (await ffmpegExtensionsPromise).has(getFileExtension(newFilePath).toLowerCase());
    if (loadingId !== currentLoadingId.value) return;
    const imageResultPromise = loadImageResource(newFilePath)
      .then((loaded) => ({ kind: 'image' as const, loaded }));
    const keepCurrentRaw = isRawPreview && newFilePath === oldFilePath && !!rawSource.value;
    const thumbnailResultPromise = !keepCurrentRaw && (!isRawPreview || requestedRawOptions.value.mode === 'embedded' || requestedRawOptions.value.preferPair) && !usesRealtimePreview && ((usesBackendPreview && !isBackendPngPath(String(newFilePath))) || props.showThumbnailPlaceholder)
      ? getEffectiveThumbnailSrc()
        .then(async (src) => {
          if (!src) return { kind: 'thumbnail' as const, placeholder: null };
          try {
            return { kind: 'thumbnail' as const, placeholder: await loadPlaceholderResource(src) };
          } catch {
            return { kind: 'thumbnail' as const, placeholder: null };
          }
        })
        .catch(() => ({ kind: 'thumbnail' as const, placeholder: null }))
      : Promise.resolve({ kind: 'thumbnail' as const, placeholder: null });
    const firstResult = await Promise.race([imageResultPromise, thumbnailResultPromise]);
    let hasPreviewPlaceholder = false;

    if (firstResult.kind === 'thumbnail' && firstResult.placeholder) {
      if (loadingId !== currentLoadingId.value) return;
      const nextImageIndex = activeImage.value ^ 1;
      const layout = getCompatibleLayout(
        firstResult.placeholder.naturalWidth,
        firstResult.placeholder.naturalHeight,
        props.imageWidth,
        props.imageHeight,
      );
      setImageSlot(
        nextImageIndex,
        newFilePath,
        firstResult.placeholder.src,
        firstResult.placeholder.naturalWidth,
        firstResult.placeholder.naturalHeight,
        layout.width,
        layout.height,
      );
      onImageReady(nextImageIndex, true);
      hasPreviewPlaceholder = true;
      await nextTick();
      await waitForNextPaint();
    }

    const loaded = firstResult.kind === 'image'
      ? firstResult.loaded
      : (await imageResultPromise).loaded;
    if (loadingId !== currentLoadingId.value) {
      if (loaded.raw) { URL.revokeObjectURL(loaded.src); rawObjectUrls.delete(loaded.src); }
      return;
    }

    const perfStageStart = performance.now();
    markStart('photo loaded');
    await stageForDisplay(loaded, loadingId);
    const perfStage = performance.now() - perfStageStart;
    if (loadingId !== currentLoadingId.value) {
      if (loaded.raw) { URL.revokeObjectURL(loaded.src); rawObjectUrls.delete(loaded.src); }
      return;
    }

    if (loadingTimeout) {
      clearTimeout(loadingTimeout);
      loadingTimeout = null;
    }
    isLoading.value = false;

    nextTick(async () => {
      if (loadingId !== currentLoadingId.value) {
        if (loaded.raw) { URL.revokeObjectURL(loaded.src); rawObjectUrls.delete(loaded.src); }
        return;
      }
      if (loaded.raw) {
        rawRequestPending.value = false;
        rawSource.value = loaded.raw.source;
        // RAW-only requests do not query companions; retain the known pair.
        if (loaded.raw.pair !== null) resolvedRawPairLabel.value = loaded.raw.pair;
        rawEmbeddedUnavailable.value ||= loaded.raw.unavailable;
        if (attemptedMode && loaded.raw.source !== attemptedMode && loaded.raw.source !== 'image') {
          failedRawModes.value.add(attemptedMode);
        }
      }
      isZoomFit.value = props.isZoomFit;
      const activeIndex = activeImage.value;
      const showingPlaceholderForCurrentFile = hasPreviewPlaceholder
        && imageFilePath.value[activeIndex] === newFilePath;

      if (showingPlaceholderForCurrentFile) {
        noTransition.value = true;
        // Reuse the placeholder layout so replacing source pixels does not
        // change the displayed geometry. In particular, RAW thumbnails use
        // the complete image dimensions, preserving their scale on replacement.
        const placeholderLayout = getCompatibleLayout(
          loaded.naturalWidth,
          loaded.naturalHeight,
          imageSize.value[activeIndex].width,
          imageSize.value[activeIndex].height,
        );
        setImageSlot(
          activeIndex,
          newFilePath,
          loaded.src,
          loaded.naturalWidth,
          loaded.naturalHeight,
          placeholderLayout.width,
          placeholderLayout.height,
        );

        if (containerSize.value.width > 0 && isZoomFit.value) {
          // Orientation/aspect differences can change the placeholder layout.
          updateZoomFit(true);
        } else if (isRawPreview && containerSize.value.width > 0) {
          clampPosition(true);
        }

        setTimeout(() => {
          noTransition.value = false;
        }, 150);
      } else {
        const nextImageIndex = activeIndex ^ 1;
        scale.value[nextImageIndex] = 1;
        position.value[nextImageIndex] = { x: 0, y: 0 };
        const layout = isRawPreview
          ? getCompatibleLayout(loaded.naturalWidth, loaded.naturalHeight, props.imageWidth, props.imageHeight)
          : { width: loaded.naturalWidth, height: loaded.naturalHeight };
        setImageSlot(
          nextImageIndex,
          newFilePath,
          loaded.src,
          loaded.naturalWidth,
          loaded.naturalHeight,
          layout.width,
          layout.height,
        );
        // The previous photo stays on screen until the element of the new one has its picture.
        if (firstImageReadyMarked && imageSrc.value[activeIndex]) {
          await slotPictureReady(loaded.src);
          if (loadingId !== currentLoadingId.value) return;
        }
        onImageReady(nextImageIndex);
      }
      const perfSlot = performance.now();
      requestAnimationFrame(() => requestAnimationFrame(() => {
        if (loadingId === currentLoadingId.value) {
          scheduleZoomWarm(String(newFilePath), loaded);
          reportLoadTiming(String(newFilePath), perfT0, loaded, perfSlot, performance.now(), wasPreloaded, perfStage);
        }
      }));
      for (const url of rawObjectUrls) {
        if (!imageSrc.value.includes(url)) { URL.revokeObjectURL(url); rawObjectUrls.delete(url); }
      }
      warmNeighbors();
    });
  } catch (e) {
    console.error("Error getting asset source:", e);
    if (loadingId !== currentLoadingId.value) return;
    if (loadingTimeout) {
      clearTimeout(loadingTimeout);
      loadingTimeout = null;
    }
    isLoading.value = false;
    rawRequestPending.value = false;
    try {
      if (!await checkFileAccessibility(String(newFilePath))) {
        if (loadingId !== currentLoadingId.value) return;
        setFileAccessibility(String(newFilePath), false);
        await showOfflinePreview(String(newFilePath), loadingId);
        return;
      }
    } catch { /* Keep the decoding error if access could not be checked. */ }
    if (loadingId !== currentLoadingId.value) return;
    // Keep the displayed RAW preview and allow retrying a failed request.
    if (!isRawPreview || newFilePath !== oldFilePath || !rawSource.value) {
      loadError.value = true;
    }
  }
}, { immediate: true });

watch(() => props.fileId, () => {
  resolvedThumbnailSrc.value = '';
  resolvedThumbnailFileId.value = 0;
});

// watch thumbnail source changes to update placeholder if original is still loading
watch(displayThumbnailSrc, async (newThumbSrc) => {
  if (props.originalUnavailable || offlinePreview.value) return;
  if (Number(props.fileType) === 3) return;
  if (!newThumbSrc) return;
  const currentFilePath = props.filePath;
  if (!currentFilePath) return;
  const loadingId = currentLoadingId.value;

  const usesBackendPreview = usesBackendPreviewFor(currentFilePath, Number(props.fileType || 0));
  const ffmpegExtensions = await getFfmpegBackedPreviewExtensions();
  if (!usesBackendPreview || ffmpegExtensions.has(getFileExtension(currentFilePath).toLowerCase())) return;

  // Only update if we are still waiting for the full image OR if we are currently showing a stale placeholder
  const activeIndex = activeImage.value;
  
  // We check if it's the full original image by checking the src. 
  // For backend preview, the full image src is from getPreviewUrl.
  const fullImageSrc = fullResolutionSrc(Number(props.fileId) || 0, currentFilePath, props.fileVersion);
  const isCurrentlyShowingFullImage = imageSrc.value[activeIndex] === fullImageSrc;
  
  if (isCurrentlyShowingFullImage) return;

  try {
    const placeholder = await loadPlaceholderResource(newThumbSrc);
    // Never downgrade a full image that finished loading while the placeholder was decoding.
    if (loadingId !== currentLoadingId.value || offlinePreview.value || imageSrc.value.includes(fullImageSrc)) return;
    const layout = getCompatibleLayout(
      placeholder.naturalWidth,
      placeholder.naturalHeight,
      props.imageWidth,
      props.imageHeight,
    );
    // Check if we haven't switched files since we started loading the placeholder
    if (props.filePath === currentFilePath) {
      // If we are currently showing a placeholder for this file, just update it in place
      if (imageFilePath.value[activeIndex] === currentFilePath) {
        noTransition.value = true;
        setImageSlot(
          activeIndex,
          currentFilePath,
          placeholder.src,
          placeholder.naturalWidth,
          placeholder.naturalHeight,
          layout.width,
          layout.height,
        );
        // Important: update layout after size change
        if (isZoomFit.value) {
          updateZoomFit(true);
        } else {
          clampPosition(true);
        }
        setTimeout(() => { noTransition.value = false; }, 150);
      } else {
        // We might be in a slot transition, but showing the other slot's placeholder?
        // Let's just update the target slot if it's assigned to this file
        const targetIndex = imageFilePath.value[0] === currentFilePath ? 0 : (imageFilePath.value[1] === currentFilePath ? 1 : -1);
        if (targetIndex !== -1) {
          setImageSlot(
            targetIndex,
            currentFilePath,
            placeholder.src,
            placeholder.naturalWidth,
            placeholder.naturalHeight,
            layout.width,
            layout.height,
          );
        }
      }
    }
  } catch {
    // ignore
  }
});

// watch fileId / face toggle changes to fetch faces
watch(() => [props.fileId, config.settings.face.enabled], async ([newFileId, faceEnabled]) => {
  faces.value = []; // Clear previous faces
  if (faceEnabled && newFileId) {
    const result = await getFacesForFile(newFileId);
    if (result && result.length > 0) {
      // Parse bbox JSON string for each face
      faces.value = result.map((face: RawFace) => {
        try {
          return {
            ...face,
            bbox: JSON.parse(face.bbox)
          };
        } catch (e) {
          console.error("Error parsing face bbox", e);
          return null;
        }
      }).filter((f: Face | null) => f);
    }
  }
}, { immediate: true });

// watch rotate changes
watch(() => props.rotate, (newRotate) => {
  const activeIndex = activeImage.value;
  const inactiveIndex = activeIndex ^ 1;
  const currentFilePath = props.filePath || '';

  // Update only the buffer(s) that actually render the current file.
  // This avoids mutating the leaving slide during navigation.
  if (imageFilePath.value[activeIndex] === currentFilePath) {
    imageRotate.value[activeIndex] = newRotate;
  }
  if (imageFilePath.value[inactiveIndex] === currentFilePath) {
    imageRotate.value[inactiveIndex] = newRotate;
  }
});

watch(() => imageRotate.value[activeImage.value], (newValue) => {
  const imgIndex = activeImage.value;
  const imgSize = imageSize.value[imgIndex];
  
  // swap image width and height
  if (Math.abs(newValue % 180) === 90) {
    imageSizeRotated.value[imgIndex] = { 
      width: imgSize.height, 
      height: imgSize.width 
    };
  } else {
    imageSizeRotated.value[imgIndex] = { 
      width: imgSize.width,  
      height: imgSize.height 
    };
  }

  if (isZoomFit.value) {
    zoomFit();
  } else {
    clampPosition();
  }
});

// display zoom scale for a while
watch(() => scale.value[activeImage.value], (newValue) => {
  emit('scale', { 
    scale: newValue, 
    displayScale: getDisplayScale(newValue),
    minScale: minScale.value, 
    maxScale: maxScale.value 
  });
});

function resetNavigatorAutoHide() {
  if (navigatorAutoHideTimer) {
    clearTimeout(navigatorAutoHideTimer);
    navigatorAutoHideTimer = null;
  }
  navigatorAutoVisible.value = true;
  if (config.settings.navigatorViewMode === 0 || config.settings.navigatorViewMode === 5) {
    navigatorAutoHideTimer = setTimeout(() => {
      navigatorAutoVisible.value = false;
      navigatorAutoHideTimer = null;
    }, 3000);
  }
}

function pauseNavigatorAutoHide() {
  if (navigatorAutoHideTimer) {
    clearTimeout(navigatorAutoHideTimer);
    navigatorAutoHideTimer = null;
  }
}

watch(
  () => [
    config.settings.navigatorViewMode,
    scale.value[activeImage.value],
    position.value[activeImage.value].x,
    position.value[activeImage.value].y,
  ],
  resetNavigatorAutoHide,
  { immediate: true }
);
watch(
  () => [
    config.settings.navigatorViewMode,
    config.settings.navigatorZoomThreshold,
    config.settings.navigatorPortraitVisibleThreshold,
    scale.value[activeImage.value],
    containerSize.value.width,
    containerSize.value.height,
    imageSizeRotated.value[activeImage.value]?.width,
    imageSizeRotated.value[activeImage.value]?.height,
  ],
  () => updateNavigatorThreshold(),
  { immediate: true }
);

// watch zoom fit changes
watch(() => props.isZoomFit, (newValue) => {
  isZoomFit.value = newValue;
  if (skipNextZoomFitWatch) {
    // The change was caused by restoring a saved viewport; keep that viewport.
    skipNextZoomFitWatch = false;
    return;
  }
  if (viewportInputBlocked.value) {
    // A locked viewport stays as it is: refuse the switch to fit / 100 %.
    isZoomFit.value = false;
    if (newValue) emit('update:isZoomFit', false);
    return;
  }
  // The user took manual control of zoom: forget the pre-restore state.
  zoomFitBeforeRestore = null;
  updateZoomFit();
});

// A resize changes the coordinate system, not the user's zoom intent. Apply
// its fit/position before paint instead of displaying the old layout for 100ms
// and then animating from that stale position (especially after Teleport).
watch(containerSize, (size) => {
  if (size.width <= 0 || size.height <= 0) return;
  const image = imageSizeRotated.value[activeImage.value];
  if (image.width <= 0 || image.height <= 0) return;
  isResizingContainer.value = true;
  cancelAnimationFrame(resizeTransitionFrame);
  if (isZoomFit.value) zoomFit();
  else clampPosition();
  // Keep transitions disabled through a painted frame, including consecutive
  // resize notifications from the native fullscreen animation.
  resizeTransitionFrame = requestAnimationFrame(() => {
    resizeTransitionFrame = requestAnimationFrame(() => {
      isResizingContainer.value = false;
    });
  });
}, { flush: 'sync' });

// Image loading retains its existing deferred layout update.
let debounceTimeout: NodeJS.Timeout | null = null;
watch(() => imageSize.value, () => {
  if (debounceTimeout) clearTimeout(debounceTimeout);
  debounceTimeout = setTimeout(() => {
    if (isZoomFit.value) {
      zoomFit();
    } else {
      clampPosition();
    }
  }, 100); // Debounce for 100ms
});

// Called when the new image is fully loaded and ready to be shown
const onImageReady = (nextIndex: number, preserveLoading: boolean = false) => {
  if (!firstImageReadyMarked) { firstImageReadyMarked = true; standaloneMark('first image ready to show'); }
  // A placeholder is ready before the full image. It needs the same viewport
  // initialization, but must not dismiss the full-image loading indicator.
  if (!preserveLoading) {
    if (loadingTimeout) {
      clearTimeout(loadingTimeout);
      loadingTimeout = null;
    }
    isLoading.value = false;
  }
  noTransition.value = true;
  // A viewport belongs to the image content, not to its pixel dimensions.
  // Capture it before switching buffers so the next image can convert the
  // normalized viewport to its own rendered position.
  const previousImageIndex = activeImage.value;
  let previousViewport = getViewportState();
  const hasPreviousImage = imageSize.value[previousImageIndex].width > 0
    && imageSize.value[previousImageIndex].height > 0;
  const previousLocked = viewportLocked.value;
  if (previousLocked && config.settings.viewportLockMode === 1) {
    // Free-input lock: what is carried on is the protected viewport, not the temporarily changed one.
    const saved = standaloneViewer.value ? null : getSavedViewport(imageFilePath.value[previousImageIndex]);
    const previousWidth = imageSize.value[previousImageIndex].width;
    if (saved && previousWidth > 0) {
      const widthRatio = saved.sourceWidth > 0 ? saved.sourceWidth / previousWidth : 1;
      previousViewport = {
        ...previousViewport,
        scale: (saved.displayScale * widthRatio) / (window.devicePixelRatio || 1),
        normX: saved.normX,
        normY: saved.normY,
      };
    } else if (lockedSnapshot) {
      previousViewport = { ...previousViewport, ...lockedSnapshot };
    }
  }
  // Transitioning active image
  activeImage.value = nextIndex;
  if (standaloneViewer.value) {
    // Let the thumbnail grid know which photo is on screen now (after the buffers have switched).
    const shownPath = imageFilePath.value[nextIndex];
    void nextTick(() => { standaloneImageShown.value = shownPath; });
  }

  const applyZoom = () => {
    // A viewport saved for this file (zoom + position) wins over the current
    // zoom mode and over carrying the previous image's viewport across.
    const savedViewport = standaloneViewer.value ? null : getSavedViewport(imageFilePath.value[activeImage.value]);
    setHasSavedViewport(!!savedViewport);
    // The lock belongs to the saved viewport of the file. Optionally (setting) a locked viewport
    // is carried over to an image without its own saved viewport, and that image is locked too.
    const carryLockedViewport = !savedViewport && previousLocked && hasPreviousImage
      && config.settings.viewportLockCarry === true;
    viewportLocked.value = savedViewport ? savedViewport.locked === true : carryLockedViewport;
    let leavingSavedViewport = false;
    if (carryLockedViewport) {
      isZoomFit.value = false;
      if (props.isZoomFit) {
        skipNextZoomFitWatch = true;
        emit('update:isZoomFit', false);
      }
      applyViewportState(previousViewport, true);
      lockedSnapshot = { scale: previousViewport.scale, normX: previousViewport.normX, normY: previousViewport.normY };
      emit('viewport-change', getViewportState());
      setTimeout(() => {
        noTransition.value = false;
      }, 500);
      return;
    }
    if (savedViewport && restoreSavedViewport(savedViewport)) {
      setTimeout(() => {
        noTransition.value = false;
      }, 500);
      return;
    }
    if (!savedViewport && props.allowViewportFollow && followViewport.value && applyFollowedViewport()) {
      setTimeout(() => {
        noTransition.value = false;
      }, 500);
      return;
    }
    if (!savedViewport && zoomFitBeforeRestore !== null) {
      // The previous image was shown from a saved viewport and this one has
      // none: go back to the zoom mode that was active before the restore.
      leavingSavedViewport = true;
      const wasFit = zoomFitBeforeRestore;
      zoomFitBeforeRestore = null;
      // With zoom lock on, the locked zoom/position is carried over instead.
      if (wasFit && !zoomLocked.value) {
        isZoomFit.value = true;
        if (!props.isZoomFit) emit('update:isZoomFit', true);
      }
    }
    // If not in "zoom to fit" mode (or zoom is locked), perform a calculated
    // zoom to the cursor position / carry the previous viewport over.
    const zoomLockCarry = zoomLocked.value && hasPreviousImage;
    if (!isZoomFit.value || zoomLockCarry) {
      const imgIndex = activeImage.value;
      const imgSize = imageSize.value[imgIndex];
      const container = containerSize.value;
      if (hasPreviousImage && (zoomLockCarry || !leavingSavedViewport)) {
        // Never carry over absolute x/y offsets: they describe the previous
        // image's dimensions. Rebuild the position from normalized viewport
        // coordinates so image navigation and thumbnail replacement retain
        // the same relative point in the image.
        applyViewportState(previousViewport, true);
        // The silent restore avoids sync feedback, but consumers still need
        // the new file's dimensions and identity after the buffer switch.
        emit('viewport-change', getViewportState());
      } else {
        // Original logic: reset to center or zoom to cursor
        
        // Use current mouse position relative to container
        const cursorX = mousePosition.value.x - containerPos.value.x;
        const cursorY = mousePosition.value.y - containerPos.value.y;

        // Calculate a conceptual "before" state, as if the image was fitted to the container.
        const fitScale = capFitScale(Math.min(container.width / imgSize.width, container.height / imgSize.height));
        const initialPos = {
          x: (container.width - imgSize.width) / 2,
          y: (container.height - imgSize.height) / 2,
        };

        // Now, use the logic from zoomImage to transition from the "fit" state to the 100% state.
        const newScale = getActualSizeScale();
        const imageOffsetX = ((fitScale - newScale) * ((cursorX - initialPos.x) - imgSize.width / 2)) / fitScale;
        const imageOffsetY = ((fitScale - newScale) * ((cursorY - initialPos.y) - imgSize.height / 2)) / fitScale;
        
        scale.value[imgIndex] = newScale;
        position.value[imgIndex] = {
          x: initialPos.x + imageOffsetX,
          y: initialPos.y + imageOffsetY,
        };
        triggerRef(position);
        clampPosition(true);
      }

      // Also update the other image's position to match for smooth transitions
      // const otherImageIndex = activeImage.value ^ 1;
      // imageSrc.value[otherImageIndex] = '';
      // position.value[otherImageIndex] = position.value[activeImage.value];
    } else {
      // For isZoomFit, the original logic is fine.
      updateZoomFit(true);
    }

    setTimeout(() => {
      noTransition.value = false;
    }, 500);
  };

  if (containerSize.value.width > 0) {
    applyZoom();
  } else {
    const unwatch = watch(containerSize, (newSize) => {
      if (newSize.width > 0) {
        applyZoom();
        unwatch();
      }
    });
  }
};

const rotateView = (delta = 90) => {
  imageRotate.value[activeImage.value] += delta;
};

// ---- Typed zoom: type digits (e.g. 5 5) to set that zoom in percent ---------
let zoomDigits = '';
let zoomDigitsTimer: number | null = null;
const ZOOM_DIGITS_DELAY_MS = 700;

function setZoomPercent(percent: number): boolean {
  if (viewportInputBlocked.value) return false;
  const imgIndex = activeImage.value;
  const imgSize = imageSize.value[imgIndex];
  const container = containerSize.value;
  if (!(imgSize.width > 0) || !(container.width > 0) || !(percent > 0)) return false;
  const dpr = window.devicePixelRatio || 1;
  const factor = upscaledView.value?.factor || 1;
  const target = Math.min(Math.max(percent / 100 / dpr * factor, minScale.value), maxScale.value);
  zoomImage(container.width / 2, container.height / 2, target);
  toast.info(t('image_viewer.zoom_set', { zoom: formatZoomPercent(target * dpr * 100 / factor) }));
  return true;
}

// Current zoom in percent of the real pixels (not rounded).
function getZoomPercent(): number {
  return (scale.value[activeImage.value] || 0) * (window.devicePixelRatio || 1) * 100 / (upscaledView.value?.factor || 1);
}

function commitZoomDigits() {
  zoomDigitsTimer = null;
  const percent = Number(zoomDigits);
  zoomDigits = '';
  if (percent > 0) setZoomPercent(percent);
}

function typeZoomDigit(digit: string): boolean {
  if (!/^[0-9]$/.test(digit) || props.isSlideShow || viewportInputBlocked.value) return false;
  zoomDigits = (zoomDigits + digit).slice(-4);
  if (zoomDigitsTimer !== null) clearTimeout(zoomDigitsTimer);
  zoomDigitsTimer = window.setTimeout(commitZoomDigits, ZOOM_DIGITS_DELAY_MS);
  return true;
}

onBeforeUnmount(() => {
  if (zoomDigitsTimer !== null) clearTimeout(zoomDigitsTimer);
});

function toggleZoomLock(): boolean {
  if (standaloneViewer.value) return false;
  zoomLocked.value = !zoomLocked.value;
  toast.info(t(zoomLocked.value ? 'image_viewer.zoom_lock_on' : 'image_viewer.zoom_lock_off'));
  return zoomLocked.value;
}

const toggleZoomFit = () => {
  if (props.isSlideShow || viewportInputBlocked.value) return;
  // Zoomed in beyond fit: a double click always goes back to fit-to-screen.
  const fit = getFitScale();
  if (fit > 0 && scale.value[activeImage.value] > fit * 1.01) {
    zoomFit();
    if (!props.isZoomFit) emit('update:isZoomFit', true);
    return;
  }
  emit('update:isZoomFit', !props.isZoomFit);
};

// Explicit "fit to screen" (not a toggle).
const zoomFitScreen = () => {
  if (props.isSlideShow || viewportInputBlocked.value) return;
  zoomFit();
  if (!props.isZoomFit) emit('update:isZoomFit', true);
};

// Explicit 1:1 (actual pixels), at the mouse position like the click-and-hold zoom.
const zoomActualSize = () => {
  if (props.isSlideShow || viewportInputBlocked.value) return;
  if (props.isZoomFit) {
    emit('update:isZoomFit', false);   // the zoom-fit watcher then resets to 1:1
  } else {
    zoomReset();
  }
};

const updateZoomFit = (force: boolean = false) => {
  console.log('updateZoomFit');
  isZoomFit.value ? zoomFit(force) : zoomReset(force);

  // set the hide image to the same position
  // const nextImageIndex = activeImage.value ^ 1;
  // imageSrc.value[nextImageIndex] = '';
  // position.value[nextImageIndex] = position.value[activeImage.value];
};

// "Don't enlarge small photos": fit-to-screen never goes above 100 % (actual pixels).
function capFitScale(fit: number): number {
  // A photo with an upscaled result has the detail for the enlargement, so it may fill the screen.
  if (upscaleBoost.value) return fit;
  return config.settings.fitNoUpscale === true ? Math.min(fit, getActualSizeScale()) : fit;
}

watch(() => config.settings.fitNoUpscale, () => {
  if (isZoomFit.value && containerSize.value.width > 0) zoomFit(true);
});

// Zoom to fit image in container
const zoomFit = (force: boolean = false) => {
  console.log('zoomFit');
  const container = containerSize.value;
  const imgRotatedSize = imageSizeRotated.value[activeImage.value];
  
  const containerAspectRatio = container.width / container.height;
  const imageAspectRatio = imgRotatedSize.width / imgRotatedSize.height;

  const scale = capFitScale(containerAspectRatio > imageAspectRatio 
    ? container.height / imgRotatedSize.height
    : container.width / imgRotatedSize.width);

  // set position to center
  zoomImage(container.width / 2, container.height / 2, scale, force);
};

// Reset zoom level and position
const zoomReset = (force: boolean = false) => {
  console.log('zoomReset');
  updatePosition();
  const mousePos = mousePosition.value;
  const containerPosVal = containerPos.value;
  zoomImage(mousePos.x - containerPosVal.x, mousePos.y - containerPosVal.y, getActualSizeScale(), force);
};

let dragOutStart: { x: number; y: number; path: string; preview: number[] } | null = null;
function trackImageDragOut(event: MouseEvent) {
  const start = dragOutStart;
  if (!start || !(event.buttons & 1)) return;
  if (Math.hypot(event.clientX - start.x, event.clientY - start.y) < 6 || !isWindowDragEdge(event)) return;
  mouseDragNavDeltaX.value = 0;
  mouseDragNavDeltaY.value = 0;
  clickCandidate = null;
  finishImageMouseDrag(false);
  void startNativeFileDrag([start.path], start.preview).catch(error => {
    console.error('Native image drag failed:', error);
    toast.error(t('tooltip.drag_out.failed'));
  });
}

// ---- Click to zoom: a short left click on the picture zooms one step in around the click point,
// Ctrl+click one step out. With a delay > 0 the zoom waits so that a double click (fit / 100 %)
// can cancel it; with 0 it is immediate (and a double click then also zooms twice).
const CLICK_ZOOM_MAX_MOVE = 5;
let clickCandidate: { x: number; y: number; time: number; ctrl: boolean } | null = null;
let clickZoomTimer: ReturnType<typeof setTimeout> | null = null;

function cancelClickZoom() {
  if (clickZoomTimer) clearTimeout(clickZoomTimer);
  clickZoomTimer = null;
}

// A locked viewport is the "home" view of the photo (it takes the place of fit to screen): the zoom and position that
// were locked, from the saved viewport of the file (library window) or from the snapshot made when it was locked.
function getLockedHomeViewport(): { scale: number; normX: number; normY: number } | null {
  if (!viewportLocked.value) return null;
  const slot = activeImage.value;
  const width = imageSize.value[slot].width;
  const saved = standaloneViewer.value ? null : getSavedViewport(imageFilePath.value[slot]);
  if (saved && width > 0) {
    const widthRatio = saved.sourceWidth > 0 ? saved.sourceWidth / width : 1;
    return {
      scale: (saved.displayScale * widthRatio) / (window.devicePixelRatio || 1),
      normX: saved.normX,
      normY: saved.normY,
    };
  }
  return lockedSnapshot ? { ...lockedSnapshot } : null;
}

function isAtLockedHome(home: { scale: number; normX: number; normY: number }): boolean {
  const slot = activeImage.value;
  const state = getViewportState();
  if (!(home.scale > 0) || Math.abs(state.scale / home.scale - 1) > 0.01) return false;
  const size = imageSize.value[slot];
  return Math.abs(state.normX - home.normX) * size.width * state.scale < 4
    && Math.abs(state.normY - home.normY) * size.height * state.scale < 4;
}

// Double click with a locked viewport (input left free): from the locked view to 100 % under the cursor, from any
// other zoom or position back to the locked view. Returns false when it does not apply.
function lockedViewportDblClick(event: MouseEvent): boolean {
  if (!viewportLocked.value || config.settings.viewportLockMode !== 1 || props.isSlideShow) return false;
  if (!(imageSize.value[activeImage.value].width > 0)) return false;
  const home = getLockedHomeViewport();
  if (!home) return false;
  const actual = getActualSizeScale();
  startLoupeAnimation();
  if (!isAtLockedHome(home)) {
    applyViewportState(home);
  } else if (Math.abs(home.scale / actual - 1) < 0.01) {
    // The locked view is 100 % itself: the other view is fit to screen.
    zoomFit();
    if (!props.isZoomFit) emit('update:isZoomFit', true);
  } else {
    zoomImage(event.clientX - containerPos.value.x, event.clientY - containerPos.value.y, actual, true);
  }
  return true;
}

function onImageDblClick(event?: MouseEvent) {
  cancelClickZoom();
  if (event && lockedViewportDblClick(event)) return;
  toggleZoomFit();
}

function handleClickZoom(candidate: { x: number; y: number; time: number; ctrl: boolean }) {
  if (viewportInputBlocked.value || config.settings.clickToZoom !== true || props.isSlideShow || props.originalUnavailable || loadError.value || isLoading.value) return;
  if (!(imageSizeRotated.value[activeImage.value].width > 0)) return;
  // Second click of a double click: leave it to the dblclick handler.
  if (clickZoomTimer) { cancelClickZoom(); return; }
  const anchor = { x: candidate.x - containerPos.value.x, y: candidate.y - containerPos.value.y };
  const index = activeImage.value;
  const run = () => {
    clickZoomTimer = null;
    if (activeImage.value !== index || props.isSlideShow) return;
    if (candidate.ctrl) zoomOut(anchor); else zoomIn(anchor);
  };
  const delay = Math.max(0, Math.min(Number(config.settings.clickToZoomDelayMs) || 0, 1000));
  if (delay <= 0) run(); else clickZoomTimer = setTimeout(run, delay);
}

// ---- Press-and-hold "loupe": hold the left button to zoom to 100 % under the
// cursor (drag to pan); release to return to the previous zoom and position.
const LOUPE_HOLD_MS = 280;
const LOUPE_MOVE_TOLERANCE = 6;
let loupeTimer: ReturnType<typeof setTimeout> | null = null;
let loupeStart = { x: 0, y: 0 };
let loupeSaved: { index: number; scale: number; x: number; y: number } | null = null;

// The loupe jump (and the return) animate like step zooming, even while the button is held.
const loupeAnimating = ref(false);
let loupeAnimTimer: ReturnType<typeof setTimeout> | null = null;
function startLoupeAnimation() {
  loupeAnimating.value = true;
  if (loupeAnimTimer) clearTimeout(loupeAnimTimer);
  loupeAnimTimer = setTimeout(() => { loupeAnimating.value = false; loupeAnimTimer = null; }, 190);
}

function cancelLoupeTimer() {
  if (loupeTimer) clearTimeout(loupeTimer);
  loupeTimer = null;
}

function startLoupeTimer(event: MouseEvent) {
  cancelLoupeTimer();
  loupeStart = { x: event.clientX, y: event.clientY };
  if (props.isSlideShow || loadError.value || isLoading.value) return;
  prefetchActiveHybridFull();
  prefetchTileAtCursor(event, true);
  loupeTimer = setTimeout(() => {
    loupeTimer = null;
    beginLoupe();
  }, LOUPE_HOLD_MS);
}

function beginLoupe() {
  if (!isDraggingImage.value || loupeSaved) return;
  // With a locked viewport that blocks zoom and pan input, the locked view takes the place of fit to screen: the
  // loupe works there (dragging has no other job). Otherwise it is only for a picture shown whole; an already
  // zoomed picture is just panned.
  const lockedLoupe = viewportInputBlocked.value && !!getLockedHomeViewport();
  if (viewportInputBlocked.value && !lockedLoupe) return;
  if (!lockedLoupe && !isWholePictureVisible()) return;
  const index = activeImage.value;
  const target = getActualSizeScale();
  const current = scale.value[index];
  if (!(imageSizeRotated.value[index].width > 0) || Math.abs(current - target) / target < 0.01) return;

  updatePosition();
  clickCandidate = null;
  loupeSaved = { index, scale: current, x: position.value[index].x, y: position.value[index].y };
  emit('loupe-change', true);   // the viewer hides its top toolbar meanwhile
  startLoupeAnimation();
  zoomImage(loupeStart.x - containerPos.value.x, loupeStart.y - containerPos.value.y, target, true);
  window.addEventListener('mouseup', endLoupe, { once: true, capture: true });
}

function endLoupe() {
  cancelLoupeTimer();
  window.removeEventListener('mouseup', endLoupe, true);
  const saved = loupeSaved;
  loupeSaved = null;
  if (saved) emit('loupe-change', false);
  if (!saved || activeImage.value !== saved.index) return;
  startLoupeAnimation();
  scale.value[saved.index] = saved.scale;
  position.value[saved.index] = { x: saved.x, y: saved.y };
  clampPosition(true);
}

function releaseNoTransition() {
  requestAnimationFrame(() => requestAnimationFrame(() => { noTransition.value = false; }));
}

// start dragging
const handleImageMouseDown = (event: MouseEvent) => {
  if (isTouchActive.value) return; // touch path owns this gesture
  event.preventDefault();
  stopFlick();
  flickSamples.length = 0;
  updatePosition();

  if (event.button === 0) {     // left click: drag image
    if (!props.originalUnavailable && !props.isSlideShow && props.filePath) {
      dragOutStart = {
        x: event.clientX, y: event.clientY, path: props.filePath,
        preview: createDragPreview(event.target as HTMLImageElement),
      };
      document.addEventListener('mousemove', trackImageDragOut, true);
      document.documentElement.addEventListener('mouseleave', trackImageDragOut);
      document.addEventListener('mouseup', handleImageMouseUp, true);
    }
    isDraggingImage.value = true;
    clickCandidate = { x: event.clientX, y: event.clientY, time: performance.now(), ctrl: event.ctrlKey || event.metaKey };
    startLoupeTimer(event);
    lastMousePosition.value = { x: event.clientX, y: event.clientY };
    mouseDragNavDeltaX.value = 0;
    mouseDragNavDeltaY.value = 0;
    mouseDragNavTriggered.value = false;
  } else if (event.button === 2) { // right click: toggle zoom fit
    // TODO: use context menu
    // isZoomFit.value = !isZoomFit.value;
    // updateZoomFit();
  } else if (event.button === 1) { // middle button
    // emit('message-from-image', { message: 'showInfoPanel' });
  } else if (event.button === 3) {  // back button
    emit('message-from-image-viewer', { message: 'prev' });
  } else if (event.button === 4) {  // forward button
    emit('message-from-image-viewer', { message: 'next' });
  } 
};

const handleImageMouseMove = (event: MouseEvent) => {
  if (isTouchActive.value) return; // touch path owns this gesture
  // update mouse position
  mousePosition.value = { x: event.clientX, y: event.clientY };
  pointerInsideImage = true;
  updatePosition();
  onTileHover(event);

  if (!isDraggingImage.value) return;

  if (loupeTimer && Math.hypot(event.clientX - loupeStart.x, event.clientY - loupeStart.y) > LOUPE_MOVE_TOLERANCE) {
    cancelLoupeTimer();
  }
  if (clickCandidate && Math.hypot(event.clientX - clickCandidate.x, event.clientY - clickCandidate.y) > CLICK_ZOOM_MAX_MOVE) {
    clickCandidate = null;
  }
  latestMouseEvent.value = event;
  recordFlickSample(event);

  if (animationFrameId) {
    cancelAnimationFrame(animationFrameId);
  }

  animationFrameId = requestAnimationFrame(updateDragPosition);
};

// stop dragging
const handleImageMouseUp = (event?: MouseEvent) => {
  const candidate = mouseDragNavTriggered.value ? null : clickCandidate;
  clickCandidate = null;
  // Flick = a quick swipe released while the photo was being panned (not a click, loupe or swipe navigation).
  const flick = (isDraggingImage.value && !loupeSaved && !mouseDragNavTriggered.value && !candidate)
    ? computeFlick(event ? event.timeStamp : performance.now())
    : null;
  flickSamples.length = 0;
  finishImageMouseDrag(true);
  if (candidate && event && event.button === 0
      && Math.hypot(event.clientX - candidate.x, event.clientY - candidate.y) <= CLICK_ZOOM_MAX_MOVE
      && performance.now() - candidate.time < LOUPE_HOLD_MS) {
    handleClickZoom(candidate);
  } else if (flick) {
    startFlick(flick.vx, flick.vy, flick.tau);
  }
};

// ---- Flick: releasing the pen/mouse during a quick swipe lets the photo coast on (like LR3's FlickDrag).
// The speed comes from the last flickWindowMs of the drag (newer segments weigh more, half-life
// flickHalfLifeMs). The slide-out distance grows faster than linearly with speed (flickPower); the
// coasting decays exponentially and stops at the photo's edges.
// All tunables are in Settings (flickWindowMs, flickHalfLifeMs, flickStaleMs, flickMinSpeed, flickPower,
// flickSpeedPct, flickStrengthPct); these are the fixed ones.
const FLICK_TIME = 400;         // ms: slide-out distance = speed x this, at the reference speed
const FLICK_REF_SPEED = 1.5;    // px/ms
const FLICK_MIN_SPEED = 0.1;    // px/ms: slowest coasting that still starts
const FLICK_MIN_TRAVEL = 8;     // px moved within the window, otherwise it is a click / jitter
const FLICK_STOP_SPEED = 0.02;  // px/ms
const flickSamples: { x: number; y: number; t: number }[] = [];
let flickFrame: number | null = null;
let flickVx = 0, flickVy = 0, flickTau = 400, flickLast = 0;

function flickSetting(key: string, fallback: number, min: number, max: number): number {
  const value = Number((config.settings as any)[key]);
  return Number.isFinite(value) && (config.settings as any)[key] !== '' ? Math.min(Math.max(value, min), max) : fallback;
}

function recordFlickSample(event: MouseEvent) {
  if (config.settings.flickPan === false) return;
  flickSamples.push({ x: event.clientX, y: event.clientY, t: event.timeStamp });
  if (flickSamples.length > 16) flickSamples.shift();
}

function computeFlick(releaseT: number): { vx: number; vy: number; tau: number } | null {
  if (config.settings.flickPan === false) return null;
  const n = flickSamples.length;
  if (n < 2) return null;
  const last = flickSamples[n - 1];
  const windowMs = flickSetting('flickWindowMs', 150, 30, 500);
  const halfLife = flickSetting('flickHalfLifeMs', 40, 5, 500);
  const minSpeed = flickSetting('flickMinSpeed', 0.1, 0.01, 5);
  if (releaseT - last.t > flickSetting('flickStaleMs', 100, 10, 1000)) return null;
  let sumX = 0, sumY = 0, sumT = 0, k = n - 1;
  while (k > 0 && last.t - flickSamples[k - 1].t <= windowMs) {
    const dt = flickSamples[k].t - flickSamples[k - 1].t;
    if (dt > 0) {
      const w = Math.pow(0.5, (last.t - flickSamples[k].t) / halfLife);
      sumX += w * (flickSamples[k].x - flickSamples[k - 1].x);
      sumY += w * (flickSamples[k].y - flickSamples[k - 1].y);
      sumT += w * dt;
    }
    k--;
  }
  if (sumT < 10) return null;
  const first = flickSamples[Math.max(k, 0)];
  if (Math.hypot(last.x - first.x, last.y - first.y) < FLICK_MIN_TRAVEL) return null;
  const vx = sumX / sumT, vy = sumY / sumT;
  const speed = Math.hypot(vx, vy);
  if (speed < minSpeed) return null;
  // the pointer turned back at the very end: no flick
  const prev = flickSamples[n - 2];
  if ((last.x - prev.x) * vx + (last.y - prev.y) * vy < 0) return null;
  const strength = flickSetting('flickStrengthPct', 100, 5, 500) / 100;   // how far it coasts
  const speedFactor = flickSetting('flickSpeedPct', 100, 25, 400) / 100;  // how fast it starts
  const gain = Math.pow(speed / FLICK_REF_SPEED, flickSetting('flickPower', 1.5, 1, 3) - 1);
  // Exponential coasting: distance = v0 * tau. The distance depends on the pen speed and `strength` only, the
  // start speed v0 = pen speed x speedFactor, so a higher start speed makes the photo slow down sooner.
  const tau = Math.max(30, FLICK_TIME * gain * strength / speedFactor);
  return { vx: vx * speedFactor, vy: vy * speedFactor, tau };
}

function startFlick(vx: number, vy: number, tau: number) {
  stopFlick();
  if (viewportInputBlocked.value) return;
  const imgIndex = activeImage.value;
  const size = imageSizeRotated.value[imgIndex];
  const container = containerSize.value;
  const freePan = normalizePanMode(config.settings.panBeyondEdges) === PAN_FREE;
  // axes on which the photo does not overflow the window cannot be panned
  if (!exceedsContainer(size.width * scale.value[imgIndex], container.width) && !freePan) vx = 0;
  if (!exceedsContainer(size.height * scale.value[imgIndex], container.height) && !freePan) vy = 0;
  if (Math.hypot(vx, vy) < FLICK_MIN_SPEED) return;
  flickVx = vx; flickVy = vy; flickTau = tau;
  flickLast = performance.now();
  isFlicking.value = true;
  flickFrame = requestAnimationFrame(flickStep);
}

function flickStep(ts: number) {
  flickFrame = null;
  if (!isFlicking.value) return;
  if (viewportInputBlocked.value) { stopFlick(); return; }
  const dt = Math.min(Math.max(ts - flickLast, 0), 50);
  flickLast = ts;
  const k = Math.exp(-dt / flickTau);
  const dx = flickVx * flickTau * (1 - k);
  const dy = flickVy * flickTau * (1 - k);
  flickVx *= k; flickVy *= k;
  const pos = position.value[activeImage.value];
  const wantX = pos.x + dx, wantY = pos.y + dy;
  pos.x = wantX; pos.y = wantY;
  clampPosition();
  // stopped by an edge of the photo: that axis stops
  if (Math.abs(pos.x - wantX) > 0.5) flickVx = 0;
  if (Math.abs(pos.y - wantY) > 0.5) flickVy = 0;
  if (Math.hypot(flickVx, flickVy) < FLICK_STOP_SPEED) { stopFlick(); return; }
  flickFrame = requestAnimationFrame(flickStep);
}

function stopFlick() {
  if (flickFrame !== null) cancelAnimationFrame(flickFrame);
  flickFrame = null;
  isFlicking.value = false;
}

function finishImageMouseDrag(navigate: boolean) {
  if (animationFrameId) cancelAnimationFrame(animationFrameId);
  animationFrameId = null;
  // A quick swipe may release before its scheduled frame runs.
  if (navigate && isDraggingImage.value && latestMouseEvent.value) updateDragPosition();
  latestMouseEvent.value = null;
  endLoupe(); // after the final pan flush, so the restored view is not nudged
  if (navigate && mouseDragNavTriggered.value && Math.abs(mouseDragNavDeltaX.value) >= MOUSE_DRAG_NAV_THRESHOLD) {
    const direction = mouseDragNavDeltaX.value > 0 ? 'prev' : 'next';
    navDirection.value = direction;
    emit('message-from-image-viewer', { message: direction });
  }
  dragOutStart = null;
  document.removeEventListener('mousemove', trackImageDragOut, true);
  document.documentElement.removeEventListener('mouseleave', trackImageDragOut);
  document.removeEventListener('mouseup', handleImageMouseUp, true);
  isDraggingImage.value = false;
  mouseDragNavDeltaX.value = 0;
  mouseDragNavDeltaY.value = 0;
  mouseDragNavTriggered.value = false;
}

// mouse leave
// reset mouse position to the center when leaving the container
const handleImageMouseLeave = () => {
  clearTileHover();
  tileLastCursor = null;
  pointerInsideImage = false;
  // purpose: when clicking zoom fit/reset, the image will be centered
  // and the mouse position will be set to the center of the container
  const container = containerSize.value;
  mousePosition.value = { x: container.width / 2, y: container.height / 2 };
};

// The picture is larger than the window in this direction. At fit the scaled size equals the window size, but
// size * (window / size) is often a hair above the window size (floating point: 19632 * (3840 / 19632) =
// 3840.0000000000005), which made a fitted photo count as pannable, so a drag panned instead of zooming to 100 %.
function exceedsContainer(scaled: number, available: number): boolean {
  return scaled > available + 0.5;
}

const updateDragPosition = () => {
  const event = latestMouseEvent.value;
  if (!event || !isDraggingImage.value) return;
  if (viewportInputBlocked.value && !loupeSaved) {
    // The locked view stands for fit to screen: dragging from it jumps to 100 % (same as the drag loupe at fit).
    if (config.settings.fitDragLoupe !== false && !props.isSlideShow
      && Math.hypot(event.clientX - loupeStart.x, event.clientY - loupeStart.y) >= LOUPE_MOVE_TOLERANCE) {
      cancelLoupeTimer();
      beginLoupe();
      if (loupeSaved) lastMousePosition.value = { x: event.clientX, y: event.clientY };
    }
    animationFrameId = null;
    return;
  }

  const imgIndex = activeImage.value;
  const scaleVal = scale.value[imgIndex];
  const imageRotatedSize = imageSizeRotated.value[imgIndex];
  const container = containerSize.value;
  const lastPos = lastMousePosition.value;

  const scaledWidth = imageRotatedSize.width * scaleVal;
  const scaledHeight = imageRotatedSize.height * scaleVal;
  const rawDeltaX = event.clientX - lastPos.x;
  const rawDeltaY = event.clientY - lastPos.y;
  const canPan = exceedsContainer(scaledWidth, container.width) || exceedsContainer(scaledHeight, container.height);

  // In zoom-fit mode, horizontal drag acts like touchpad swipe navigation
  // only when the image cannot be panned in current viewport.
  if (isZoomFit.value && !props.isSlideShow && !canPan && !loupeSaved) {
    mouseDragNavDeltaX.value += rawDeltaX;
    mouseDragNavDeltaY.value += rawDeltaY;

    // Pen/mouse drag on a fit-to-window image: jump to 100% under the press
    // point and keep dragging to pan (released -> back to fit). Dragging an
    // already zoomed image pans it as usual.
    if (config.settings.fitDragLoupe !== false
      && Math.hypot(mouseDragNavDeltaX.value, mouseDragNavDeltaY.value) >= LOUPE_MOVE_TOLERANCE) {
      cancelLoupeTimer();
      beginLoupe();
      if (loupeSaved) {
        mouseDragNavDeltaX.value = 0;
        mouseDragNavDeltaY.value = 0;
        lastMousePosition.value = { x: event.clientX, y: event.clientY };
        animationFrameId = null;
        return;
      }
    }

    if (!mouseDragNavTriggered.value) {
      const absX = Math.abs(mouseDragNavDeltaX.value);
      const absY = Math.abs(mouseDragNavDeltaY.value);
      if (absX >= MOUSE_DRAG_NAV_THRESHOLD && absX > absY) {
        // Commit mouse swipe on release, so dragging onward to the window
        // edge can hand the original file to the OS instead of changing images.
        mouseDragNavTriggered.value = true;
      }
    }

    lastMousePosition.value = { x: event.clientX, y: event.clientY };
    animationFrameId = null;
    return;
  }

  const freePan = normalizePanMode(config.settings.panBeyondEdges) === PAN_FREE;
  const deltaX = !exceedsContainer(scaledWidth, container.width) && !freePan ? 0 : event.clientX - lastPos.x;
  const deltaY = !exceedsContainer(scaledHeight, container.height) && !freePan ? 0 : event.clientY - lastPos.y;

  position.value[imgIndex].x += deltaX;
  position.value[imgIndex].y += deltaY;

  lastMousePosition.value = { x: event.clientX, y: event.clientY };

  clampPosition();

  animationFrameId = null; // reset animation frame ID
};

// Simple reset - clear all swipe state
function resetSwipeState() {
  gestureType.value = 'none';
  horizontalDeltaAccumulator = 0;
  verticalDeltaAccumulator = 0;
  hasNavigatedThisGesture = false;
  lastDeltaX = 0;
  navDirection.value = '';
  noTransition.value = false;
  if (gestureResetTimeout) {
    clearTimeout(gestureResetTimeout);
    gestureResetTimeout = null;
  }
}

function handleTransitionEnd() {
  navDirection.value = '';
}

// mouse wheel zoom
function handleImageWheel(event: WheelEvent) {
  event.preventDefault();
  event.stopPropagation();
  stopFlick();
  updatePosition();

  // Touchpad pinch (and Ctrl+wheel) arrives as a wheel event with ctrlKey=true.
  // Treat it as a direct zoom, bypassing the swipe/nav gesture-detection path.
  if (event.ctrlKey) {
    if (viewportInputBlocked.value) return;
    isWheelZooming.value = true;
    if (wheelZoomTimeout) clearTimeout(wheelZoomTimeout);
    wheelZoomTimeout = setTimeout(() => {
      isWheelZooming.value = false;
    }, 200);
    applyZoomFromWheel(event);
    return;
  }

  // Simple touchpad detection: if there's horizontal delta, it's a touchpad
  // Mouse wheels only scroll vertically (deltaY only)
  // Once detected, stays true for the session (sticky)
  if (event.deltaX !== 0) {
    isTouchpadDevice = true;
  }
  
  const isTouchPad = isTouchpadDevice;

  // Reset timeout - when no events for 150ms, reset gesture state
  if (gestureResetTimeout) clearTimeout(gestureResetTimeout);
  gestureResetTimeout = setTimeout(() => {
    resetSwipeState();
  }, 150);

  if (isTouchPad) {
    // If already navigated this gesture, check if speed increased
    if (hasNavigatedThisGesture) {
      const speedIncreased = Math.abs(event.deltaX) > Math.abs(lastDeltaX) + 5;
      if (!speedIncreased) {
        lastDeltaX = event.deltaX;
        return; // Block - not a new intentional flick
      }
      // Speed increased - allow new navigation
      hasNavigatedThisGesture = false;
      horizontalDeltaAccumulator = 0;
    }
    lastDeltaX = event.deltaX;

    // Determine gesture direction
    if (gestureType.value === 'none') {
      horizontalDeltaAccumulator += event.deltaX;
      verticalDeltaAccumulator += event.deltaY;

      const absX = Math.abs(horizontalDeltaAccumulator);
      const absY = Math.abs(verticalDeltaAccumulator);

      if (absX > GESTURE_LOCK_THRESHOLD || absY > GESTURE_LOCK_THRESHOLD) {
        gestureType.value = absX > absY ? 'nav' : 'zoom';
      }
      return;
    }

    if (gestureType.value === 'nav') {
      horizontalDeltaAccumulator += event.deltaX;

      // Trigger navigation when threshold reached
      if (Math.abs(horizontalDeltaAccumulator) >= HORIZONTAL_NAV_THRESHOLD) {
        const direction = horizontalDeltaAccumulator > 0 ? 'next' : 'prev';
        navDirection.value = direction;
        hasNavigatedThisGesture = true;
        horizontalDeltaAccumulator = 0;
        gestureType.value = 'none'; // Allow new image to be centered
        emit('message-from-image-viewer', { message: direction });
      }
      return;
    }
  }

  // If we're here and it's a touchpad, gestureType must be 'zoom' or it's a regular mouse
  isWheelZooming.value = true;
  if (wheelZoomTimeout) clearTimeout(wheelZoomTimeout);
  wheelZoomTimeout = setTimeout(() => {
    isWheelZooming.value = false;
  }, 200);

  const zoomFactor = isTouchPad ? 1 : 0.1; // Adjust sensitivity

  // Touchpad always zooms; mouseWheelMode only affects regular mouse
  if (isTouchPad) {
    wheelZoom(event, zoomFactor);
  } else if (config.settings.mouseWheelMode === 0) {  // 0: previous/next image
    if (event.ctrlKey) {     // ctrl + mouse wheel: zoom in / out
      wheelZoom(event, zoomFactor);
    } else {
      emit('message-from-image-viewer', { message: event.deltaY < 0 ? 'prev' : 'next' });
    }
  } else if (config.settings.mouseWheelMode === 1) {  // 1: zoom in / out
    wheelZoom(event, zoomFactor);
  }
}

// wheel zoom - Industry standard fixed-step approach
function wheelZoom(event: WheelEvent, zoomFactor: number) {
  if (viewportInputBlocked.value) return;
  const currentScale = scale.value[activeImage.value];
  
  // Normalize delta to wheel "notches" (standard mouse ~100 per notch)
  let delta = event.deltaY;
  if (event.deltaMode === 1) { // DOM_DELTA_LINE
    delta *= 40;
  } else if (event.deltaMode === 2) { // DOM_DELTA_PAGE
    delta *= 800;
  }
  
  let newScale: number;
  if (!isTouchpadDevice && delta !== 0) {
    // Mouse wheel (also scripted wheel events): every event changes the zoom by exactly 1 percentage
    // point of real zoom (40 % -> 41 %), regardless of how large the reported delta is.
    // With an upscaled result on screen the zoom is shown in pixels of the original photo (its scale is `factor`
    // times larger), so the step is one percentage point of that zoom too.
    const dpr = window.devicePixelRatio || 1;
    const factor = upscaledView.value?.factor || 1;
    const percent = currentScale * dpr * 100 / factor;
    const events = Math.max(1, Math.round(Math.abs(delta) / 100));
    const targetPercent = delta < 0
      ? Math.floor(percent + 1e-6) + events
      : Math.max(1, Math.ceil(percent - 1e-6) - events);
    newScale = targetPercent / 100 / dpr * factor;
  } else {
    // Touchpad: smooth multiplicative zoom, 20 % per 100 delta units.
    const notches = Math.sign(delta) * (Math.abs(delta) / 100);
    const ZOOM_FACTOR = 0.2;
    newScale = currentScale * Math.pow(1 + ZOOM_FACTOR, -notches);
  }
  newScale = Math.min(Math.max(newScale, minScale.value), maxScale.value);

  // Zoom at cursor position in container layout coordinates.
  if (container.value) {
    const rect = (container.value as HTMLElement).getBoundingClientRect();
    const containerSizeVal = containerSize.value;
    const x = ((event.clientX - rect.left) * containerSizeVal.width) / rect.width;
    const y = ((event.clientY - rect.top) * containerSizeVal.height) / rect.height;
    zoomImage(x, y, newScale);
    return;
  }

  // Fallback for rare lifecycle gaps.
  const containerPosVal = containerPos.value;
  zoomImage(event.clientX - containerPosVal.x, event.clientY - containerPosVal.y, newScale);
}

function getFitWidthScale(): number {
  const container = containerSize.value;
  const rotated = imageSizeRotated.value[activeImage.value];
  if (!(container.width > 0) || !(rotated.width > 0)) return 0;
  return container.width / rotated.width;
}

// Discrete zoom levels (in real screen pixels per image pixel) used by the
// zoom in/out commands: 10, 20, 30, 50, 70, 100, 200 %, then larger steps.
const ZOOM_STEPS = [0.1, 0.2, 0.3, 0.5, 0.7, 1, 2, 3, 4, 5, 7, 10];

// The steps plus the "fit to width" zoom of the current image (when it is a sensible step). With an upscaled result
// on screen the zoom is shown in pixels of the original photo (100 % = the original at 1:1, the result's scale is
// `factor`), so the steps are multiplied by the factor: 70 % stays 70 % of the original and is not skipped.
function getZoomSteps(dpr: number): number[] {
  const factor = upscaledView.value?.factor || 1;
  const steps = ZOOM_STEPS.map(step => step * factor);
  if (typeof getFitWidthScale === 'function') {
    const fitWidth = getFitWidthScale() * dpr;
    if (fitWidth > 0.1 * factor && fitWidth < 10 * factor && !steps.some(step => Math.abs(step / fitWidth - 1) < 0.01)) {
      steps.push(fitWidth);
      steps.sort((a, b) => a - b);
    }
  }
  return steps;
}

// Step zoom (= / - keys, buttons) zooms around the cursor when it is over the viewer and the
// setting is on; otherwise (cursor outside, e.g. on a toolbar button) around the centre.
function stepZoomAnchor(): { x: number; y: number } {
  const container = containerSize.value;
  if (config.settings.zoomStepAtCursor !== false && pointerInsideImage) {
    const x = mousePosition.value.x - containerPos.value.x;
    const y = mousePosition.value.y - containerPos.value.y;
    if (x >= 0 && y >= 0 && x <= container.width && y <= container.height) return { x, y };
  }
  return { x: container.width / 2, y: container.height / 2 };
}

const zoomIn = (explicitAnchor?: { x: number; y: number }) => {
  if (viewportInputBlocked.value) return;
  const dpr = window.devicePixelRatio || 1;
  const current = scale.value[activeImage.value] * dpr;
  const next = getZoomSteps(dpr).find(step => step > current * 1.005);
  const newScale = Math.min(next !== undefined ? next / dpr : scale.value[activeImage.value], maxScale.value);
  const anchor = explicitAnchor ?? stepZoomAnchor();
  zoomImage(anchor.x, anchor.y, newScale);
};

const zoomOut = (explicitAnchor?: { x: number; y: number }) => {
  if (viewportInputBlocked.value) return;
  minScale.value = 0.1;
  const dpr = window.devicePixelRatio || 1;
  const current = scale.value[activeImage.value] * dpr;
  const previous = getZoomSteps(dpr).reverse().find(step => step < current * 0.995);
  const newScale = Math.max(previous !== undefined ? previous / dpr : minScale.value, minScale.value);
  const anchor = explicitAnchor ?? stepZoomAnchor();
  zoomImage(anchor.x, anchor.y, newScale);
};

const zoomFitWidth = () => {
  if (viewportInputBlocked.value) return;
  const target = getFitWidthScale();
  if (!(target > 0)) return;
  const container = containerSize.value;
  // Fit to width: show the top of the photo at the new zoom.
  zoomImage(container.width / 2, 0, Math.min(Math.max(target, 0.01), maxScale.value));
};

const zoomActual = () => {
  if (viewportInputBlocked.value) return;
  const container = containerSize.value;
  zoomImage(container.width / 2, container.height / 2, getActualSizeScale());
};

// Zoom image at cursor position
function zoomImage(cursorX: number, cursorY: number, newScale: number, force: boolean = false) {
  stopFlick();
  const imgIndex = activeImage.value;
  const currentScale = scale.value[imgIndex];
  const pos = position.value[imgIndex];
  const imgSize = imageSize.value[imgIndex];
  
  const imageOffsetX = ((currentScale - newScale) * ((cursorX - pos.x) - imgSize.width / 2)) / currentScale;
  const imageOffsetY = ((currentScale - newScale) * ((cursorY - pos.y) - imgSize.height / 2)) / currentScale;
  
  pos.x += imageOffsetX;
  pos.y += imageOffsetY;

  scale.value[imgIndex] = newScale;
  clampPosition(force);
}

// ---- Saved viewport (per-file zoom + position) ----------------------------
function setHasSavedViewport(value: boolean) {
  hasSavedViewport.value = value;
  // Always emit: a freshly mounted Image must resync the parent's flag.
  emit('saved-viewport-change', value);
}

function restoreSavedViewport(saved: SavedViewport): boolean {
  const imgIndex = activeImage.value;
  const imgSize = imageSize.value[imgIndex];
  if (!(imgSize.width > 0) || !(containerSize.value.width > 0)) return false;

  const dpr = window.devicePixelRatio || 1;
  // Keep the same real zoom even if the layout width differs from the save time.
  const widthRatio = saved.sourceWidth > 0 ? saved.sourceWidth / imgSize.width : 1;
  const scaleValue = (saved.displayScale * widthRatio) / dpr;

  if (zoomFitBeforeRestore === null) zoomFitBeforeRestore = props.isZoomFit;
  isZoomFit.value = false;
  if (props.isZoomFit) {
    skipNextZoomFitWatch = true;
    emit('update:isZoomFit', false);
  }

  applyViewportState({ scale: scaleValue, normX: saved.normX, normY: saved.normY }, true);
  emit('viewport-change', getViewportState());
  return true;
}

// Is a zoom (physical px per image px) at or below this image's fit-to-screen zoom?
function isScaleAtOrBelowFit(displayScale: number, sourceWidth: number): boolean {
  const fit = getFitScale();
  if (!(fit > 0)) return false;
  const imgSize = imageSize.value[activeImage.value];
  const widthRatio = sourceWidth > 0 && imgSize.width > 0 ? sourceWidth / imgSize.width : 1;
  return (displayScale * widthRatio) / (window.devicePixelRatio || 1) <= fit * 1.005;
}

// Follow mode: the next image takes over the shared viewport (and keeps it saved), unless the
// zoom would not exceed its fit-to-screen size; then it is shown fitted.
function applyFollowedViewport(): boolean {
  const shared = followViewport.value;
  const path = imageFilePath.value[activeImage.value];
  const imgSize = imageSize.value[activeImage.value];
  if (!shared || !path || !(imgSize.width > 0) || !(containerSize.value.width > 0)) return false;

  if (isScaleAtOrBelowFit(shared.displayScale, shared.sourceWidth)) {
    isZoomFit.value = true;
    if (!props.isZoomFit) emit('update:isZoomFit', true);
    zoomFit(true);
    return true;
  }
  if (!restoreSavedViewport({ ...shared, savedAt: Date.now() })) return false;
  persistCurrentViewport(path);
  setHasSavedViewport(true);
  return true;
}

function persistCurrentViewport(path: string) {
  const imgSize = imageSize.value[activeImage.value];
  const viewport = getViewportState();
  const entry = {
    displayScale: viewport.scale * (window.devicePixelRatio || 1),
    normX: viewport.normX,
    normY: viewport.normY,
    sourceWidth: imgSize.width,
  };
  setSavedViewport(path, entry);
  if (props.allowViewportFollow && followViewport.value) followViewport.value = entry;
}

// A change of zoom or position on an image with a saved viewport (or in follow mode) is saved
// and, in follow mode, becomes the viewport of the images opened next.
let viewportPersistTimer: ReturnType<typeof setTimeout> | null = null;
function schedulePersistViewport() {
  if (viewportLocked.value) return;
  if (!hasSavedViewport.value && !(props.allowViewportFollow && followViewport.value)) return;
  if (noTransition.value || loupeSaved || isLoading.value) return;
  if (viewportPersistTimer) clearTimeout(viewportPersistTimer);
  viewportPersistTimer = setTimeout(() => {
    viewportPersistTimer = null;
    const path = imageFilePath.value[activeImage.value];
    if (!path || path !== props.filePath || noTransition.value || loupeSaved) return;
    if (!(imageSize.value[activeImage.value].width > 0)) return;
    if (isAtFitScale()) {
      // Back at fit: the image no longer pins a viewport (the followed one stays as it is).
      if (hasSavedViewport.value && removeSavedViewport(path)) setHasSavedViewport(false);
      return;
    }
    persistCurrentViewport(path);
    setHasSavedViewport(true);
  }, 400);
}
watch(() => {
  const i = activeImage.value;
  return [scale.value[i], position.value[i]?.x, position.value[i]?.y];
}, schedulePersistViewport);

function getFitScale(): number {
  const container = containerSize.value;
  const rotated = imageSizeRotated.value[activeImage.value];
  if (!(container.width > 0) || !(container.height > 0) || !(rotated.width > 0) || !(rotated.height > 0)) return 0;
  return capFitScale(Math.min(container.width / rotated.width, container.height / rotated.height));
}

// True while the whole picture is on screen (fit to screen, or slightly zoomed out / just
// short of fit). Tolerant on purpose: a picture a few pixels past fit still counts as whole.
function isWholePictureVisible(): boolean {
  const container = containerSize.value;
  const rotated = imageSizeRotated.value[activeImage.value];
  if (!(container.width > 0) || !(container.height > 0) || !(rotated.width > 0) || !(rotated.height > 0)) return true;
  const s = scale.value[activeImage.value];
  return rotated.width * s <= container.width * 1.02 && rotated.height * s <= container.height * 1.02;
}

function isAtFitScale(): boolean {
  const fit = getFitScale();
  if (!(fit > 0)) return true;
  return Math.abs(scale.value[activeImage.value] / fit - 1) < 0.005;
}

function saveViewport(quiet = false): boolean {
  if (standaloneViewer.value) return false;
  if (viewportLocked.value) {
    toast.info(t('image_viewer.viewport_locked_hint'));
    return false;
  }
  const path = imageFilePath.value[activeImage.value];
  const imgSize = imageSize.value[activeImage.value];
  if (!path || path !== props.filePath || !(imgSize.width > 0)) return false;
  // isZoomFit is only the fit/actual *mode*; wheel and step zooming leave it
  // untouched. Compare the real scale with the fit scale instead.
  if (isAtFitScale()) {
    toast.info(t('image_viewer.viewport_fit_hint'));
    return false;
  }
  const viewport = getViewportState();
  const displayScale = viewport.scale * (window.devicePixelRatio || 1);
  setSavedViewport(path, {
    displayScale,
    normX: viewport.normX,
    normY: viewport.normY,
    sourceWidth: imgSize.width,
  });
  // The displayed image is now "pinned"; keep the mode that preceded it.
  setHasSavedViewport(true);
  // Image Viewer window: carry this viewport to every image opened next.
  if (props.allowViewportFollow) {
    followViewport.value = { displayScale, normX: viewport.normX, normY: viewport.normY, sourceWidth: imgSize.width };
  }
  if (!quiet) toast.success(t('image_viewer.viewport_saved', { zoom: Math.round(displayScale * 100) }));
  return true;
}

function clearSavedViewport(): boolean {
  if (viewportLocked.value) {
    toast.info(t('image_viewer.viewport_locked_hint'));
    return false;
  }
  const path = imageFilePath.value[activeImage.value];
  if (followViewport.value) {
    followViewport.value = null;
    if (path && removeSavedViewport(path)) setHasSavedViewport(false);
    toast.success(t('image_viewer.viewport_cleared'));
    return true;
  }
  if (!path || !removeSavedViewport(path)) {
    if (path) toast.info(t('image_viewer.viewport_none'));
    return false;
  }
  setHasSavedViewport(false);
  toast.success(t('image_viewer.viewport_cleared'));
  return true;
}

// Lock / unlock the viewport. A locked viewport cannot be changed by zoom or pan input and the
// lock is remembered with the saved viewport (also after closing the viewer / the app).
function toggleViewportLock(): boolean {
  if (props.isSlideShow) return false;
  if (viewportLocked.value) {
    viewportLocked.value = false;
    if (!standaloneViewer.value) setViewportLocked(imageFilePath.value[activeImage.value], false);
    toast.info(t('image_viewer.viewport_lock_off'));
    return false;
  }
  const path = imageFilePath.value[activeImage.value];
  if (!path || path !== props.filePath || !(imageSize.value[activeImage.value].width > 0)) return false;
  let savedAndLocked = false;
  if (!standaloneViewer.value) {
    if (!hasSavedViewport.value) {
      // No saved viewport yet: save the one on screen first, then lock it (nothing to save at fit).
      if (isAtFitScale()) {
        toast.info(t('image_viewer.viewport_lock_fit_hint'));
        return false;
      }
      if (!saveViewport(true)) return false;
      savedAndLocked = true;
    }
    // Make sure the stored viewport is the one that is shown right now.
    if (!isAtFitScale()) persistCurrentViewport(path);
    if (!setViewportLocked(path, true)) return false;
  } else if (isAtFitScale()) {
    toast.info(t('image_viewer.viewport_fit_hint'));
    return false;
  }
  const state = getViewportState();
  lockedSnapshot = { scale: state.scale, normX: state.normX, normY: state.normY };
  viewportLocked.value = true;
  storeLockedView();
  // Standalone viewer: locking the viewport also keeps it locked while changing photos.
  if (standaloneViewer.value) config.settings.viewportLockCarry = true;
  toast.success(t(savedAndLocked ? 'image_viewer.viewport_saved_locked' : 'image_viewer.viewport_lock_on'));
  return true;
}

function toggleSavedViewport() {
  if (hasSavedViewport.value) clearSavedViewport();
  else saveViewport();
}

function getViewportState() {
  const imgIndex = activeImage.value;
  const imgSize = imageSize.value[imgIndex];
  const scaleVal = scale.value[imgIndex];
  const container = containerSize.value;
  const pos = position.value[imgIndex];

  // Store the image-content point under the viewport center, not the rendered
  // x/y offset. That makes the viewport independent from source dimensions.
  const dx = container.width / 2 - (pos.x + imgSize.width / 2);
  const dy = container.height / 2 - (pos.y + imgSize.height / 2);
  const angle = imageRotate.value[imgIndex] * Math.PI / 180;
  const cos = Math.cos(angle);
  const sin = Math.sin(angle);
  const contentX = imgSize.width / 2 + (dx * cos + dy * sin) / scaleVal;
  const contentY = imgSize.height / 2 + (-dx * sin + dy * cos) / scaleVal;

  return {
    scale: scaleVal,
    normX: Math.min(Math.max(contentX / imgSize.width, 0), 1),
    normY: Math.min(Math.max(contentY / imgSize.height, 0), 1),
    sourceWidth: imgSize.width,
    sourceHeight: imgSize.height,
    fileId: props.fileId,
    viewportWidth: container.width,
    viewportHeight: container.height,
    rotate: imageRotate.value[imgIndex],
    pannable: isGrabbing.value,
  };
}

function applyViewportState(viewport: { scale?: number; normX?: number; normY?: number }, silent = false) {
  if (!viewport || typeof viewport.scale !== 'number') return;

  const imgIndex = activeImage.value;
  const imgSize = imageSize.value[imgIndex];
  const container = containerSize.value;
  const safeScale = Math.min(Math.max(viewport.scale, minScale.value), maxScale.value);

  scale.value[imgIndex] = safeScale;

  const normX = Math.min(Math.max(viewport.normX ?? 0.5, 0), 1);
  const normY = Math.min(Math.max(viewport.normY ?? 0.5, 0), 1);
  const localX = (normX - 0.5) * imgSize.width * safeScale;
  const localY = (normY - 0.5) * imgSize.height * safeScale;
  const angle = imageRotate.value[imgIndex] * Math.PI / 180;
  const cos = Math.cos(angle);
  const sin = Math.sin(angle);
  const rotatedX = localX * cos - localY * sin;
  const rotatedY = localX * sin + localY * cos;

  position.value[imgIndex].x = container.width / 2 - imgSize.width / 2 - rotatedX;
  position.value[imgIndex].y = container.height / 2 - imgSize.height / 2 - rotatedY;

  if (silent) {
    // Sync path: disable transition for this frame to avoid trailing.
    noTransition.value = true;
  }

  suppressViewportEmit.value = silent;
  clampPosition(true);
  suppressViewportEmit.value = false;

  if (silent) {
    requestAnimationFrame(() => {
      noTransition.value = false;
    });
  }
}

// Keyboard panning (arrow keys): which axes of the photo overflow the window (only those can be moved).
function getPanAxes(): { x: boolean; y: boolean } {
  const imgIndex = activeImage.value;
  const rotated = imageSizeRotated.value[imgIndex];
  const scaleVal = scale.value[imgIndex];
  const container = containerSize.value;
  if (!rotated || !container) return { x: false, y: false };
  return {
    x: Math.floor(rotated.width * scaleVal) > container.width,
    y: Math.floor(rotated.height * scaleVal) > container.height,
  };
}

// Moves the view over the photo by dx/dy screen pixels (positive: right/down, like scrolling). Returns true when
// the photo really moved (false at the edge or when the axis does not overflow).
function panBy(dx: number, dy: number, instant = true): boolean {
  const axes = getPanAxes();
  const moveX = axes.x ? dx : 0;
  const moveY = axes.y ? dy : 0;
  if (!moveX && !moveY) return false;
  const pos = position.value[activeImage.value];
  const beforeX = pos.x;
  const beforeY = pos.y;
  if (instant) noTransition.value = true;
  pos.x -= moveX;
  pos.y -= moveY;
  clampPosition(true);
  return Math.abs(pos.x - beforeX) > 0.01 || Math.abs(pos.y - beforeY) > 0.01;
}

function endKeyboardPan() {
  if (!noTransition.value) return;
  requestAnimationFrame(() => { noTransition.value = false; });
}

// Ensure image stays within container
function clampPosition(force: boolean = false) {
  // Skip clamping during horizontal swipe to avoid jitter
  if (!force && gestureType.value === 'nav') return;
  
  const imgIndex = activeImage.value;
  const imgRotatedSize = imageSizeRotated.value[imgIndex];
  const imgSize = imageSize.value[imgIndex];
  const scaleVal = scale.value[imgIndex];
  const container = containerSize.value;
  const pos = position.value[imgIndex];

  const paddingX = (imgRotatedSize.width * scaleVal - imgSize.width) / 2;
  const paddingY = (imgRotatedSize.height * scaleVal - imgSize.height) / 2;
  const maxX = container.width - imgRotatedSize.width * scaleVal + paddingX;
  const maxY = container.height - imgRotatedSize.height * scaleVal + paddingY;

  isGrabbing.value = false;
  // Optional: let the photo be dragged past the screen edges, keeping a strip of it visible.
  //  vertical: only up/down (when the photo is taller than the screen);
  //  free: every direction, also on an axis where the photo is smaller than the screen.
  const minVisible = 100;
  const panMode = normalizePanMode(config.settings.panBeyondEdges);
  const overflowX = Math.floor(imgRotatedSize.width * scaleVal) > container.width;
  const overflowY = Math.floor(imgRotatedSize.height * scaleVal) > container.height;
  if (panMode === PAN_FREE && (overflowX || overflowY)) {
    const fullW = imgRotatedSize.width * scaleVal;
    const fullH = imgRotatedSize.height * scaleVal;
    // Left/top edge of the photo may range from (minVisible - size) to (container - minVisible).
    pos.x = Math.min(Math.max(pos.x, minVisible - fullW + paddingX), container.width - minVisible + paddingX);
    pos.y = Math.min(Math.max(pos.y, minVisible - fullH + paddingY), container.height - minVisible + paddingY);
    isGrabbing.value = true;
  } else {
    const overY = panMode === PAN_VERTICAL ? Math.max(0, container.height - minVisible) : 0;
    if (overflowX) {
      pos.x = Math.min(Math.max(pos.x, maxX), paddingX);
      isGrabbing.value = true;
    } else {
      pos.x = (container.width - imgSize.width) / 2;
    }
    if (overflowY) {
      pos.y = Math.min(Math.max(pos.y, maxY - overY), paddingY + overY);
      isGrabbing.value = true;
    } else {
      pos.y = (container.height - imgSize.height) / 2;
    }
  }
  triggerRef(position);

  if (!suppressViewportEmit.value) {
    emit('viewport-change', getViewportState());
  }
};

// ---- Upscaling of small photos by an external program (see t_upscale.rs and common/upscaler.ts) ----
// The result (a bitmap with several times the pixels) is shown as a layer over the photo, in the same box, so
// zoom, rotation and panning stay those of the original. Automatic for photos smaller than the screen (setting),
// or by hand with the shortcut / toolbar button. A result already in the disk cache is shown at once.
const UPSCALE_AUTO_DELAY_MS = 300;        // quick browsing does not start a job for every photo it passes
const UPSCALE_MIN_GAIN = 1.1;             // the photo must be at least this much smaller than the screen (pixels)
const UPSCALE_MAX_PIXELS = 8_000_000;     // same limit as the backend
let upscaleJob = 0;
let upscaleJobPath = '';
let upscaleJobMode: 'cache' | 'auto' | 'manual' | 'custom' = 'cache';
let upscaleAutoTimer: ReturnType<typeof setTimeout> | null = null;
let upscaleEvalQueued = false;
const upscaleDismissed = new Set<string>();   // photos where the result was switched off by hand

const upscaleState = computed(() => upscalePending.value ? 'pending' : upscaleBoost.value ? 'on' : 'off');
watch(upscaleState, (value) => emit('upscale-change', value), { immediate: true });

function onUpscaleLoad(event: Event) {
  const img = event.target as HTMLImageElement;
  if (upscaleLayer.value) { upscaleLayer.value.width = img.naturalWidth; upscaleLayer.value.height = img.naturalHeight; }
  upscaleShown.value = true;
  scheduleUpscaleScaled();
}

// ---------------------------------------------------------------------------------------------------------------
// A bitmap shown much smaller than it is (the full photo at fit to screen, an upscaled result with several times the
// pixels) is scaled down by the GPU with a bilinear filter, which makes moire on fine patterns (a shirt, a fabric).
// When it is shown smaller than 90 % of its size, a copy reduced to the exact size on screen with the browser's high
// quality filter is drawn over it (made again after each zoom, once the zoom stops). Huge photos are left out: they
// are shown from a preview the size of the screen (hybrid mode).
// ---------------------------------------------------------------------------------------------------------------
const REDUCED_MAX_PIXELS = 60_000_000;
function createReducedCopy(
  getImg: () => HTMLImageElement | null,
  getCanvas: () => HTMLCanvasElement | null,
  getKey: () => string | null,
  // Makes the reduced bitmap (e.g. by the backend with the filter and sharpening of the Settings); null: the browser.
  makeBitmap: ((width: number, height: number) => Promise<ImageBitmap>) | null = null,
) {
  const made = ref<{ key: string; scale: number; width: number; height: number } | null>(null);
  let job = 0;
  let timer: ReturnType<typeof setTimeout> | null = null;
  const visible = computed(() => {
    const copy = made.value;
    const key = getKey();
    if (!copy || !key || copy.key !== key) return false;
    const ratio = scale.value[activeImage.value] / copy.scale;
    return ratio >= 0.97 && ratio <= 1.03;   // made for this zoom only (otherwise the full bitmap until a new one)
  });
  async function make() {
    const current = ++job;
    const key = getKey();
    const img = getImg();
    const canvas = getCanvas();
    if (!key || !img || !canvas || !img.complete || img.naturalWidth <= 0 || img.naturalWidth * img.naturalHeight > REDUCED_MAX_PIXELS) { made.value = null; return; }
    const rect = img.getBoundingClientRect();
    const dpr = window.devicePixelRatio || 1;
    let width = Math.round(rect.width * dpr), height = Math.round(rect.height * dpr);
    // Turned by 90 degrees: the box on screen is the other way round.
    const natural = img.naturalWidth / img.naturalHeight;
    if (width > 0 && height > 0 && Math.abs(height / width - natural) < Math.abs(width / height - natural)) [width, height] = [height, width];
    // Only clearly bigger bitmaps (a mild reduction by the GPU looks sharper than a copy), and only when the size on
    // screen is settled (not in the middle of a zoom or slide animation).
    if (width <= 0 || height <= 0 || width >= img.naturalWidth * 0.67) { made.value = null; return; }
    await new Promise((resolve) => setTimeout(resolve, 120));
    if (current !== job) return;
    const again = img.getBoundingClientRect();
    if (Math.abs(again.width - rect.width) > 1 || Math.abs(again.height - rect.height) > 1) { schedule(); return; }
    const forScale = scale.value[activeImage.value];
    if (made.value && made.value.key === key && made.value.width === width && made.value.height === height) {
      made.value = { ...made.value, scale: forScale };
      return;
    }
    if (makeBitmap) {
      try {
        const bitmap = await makeBitmap(width, height);
        if (current !== job || getKey() !== key) { bitmap.close(); return; }
        canvas.width = bitmap.width;
        canvas.height = bitmap.height;
        const ctx = canvas.getContext('2d');
        ctx?.clearRect(0, 0, bitmap.width, bitmap.height);
        ctx?.drawImage(bitmap, 0, 0);
        bitmap.close();
        made.value = { key, scale: forScale, width, height };
        return;
      } catch {
        if (current !== job) return;   // the browser's way below
      }
    }
    try {
      // Halved step by step first: one big step with the 'high' (bicubic) filter samples only a few source pixels per
      // screen pixel and still makes moire when the reduction is large (7 times for a 3x result at fit).
      let source: HTMLImageElement | ImageBitmap = img;
      let stepW = img.naturalWidth, stepH = img.naturalHeight;
      const steps: ImageBitmap[] = [];
      while (stepW / 2 >= width && stepH / 2 >= height) {
        stepW = Math.round(stepW / 2);
        stepH = Math.round(stepH / 2);
        const half: ImageBitmap = await createImageBitmap(source, { resizeWidth: stepW, resizeHeight: stepH, resizeQuality: 'high' });
        steps.push(half);
        source = half;
        if (current !== job) break;
      }
      const bitmap = await createImageBitmap(source, { resizeWidth: width, resizeHeight: height, resizeQuality: 'high' });
      steps.forEach((step) => step.close());
      if (current !== job || getKey() !== key) { bitmap.close(); return; }
      canvas.width = width;
      canvas.height = height;
      const ctx = canvas.getContext('2d');
      ctx?.clearRect(0, 0, width, height);
      ctx?.drawImage(bitmap, 0, 0);
      bitmap.close();
      made.value = { key, scale: forScale, width, height };
    } catch {
      made.value = null;
    }
  }
  function schedule() {
    if (timer) clearTimeout(timer);
    timer = setTimeout(() => { timer = null; void make(); }, 350);   // after the zoom transition
  }
  function cancel() {
    if (timer) { clearTimeout(timer); timer = null; }
    job++;
    made.value = null;
  }
  onBeforeUnmount(() => { if (timer) clearTimeout(timer); job++; });
  // Size of the reduced copy while it is the one on screen.
  const shownSize = computed(() => (visible.value && made.value ? { width: made.value.width, height: made.value.height } : null));
  return { visible, schedule, cancel, shownSize };
}

// The upscaled result.
let upscaleImgEl: HTMLImageElement | null = null;
let upscaleCanvasEl: HTMLCanvasElement | null = null;
function setUpscaleImgEl(el: unknown) { upscaleImgEl = (el as HTMLImageElement) || null; }
function setUpscaleCanvasEl(el: unknown) { upscaleCanvasEl = (el as HTMLCanvasElement) || null; }
// Reduced by the backend from the bytes of the result, with the filter and sharpening of the fit previews (Settings).
let upscaleLayerBytes: ArrayBuffer | null = null;
const upscaleReduced = createReducedCopy(
  () => upscaleImgEl,
  () => upscaleCanvasEl,
  () => (upscaleLayer.value && upscaleShown.value ? upscaleLayer.value.url : null),
  async (width, height) => {
    if (!upscaleLayerBytes) throw new Error('no bytes');
    const out = await invoke<ArrayBuffer>('upscale_fit_bytes', new Uint8Array(upscaleLayerBytes), {
      headers: {
        'x-max-edge': String(Math.max(width, height)),
        'x-sharp': String(Math.min(100, Math.max(0, Number(config.settings.hybridSharpness ?? 40)))),
        'x-filter': String(Math.min(2, Math.max(0, Number(config.settings.hybridFilter ?? 0)))),
      },
    });
    return await createImageBitmap(new Blob([out], { type: 'image/jpeg' }));
  },
);
// A changed filter or sharpening makes the copy again.
watch(() => [config.settings.hybridSharpness, config.settings.hybridFilter], () => { upscaleReduced.cancel(); upscaleReduced.schedule(); });
function scheduleUpscaleScaled() { upscaleReduced.schedule(); }
watch(
  () => [scale.value[activeImage.value], upscaleLayer.value?.url, upscaleShown.value, containerSize.value.width, containerSize.value.height, activeImage.value],
  () => {
    if (!upscaleLayer.value) { upscaleReduced.cancel(); return; }
    upscaleReduced.schedule();
  },
);

// (The photo itself gets no reduced copy: without the sharpening of the backend's previews it looked softer than the
// GPU's reduction of the full bitmap; big photos are shown at fit from a preview of exactly the right size.)

function dropUpscaleLayer() {
  if (upscaleLayer.value) URL.revokeObjectURL(upscaleLayer.value.url);
  upscaleLayer.value = null;
  upscaleLayerBytes = null;
  upscaleShown.value = false;
}

function resetUpscale() {
  if (upscaleAutoTimer) { clearTimeout(upscaleAutoTimer); upscaleAutoTimer = null; }
  upscaleJob++;
  if (upscaleJobPath) { void invoke('upscale_cancel', { filePath: upscaleJobPath }).catch(() => {}); upscaleJobPath = ''; }
  upscalePending.value = false;
  dropUpscaleLayer();
}

// Pixel gain needed to fill the screen with the photo: above 1 the photo is smaller than the screen.
function upscaleScreenGain(): number {
  const size = imageSizeRotated.value[activeImage.value];
  const box = containerSize.value;
  if (!size.width || !size.height || !box.width || !box.height) return 0;
  return Math.min(box.width / size.width, box.height / size.height) * (window.devicePixelRatio || 1);
}

function upscalePhotoReady(): boolean {
  const path = props.filePath;
  const slot = activeImage.value;
  if (!path || !isUpscalablePath(path) || !upscalerConfigured(config.settings)) return false;
  if (offlinePreview.value || loadError.value || imageFilePath.value[slot] !== path || !slotDecoded.value[slot]) return false;
  const natural = imageNaturalSize.value[slot];
  const layout = imageSize.value[slot];
  if (!natural.width || !natural.height || natural.width * natural.height > UPSCALE_MAX_PIXELS) return false;
  // A big photo shown through a screen-sized preview (hybrid mode) is not a small photo.
  return !(layout.width > natural.width * 1.05);
}

// Models: the fast one for the automatic mode and up to two better ones for the manual mode (shortcut, button).
// Every model has its own cached result; the saved results of the better models are looked for first.

// The better models in the order they are tried: the one chosen for this photo, the one used last, then the rest.
function upscaleModelOrder(path: string): string[] {
  const models = upscalerQualityModels(config.settings);
  const first = [getUpscaleChoice(path), getLastUpscalerModel()].find((model) => !!model && models.includes(model as string));
  return first ? [first as string, ...models.filter((model) => model !== first)] : models;
}

function requestUpscale(path: string, manual: boolean, cachedOnly: boolean, model?: string) {
  // With a separate better model its result replaces the one of the fast model on the disk (the backend deletes it).
  const fastSettings = manual && upscalerHasQualityModel(config.settings) ? getUpscalerSettings(config.settings, false) : null;
  return invoke<ArrayBuffer>('upscale_image', { filePath: path, settings: getUpscalerSettings(config.settings, manual, model), cachedOnly, manual, fastSettings });
}

// A result added by the user (made outside of Lap) has the model name `custom:<label>`.
const UPSCALE_CUSTOM_PREFIX = 'custom:';

async function loadUpscale(path: string, mode: 'cache' | 'auto' | 'manual' | 'custom', model?: string) {
  const job = ++upscaleJob;
  upscaleJobPath = path;
  upscaleJobMode = mode;
  upscalePending.value = mode !== 'cache';
  const separate = upscalerHasQualityModel(config.settings);
  try {
    let data: ArrayBuffer | undefined;
    let quality = true;
    let usedModel = getUpscalerSettings(config.settings, false).model;
    // A custom result chosen for this photo is shown first (when nothing else was asked for).
    const customChoice = mode === 'custom' ? UPSCALE_CUSTOM_PREFIX + model : (mode === 'cache' || (mode === 'manual' && !model)) ? getUpscaleChoice(path) : '';
    if (customChoice.startsWith(UPSCALE_CUSTOM_PREFIX)) {
      try {
        data = await invoke<ArrayBuffer>('upscale_custom_bytes', { filePath: path, label: customChoice.slice(UPSCALE_CUSTOM_PREFIX.length) });
        usedModel = customChoice;
      } catch (error) {
        if (mode === 'custom') throw error;
        if (job !== upscaleJob || props.filePath !== path) return;
        forgetUpscaleChoice(path, customChoice);   // the file is gone
      }
    }
    if (data) {
      // shown below
    } else if (mode === 'cache') {
      if (separate) {
        for (const candidate of upscaleModelOrder(path)) {
          try {
            data = await requestUpscale(path, true, true, candidate);
            usedModel = candidate;
            break;
          } catch {
            if (job !== upscaleJob || props.filePath !== path) return;
          }
        }
        if (!data) {
          data = await requestUpscale(path, false, true);
          quality = false;
        }
      } else {
        data = await requestUpscale(path, false, true);
      }
    } else if (mode === 'manual') {
      if (separate) {
        // Without a given model a saved result of any better model is shown first, otherwise the preferred model works.
        if (!model) {
          for (const candidate of upscaleModelOrder(path)) {
            try {
              data = await requestUpscale(path, true, true, candidate);
              usedModel = candidate;
              break;
            } catch {
              if (job !== upscaleJob || props.filePath !== path) return;
            }
          }
        }
        if (!data) {
          usedModel = model || upscaleModelOrder(path)[0];
          data = await requestUpscale(path, true, false, usedModel);
        }
        setUpscaleChoice(path, usedModel);
        setLastUpscalerModel(usedModel);
      } else {
        data = await requestUpscale(path, true, false);
      }
    } else {
      data = await requestUpscale(path, false, false);
      quality = !separate;
    }
    const url = URL.createObjectURL(new Blob([data!], { type: 'image/jpeg' }));
    if (job !== upscaleJob || props.filePath !== path) { URL.revokeObjectURL(url); return; }
    dropUpscaleLayer();
    upscaleLayerBytes = data!;
    upscaleLayer.value = { path, url, quality, model: usedModel, width: 0, height: 0 };
    if (quality && (separate || usedModel.startsWith(UPSCALE_CUSTOM_PREFIX))) setUpscaleChoice(path, usedModel);   // the model shown last is remembered for this photo
    announceUpscaleLevel(path, quality ? 2 : 1);
  } catch (error) {
    const reason = String(error);
    if (job === upscaleJob && (mode === 'manual' || mode === 'custom') && reason !== 'cancelled') toast.error(t('image_viewer.upscale_failed', { reason }));
    else if (job === upscaleJob && mode === 'auto' && reason !== 'cancelled') console.warn('Upscale failed:', reason);
  } finally {
    if (job === upscaleJob) { upscalePending.value = false; upscaleJobPath = ''; }
  }
}

function evaluateUpscale() {
  const path = props.filePath;
  if (upscaleAutoTimer) { clearTimeout(upscaleAutoTimer); upscaleAutoTimer = null; }
  if (!upscalePhotoReady() || upscaleDismissed.has(path)) return;
  if (upscaleLayer.value?.path === path || (upscalePending.value && upscaleJobPath === path)) return;
  // 1. A result from an earlier session is shown at once; 2. otherwise a small photo is upscaled (automatic mode).
  void loadUpscale(path, 'cache').then(() => {
    if (props.filePath !== path || upscaleLayer.value?.path === path || upscalePending.value || upscaleDismissed.has(path)) return;
    if (config.settings.upscalerAuto === false || upscaleScreenGain() <= UPSCALE_MIN_GAIN) return;
    if (upscaleAutoTimer) clearTimeout(upscaleAutoTimer);
    upscaleAutoTimer = setTimeout(() => {
      upscaleAutoTimer = null;
      if (props.filePath === path && !upscalePending.value && upscalePhotoReady()) void loadUpscale(path, 'auto');
    }, UPSCALE_AUTO_DELAY_MS);
  });
}

function queueUpscaleEvaluation() {
  if (upscaleEvalQueued) return;
  upscaleEvalQueued = true;
  void nextTick(() => { upscaleEvalQueued = false; evaluateUpscale(); });
}

// Manual: shows the upscaled photo (starting the program when there is no result yet) or switches it off again.
// With a result of the fast (automatic) model on screen, or while that one is still being made, the shortcut asks for
// the better model instead; once the better result is shown (or there is only one model), it switches the result off.
function toggleUpscale(): boolean {
  const path = props.filePath;
  if (!path) return false;
  if (!upscalerConfigured(config.settings)) { toast.info(t('image_viewer.upscale_not_configured')); return false; }
  if (!isUpscalablePath(path)) { toast.info(t('image_viewer.upscale_unsupported')); return false; }
  if (upscaleAutoTimer) { clearTimeout(upscaleAutoTimer); upscaleAutoTimer = null; }
  const separate = upscalerHasQualityModel(config.settings);
  const fastShown = upscaleBoost.value && upscaleLayer.value?.quality === false && !upscalePending.value;
  const fastPending = upscalePending.value && upscaleJobMode === 'auto';
  if (separate && (fastShown || fastPending)) {
    toast.info(t('image_viewer.upscale_improving'));
    // The automatic job is dropped when it still waits (one that is running is allowed to finish and is cached).
    const waiting = upscaleJobPath === path;
    const dropped = waiting ? invoke('upscale_cancel', { filePath: path }).catch(() => {}) : Promise.resolve();
    void dropped.then(() => { if (props.filePath === path) void loadUpscale(path, 'manual'); });
    return true;
  }
  if (upscaleBoost.value || upscalePending.value) {
    upscaleDismissed.add(path);
    resetUpscale();
    toast.info(t('image_viewer.upscale_off'));
    return false;
  }
  upscaleDismissed.delete(path);
  toast.info(t('image_viewer.upscale_started'));
  void loadUpscale(path, 'manual');
  return true;
}

// The menu of the toolbar button: the better models (with a mark where a result is already saved for this photo),
// what is on screen now and whether the program is working.
async function getUpscaleMenu() {
  const path = props.filePath;
  if (!path || !upscalerConfigured(config.settings) || !isUpscalablePath(path)) return null;
  const models = upscalerQualityModels(config.settings);
  const fast = getUpscalerSettings(config.settings, false);
  const saved = await Promise.all(models.map(async (model) => {
    try {
      const levels = await invoke<number[]>('upscale_cache_levels', { filePaths: [path], fast, quality: [getUpscalerSettings(config.settings, true, model)], includeCustom: false });
      return levels[0] === 2;
    } catch { return false; }
  }));
  const layer = upscaleLayer.value?.path === path ? upscaleLayer.value : null;
  let custom: string[] = [];
  try { custom = await invoke<string[]>('upscale_list_custom', { filePath: path }); } catch { /* none */ }
  return {
    custom: custom.map((label) => ({ id: label, label })),
    models: models.map((model, index) => ({ id: model, label: upscalerModelLabel(model), saved: saved[index] })),
    shown: layer && layer.quality ? layer.model : '',
    active: upscaleBoost.value,
    pending: upscalePending.value,
  };
}

// Shows the result of one chosen model (making it when it is not saved yet). Quiet: no "started" message (a saved
// result chosen by the [ ] keys).
function selectUpscaleModel(model: string, quiet = false): boolean {
  const path = props.filePath;
  if (!path) return false;
  if (!upscalerConfigured(config.settings)) { toast.info(t('image_viewer.upscale_not_configured')); return false; }
  if (!isUpscalablePath(path)) { toast.info(t('image_viewer.upscale_unsupported')); return false; }
  if (!upscalerQualityModels(config.settings).includes(model)) return false;
  if (upscaleAutoTimer) { clearTimeout(upscaleAutoTimer); upscaleAutoTimer = null; }
  setUpscaleChoice(path, model);
  setLastUpscalerModel(model);
  upscaleDismissed.delete(path);
  const layer = upscaleLayer.value;
  if (!upscalePending.value && upscaleBoost.value && layer && layer.quality && layer.model === model) return true;   // already on screen
  if (!quiet) toast.info(t('image_viewer.upscale_started'));
  // A job that still waits is dropped (one that is running finishes and is cached).
  const waiting = upscalePending.value && upscaleJobPath === path;
  const dropped = waiting ? invoke('upscale_cancel', { filePath: path }).catch(() => {}) : Promise.resolve();
  void dropped.then(() => { if (props.filePath === path) void loadUpscale(path, 'manual', model); });
  return true;
}

// Deletes the saved result of one model for this photo (the X in the viewer menu).
async function deleteUpscaleResult(model: string) {
  const path = props.filePath;
  if (!path || !upscalerQualityModels(config.settings).includes(model)) return;
  const settings = getUpscalerSettings(config.settings, true, model);
  try {
    await invoke('upscale_delete_result', { filePath: path, settings });
    if (props.filePath !== path) return;
    forgetUpscaleChoice(path, model);
    // The deleted result may be on screen right now.
    const layer = upscaleLayer.value;
    if (layer && layer.path === path && layer.quality && layer.model === model) {
      upscaleDismissed.add(path);
      resetUpscale();
    }
    const levels = await invoke<number[]>('upscale_cache_levels', {
      filePaths: [path],
      fast: getUpscalerSettings(config.settings, false),
      quality: upscalerQualityModels(config.settings).map((m) => getUpscalerSettings(config.settings, true, m)),
    });
    announceUpscaleLevel(path, (levels[0] === 2 ? 2 : levels[0] === 1 ? 1 : 0) as 0 | 1 | 2);
    toast.info(t('image_viewer.upscale_deleted'));
  } catch (error) {
    toast.warning(String(error));
  }
}

// The [ and ] keys: the previous / next saved HQ result of this photo (saved results of the models, then the custom
// results, in the order of the Upscale menu). The original is not part of the cycle; when it is shown, the result seen
// last on this photo comes back first. Nothing new is made.
let upscaleCycleTarget: { path: string; id: string } | null = null;
let upscaleCycleBusy = false;
let upscaleCycleToast = 0;
async function cycleUpscale(direction: 1 | -1) {
  const path = props.filePath;
  if (!path || upscaleCycleBusy || props.isSlideShow) return;
  upscaleCycleBusy = true;
  try {
    const info = await getUpscaleMenu();
    if (!info || props.filePath !== path) return;
    const entries = [
      ...info.models.filter((m) => m.saved).map((m) => ({ id: m.id, label: m.label, custom: false })),
      ...info.custom.map((c) => ({ id: UPSCALE_CUSTOM_PREFIX + c.id, label: c.label, custom: true })),
    ];
    if (entries.length === 0) {
      showUpscaleCycleNotice(t('image_viewer.upscale_cycle_none'), true);
      return;
    }
    const pending = upscaleCycleTarget && upscaleCycleTarget.path === path ? upscaleCycleTarget.id : '';
    const current = pending || (info.active ? info.shown : '');
    let index = entries.findIndex((e) => e.id === current);
    if (index >= 0) index = (index + direction + entries.length) % entries.length;
    else {
      const remembered = entries.findIndex((e) => e.id === getUpscaleChoice(path));
      index = remembered >= 0 ? remembered : direction > 0 ? 0 : entries.length - 1;
    }
    const entry = entries[index];
    upscaleCycleTarget = { path, id: entry.id };
    const ok = entry.custom ? selectUpscaleCustom(entry.id.slice(UPSCALE_CUSTOM_PREFIX.length)) : selectUpscaleModel(entry.id, true);
    if (ok) showUpscaleCycleNotice(`${entry.label} · ${index + 1}/${entries.length}`);
  } finally {
    upscaleCycleBusy = false;
  }
}

// The name of the result after [ / ] (bottom right). Settings: always, never, or only when the info tooltip does not
// show the upscale field.
function showUpscaleCycleNotice(message: string, always = false) {
  const mode = (config.settings as any).upscaleCycleNotice || 'always';
  if (!always) {
    if (mode === 'never') return;
    if (mode === 'noTooltip') {
      const fields = [config.settings.infoTipLine1, config.settings.infoTipLine2, config.settings.infoTipLine3].join(',');
      if (config.settings.infoTipEnabled !== false && /(^|,)\s*upscale\s*(,|$)/.test(fields)) return;
    }
  }
  if (upscaleCycleToast) toast.removeToast(upscaleCycleToast);
  upscaleCycleToast = toast.info(message, { duration: 1600 });
}
watch(() => props.filePath, () => { upscaleCycleTarget = null; });
watch(() => upscaleLayer.value?.model, (model) => {
  if (upscaleCycleTarget && model === upscaleCycleTarget.id) upscaleCycleTarget = null;
});

// Shows one custom result of this photo (a picture added by the user).
function selectUpscaleCustom(label: string): boolean {
  const path = props.filePath;
  if (!path || !label) return false;
  if (upscaleAutoTimer) { clearTimeout(upscaleAutoTimer); upscaleAutoTimer = null; }
  setUpscaleChoice(path, UPSCALE_CUSTOM_PREFIX + label);
  upscaleDismissed.delete(path);
  const layer = upscaleLayer.value;
  if (!upscalePending.value && upscaleBoost.value && layer && layer.quality && layer.model === UPSCALE_CUSTOM_PREFIX + label) return true;
  const waiting = upscalePending.value && upscaleJobPath === path;
  const dropped = waiting ? invoke('upscale_cancel', { filePath: path }).catch(() => {}) : Promise.resolve();
  void dropped.then(() => { if (props.filePath === path) void loadUpscale(path, 'custom', label); });
  return true;
}

// The level of the photo (none / fast model / better result) after its results changed.
async function refreshUpscaleLevel(path: string) {
  const levels = await invoke<number[]>('upscale_cache_levels', {
    filePaths: [path],
    fast: getUpscalerSettings(config.settings, false),
    quality: upscalerQualityModels(config.settings).map((m) => getUpscalerSettings(config.settings, true, m)),
  });
  announceUpscaleLevel(path, (levels[0] === 2 ? 2 : levels[0] === 1 ? 1 : 0) as 0 | 1 | 2);
}

// Adds pictures made outside of Lap (for example by a test script) to the results of this photo; the first one that
// was accepted is shown.
async function addUpscaleCustom(sources: string[]) {
  const path = props.filePath;
  if (!path || !sources.length) return;
  try {
    const results = await invoke<{ label: string; ok: boolean; error: string }[]>('upscale_add_custom', { filePath: path, sources });
    for (const result of results.filter((r) => !r.ok)) toast.warning(t('image_viewer.upscale_custom_failed', { name: result.label, reason: result.error }));
    const added = results.filter((r) => r.ok);
    if (added.length === 0 || props.filePath !== path) return;
    toast.info(t('image_viewer.upscale_custom_added', { count: added.length }));
    await refreshUpscaleLevel(path).catch(() => {});
    selectUpscaleCustom(added[0].label);
  } catch (error) {
    toast.warning(String(error));
  }
}

// Deletes one custom result of this photo (the X in the viewer menu).
async function deleteUpscaleCustom(label: string) {
  const path = props.filePath;
  if (!path || !label) return;
  const id = UPSCALE_CUSTOM_PREFIX + label;
  try {
    await invoke('upscale_delete_custom', { filePath: path, label });
    if (props.filePath !== path) return;
    forgetUpscaleChoice(path, id);
    const layer = upscaleLayer.value;
    if (layer && layer.path === path && layer.model === id) {
      upscaleDismissed.add(path);
      resetUpscale();
    }
    await refreshUpscaleLevel(path);
    toast.info(t('image_viewer.upscale_deleted'));
  } catch (error) {
    toast.warning(String(error));
  }
}

// Back to the original photo (the result stays saved).
function showUpscaleOriginal() {
  const path = props.filePath;
  if (!path) return;
  upscaleDismissed.add(path);
  resetUpscale();
  toast.info(t('image_viewer.upscale_off'));
}

// With a result the photo may fill the screen: refit while it is in fit mode.
watch(upscaleBoost, () => { if (isZoomFit.value && containerSize.value.width > 0) zoomFit(true); });
watch(() => props.filePath, () => { resetUpscale(); queueUpscaleEvaluation(); });
watch([
  () => imageFilePath.value[activeImage.value],
  () => slotDecoded.value[activeImage.value],
  () => containerSize.value.width,
  () => containerSize.value.height,
], queueUpscaleEvaluation);
watch(() => UPSCALER_SETTING_KEYS.map(key => (config.settings as any)[key]), () => { resetUpscale(); queueUpscaleEvaluation(); });
onBeforeUnmount(() => resetUpscale());

// A result added to a photo in the Upscale studio: the upscale button of this photo follows.
let unlistenCustomAdded: (() => void) | null = null;
onMounted(async () => {
  const { listen } = await import('@tauri-apps/api/event');
  unlistenCustomAdded = await listen('upscale-custom-added', (event: any) => {
    const path = String(event.payload?.filePath || '');
    if (path && path === props.filePath) void refreshUpscaleLevel(path).catch(() => {});
  });
});
onBeforeUnmount(() => unlistenCustomAdded?.());

// Expose methods
defineExpose({
  cycleRawPreview,
  zoomIn, 
  zoomOut,
  zoomActual,
  zoomFitWidth,
  zoomFitScreen,
  zoomActualSize,
  rotateView,
  getViewportState,
  applyViewportState,
  getPanAxes,
  panBy,
  endKeyboardPan,
  saveViewport,
  clearSavedViewport,
  toggleSavedViewport,
  toggleViewportLock,
  toggleUpscale,
  getUpscaleMenu,
  selectUpscaleModel,
  deleteUpscaleResult,
  selectUpscaleCustom,
  cycleUpscale,
  addUpscaleCustom,
  deleteUpscaleCustom,
  showUpscaleOriginal,
  isViewportLocked: () => viewportLocked.value,
  setZoomPercent,
  getZoomPercent,
  typeZoomDigit,
  toggleZoomLock,
  zoomNavigator,
  navigateImage,
  toggleZoomFit,
  getCurrentImageSrc: () => imageSrc.value[activeImage.value] || '',
  clearPreloadCache: (filePath?: string) => {
    if (filePath) {
      preloadCache.delete(filePath);
    } else {
      preloadCache.clear();
    }
  },
});

</script>

<style scoped>
/* Slideshow / Swipe transition */
.slide-next-enter-active,
.slide-next-leave-active,
.slide-prev-enter-active,
.slide-prev-leave-active {
  transition: transform 0.6s cubic-bezier(0.4, 0, 0.2, 1);
  will-change: transform;
  backface-visibility: hidden;
  transform: translateZ(0);
  contain: paint;
}

/* next: current leaves left, new enters from right */
.slide-next-enter-from {
  transform: translate3d(100%, 0, 0);
}
.slide-next-leave-to {
  transform: translate3d(-100%, 0, 0);
}

/* prev: current leaves right, new enters from left */
.slide-prev-enter-from {
  transform: translate3d(-100%, 0, 0);
}
.slide-prev-leave-to {
  transform: translate3d(100%, 0, 0);
}

.slide-next-enter-active,
.slide-prev-enter-active {
  z-index: 2;
}

.slide-next-leave-active,
.slide-prev-leave-active {
  z-index: 1;
}

.slideshow-fade-enter-active,
.slideshow-fade-leave-active {
  transition:
    opacity 0.5s cubic-bezier(0.22, 1, 0.36, 1),
    filter 0.5s ease;
  will-change: opacity, filter;
}

.slideshow-fade-enter-active {
  z-index: 2;
}

.slideshow-fade-leave-active {
  z-index: 1;
}

.slideshow-fade-enter-from {
  opacity: 0;
  filter: brightness(0.88);
}

.slideshow-fade-enter-to {
  opacity: 1;
  filter: brightness(1);
}

.slideshow-fade-leave-from {
  opacity: 1;
  filter: brightness(1);
}

.slideshow-fade-leave-to {
  opacity: 0;
  filter: brightness(0.72);
}

</style>
