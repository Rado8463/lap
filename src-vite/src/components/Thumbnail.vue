<template>
  <div
    ref="rootRef"
    :class="[
      'border-2 flex flex-col items-center cursor-pointer group relative',
      cardOuterCornerClass,
      isTransitionDisabled ? 'transition-none' : 'transition-[background-color,color] ease-in-out duration-150 ',
      config.settings.grid.style === 0 ? 'p-0.5 w-fit h-fit' : 'w-full h-full',
      isActive
        ? (isContentActive ? 'border-primary' : 'border-primary/50')
        : 'border-transparent',
      config.settings.grid.style === 0 && isSelected ? 'bg-base-100' : (isHovered ? 'bg-base-100/30 text-base-content' : ''),
    ]"
    :style="[highlightStyle, enlargeStyle]"
    @pointerenter="onTileEnter"
    @pointerleave="onTileLeave"
    @click="(event: MouseEvent) => $emit('clicked', { shiftKey: event.shiftKey, metaKey: event.metaKey, ctrlKey: event.ctrlKey })"
    @dblclick="handleDoubleClick"
    @contextmenu="handleContextMenu"
  >
    <!-- current thumbnail: thick bar on the bottom edge -->
    <div
      v-if="showHighlightBar"
      class="absolute left-0 right-0 bottom-0 h-[6px] pointer-events-none z-10"
      :style="highlightBarStyle"
    />
    <div
      ref="containerRef"
      data-thumbnail-container
      :class="[imageCornerClass, 'relative flex items-center justify-center overflow-hidden bg-base-200/70']"
      :style="layoutStyle"
      @pointerenter="startMediaPreview"
      @pointerleave="stopMediaPreview"
    >
      <IconPhoto v-if="!isThumbnailLoaded" class="absolute size-8 text-base-content/25" />
      <!-- image -->
      <img
        v-if="thumbnailSrc"
        :src="thumbnailSrc"
        draggable="false"
        :class="{
          'scale-115': shouldScaleThumbnail && (isSelected || isHovered),
          'object-contain': fitRawPairPreview || (!isGeometryGridStyle && config.settings.grid.scaling === 0),
          'object-cover': !fitRawPairPreview && (isGeometryGridStyle || config.settings.grid.scaling === 1),
          'object-fill': !isGeometryGridStyle && config.settings.grid.scaling === 2,
          'transition-all': !isTransitionDisabled && normalizedRotate === 0,
          'opacity-0': !isThumbnailLoaded,
          'opacity-100': isThumbnailLoaded,
        }"
        :style="imgStyle"
        loading="eager"
        @load="handleThumbnailLoad"
        @error="retryThumbnail"
      />
      <video
        v-if="showVideoPreview"
        ref="previewVideoRef"
        class="pointer-events-none absolute inset-0 transition-opacity duration-100"
        :class="{
          'object-contain': !isGeometryGridStyle && config.settings.grid.scaling === 0,
          'object-cover': isGeometryGridStyle || config.settings.grid.scaling === 1,
          'object-fill': !isGeometryGridStyle && config.settings.grid.scaling === 2,
          'scale-115': shouldScaleThumbnail,
          'opacity-100': isVideoPreviewReady,
          'opacity-0': !isVideoPreviewReady,
        }"
        :style="imgStyle"
        :poster="thumbnailSrc"
        draggable="false"
        muted
        autoplay
        loop
        playsinline
        preload="metadata"
        @canplay="isVideoPreviewReady = true"
        @playing="isVideoPreviewReady = true"
        @error="stopMediaPreview"
      ></video>
      <img
        v-if="showAnimatedImagePreview"
        :src="animatedImagePreviewSrc"
        draggable="false"
        class="pointer-events-none absolute inset-0 transition-opacity duration-100"
        :class="{
          'object-contain': !isGeometryGridStyle && config.settings.grid.scaling === 0,
          'object-cover': isGeometryGridStyle || config.settings.grid.scaling === 1,
          'object-fill': !isGeometryGridStyle && config.settings.grid.scaling === 2,
          'scale-115': shouldScaleThumbnail,
          'opacity-100': isAnimatedImagePreviewReady,
          'opacity-0': !isAnimatedImagePreviewReady,
        }"
        :style="previewMediaStyle"
        @load="isAnimatedImagePreviewReady = true"
        @error="stopMediaPreview"
      />

      <!-- badges follow the displayed picture, not the (letterboxed) card box -->
      <div class="pointer-events-none absolute z-10" :style="badgeBoxStyle">
      <div v-if="originalUnavailable" class="pointer-events-none absolute right-0.5 bottom-0.5 z-20 thumb-badge" :aria-label="t('offline.original_unavailable')">
        <IconExclamation class="h-3.5 w-3.5 shrink-0 text-warning/70" />
      </div>

      <!-- status badges -->
      <div
        v-if="statusBadges.length > 0"
        class="pointer-events-none absolute inset-x-0 top-0 h-16"
      ></div>
      <div
        v-if="statusBadges.length > 0 || viewportBadgeIcon || upscaleBadgeLevel > 0"
        class="pointer-events-none absolute left-0.5 top-0.5 z-10 flex max-w-[calc(100%-2.5rem)] flex-col items-start gap-0.5"
      >
        <div v-if="statusBadges.length > 0" class="flex flex-wrap gap-0.5">
          <div
            v-for="badge in statusBadges"
            :key="badge.key"
            class="thumb-badge"
          >
            <template v-if="badge.icons?.length">
              <div class="flex items-center gap-0.5">
                <component
                  :is="entry.icon"
                  v-for="(entry, index) in badge.icons"
                  :key="`${badge.key}-${index}`"
                  class="h-3.5 w-3.5 shrink-0"
                />
              </div>
            </template>
            <component
              v-else-if="badge.icon"
              :is="badge.icon"
              :class="['h-3.5 w-3.5 shrink-0', badge.iconClass]"
              :style="badge.iconStyle"
            />
            <span v-if="badge.label" class="leading-none">
              {{ badge.label }}
            </span>
            <component
              v-if="badge.trailingIcon"
              :is="badge.trailingIcon"
              :class="['h-3.5 w-3.5 shrink-0', badge.trailingIconClass]"
              :style="badge.trailingIconStyle"
            />
          </div>
        </div>
        <!-- upscaled result (below the rating badge) -->
        <div v-if="upscaleBadgeLevel > 0" class="thumb-badge" :title="upscaleBadgeLevel === 2 ? 'UPSCALE HQ' : 'UPSCALE LQ'">
          <!-- HQ: the same shape filled with the yellow of the favourite star; LQ: the plain outline -->
          <IconSparklesFilled v-if="upscaleBadgeLevel === 2" class="h-3 w-3 shrink-0 text-warning" />
          <IconSparkles v-else class="h-3 w-3 shrink-0" />
        </div>
        <!-- saved / locked viewport (below the upscaled badge) -->
        <div v-if="viewportBadgeIcon" class="thumb-badge">
          <component :is="viewportBadgeIcon" class="h-3 w-3 shrink-0" />
        </div>
      </div>

      <!-- bottom badges -->
      <div
        v-if="thumbnailBadge"
        :class="[
          'pointer-events-none absolute left-0.5 z-10 flex items-center gap-0.5',
          hasBottomMediaBadges ? 'bottom-6' : 'bottom-0.5',
        ]"
      >
        <div class="thumb-badge">
          {{ thumbnailBadge }}
        </div>
      </div>
      <div
        v-if="hasBottomMediaBadges"
        class="pointer-events-none absolute left-0.5 bottom-0.5 z-10 flex items-center gap-0.5"
      >
        <div
          v-if="isLivePhoto || isMotionPhoto"
          class="thumb-badge"
        >
          <IconLivePhoto class="h-3.5 w-3.5 shrink-0" />
          <span class="leading-none">{{ isLivePhoto ? t('image_viewer.live') : t('image_viewer.motion') }}</span>
        </div>
        <div
          v-if="isRawJpegPair"
          class="thumb-badge"
        >
          <span class="leading-none">{{ rawJpegPairBadge }}</span>
        </div>
        <div
          v-if="file.file_type === 2"
          class="thumb-badge"
        >
          <template v-if="videoDurationBadge">{{ videoDurationBadge }}</template>
          <IconVideo v-else class="h-3.5 w-3.5 shrink-0" />
        </div>
        <div
          v-if="dedupStatus"
          class="thumb-badge"
          :class="dedupStatus === 'keep' ? 'text-base-content/70' : 'text-error/70'"
        >
          {{ dedupStatus === 'keep' ? 'KEEP' : 'DUP' }}
        </div>
      </div>
      </div>

      <!-- select checkbox -->
      <div v-if="selectMode" class="absolute right-0.5 top-0.5">
        <label class="flex items-center text-primary cursor-pointer" @click.stop @dblclick.stop>
          <input
            type="checkbox"
            class="checkbox checkbox-sm border-base-content/30 hover:border-base-content/70"
            :class="isSelected ? (isContentActive ? 'checkbox-primary' : 'checkbox-primary opacity-50') : ''"
            :checked="isSelected"
            @click.stop="(event: MouseEvent) => $emit('select-toggled', event.shiftKey)"
          />
        </label>
      </div>

      <!-- per-file menu; multi-select uses the shared context menu -->
      <div v-if="!selectMode && !standaloneViewer" class="absolute right-0.5 top-0.5">
        <ContextMenu
          ref="contextMenuRef"
          :class="[
            !isSelected && !isHovered ? 'invisible bg-base-300/30 rounded-box' : 'bg-base-300/30 rounded-box'
          ]"
          :iconMenu="IconMore"
          :menuItems="menuItems"
          :smallIcon="true"
        />
      </div>
    </div>

    <!-- label -->
    <div 
      v-if="config.settings.grid.style === 0" 
      class="flex flex-col items-center" 
      :class="{ 
        'text-primary': isSelected && isContentActive,
        'text-primary/50': isSelected && !isContentActive,
      }"
      :style="{ width: layoutStyle.width }"
    >
      <span 
        class="w-full text-sm text-center overflow-hidden break-all"
        :style="{ display: '-webkit-box', WebkitBoxOrient: 'vertical', WebkitLineClamp: labelLines }"
        :title="getGridLabelTooltip(file, config.settings.grid.labelPrimary)"
      >
        {{ getGridLabelText(file, config.settings.grid.labelPrimary) }}
      </span>
      <span 
        class="w-full text-xs text-center whitespace-pre text-nowrap text-ellipsis overflow-hidden"
        :title="getGridLabelTooltip(file, config.settings.grid.labelSecondary)"
      >
        {{ getGridLabelText(file, config.settings.grid.labelSecondary) }}
      </span>
    </div>

  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, ref, watch, toRef, onBeforeUnmount, type CSSProperties, type Component } from 'vue';
import { useI18n } from 'vue-i18n';
import { useUIStore } from '@/stores/uiStore';
import { config } from '@/common/config';
import { THUMBNAIL_BADGE } from '@/common/constants';
import { isMac, shortenFilename, formatFileSize, getMediaItemSize, formatDimensionText, formatVideoDurationBadge, formatTimestamp, formatCaptureSettings, formatCaptureSettingValue, formatCameraInfo, getAssetSrc, getThumbUrl, getFileExtension, formatRawPairBadge } from '@/common/utils';
import { isWebViewVideoPlaybackDisabled, getGStreamerAvailability } from '@/common/video';
import { claimHoverPreview, releaseHoverPreview } from '@/common/hoverPreview';
import { claimTileHover, releaseTileHover } from '@/common/tileHover';
import { standaloneViewer } from '@/common/standalone';
import { getSavedViewport, savedViewportsVersion } from '@/common/savedViewports';
import { upscaleLevel } from '@/common/upscaleBadges';
import ContextMenu from '@/components/ContextMenu.vue';
import { isOriginalUnavailable } from '@/common/availability';
import { useFileMenuItems } from '@/common/fileMenu';

import { 
  IconMore,
  IconExclamation,
  IconPhoto,
  IconVideo,
  IconHeartFilled,
  IconTag,
  IconCollection,
  IconStarFilled,
  IconFlagFilled,
  IconFlagOff,
  IconLivePhoto,
  IconBookmark,
  IconLock,
  IconSparkles,
  IconSparklesFilled
} from '@/common/icons';

const props = defineProps({
  file: {
    type: Object,
    required: true,
  },
  isSelected: {
    type: Boolean,
    default: false,
  },
  isActive: {
    type: Boolean,
    default: false,
  },
  selectMode: {
    type: Boolean,
    default: false,
  },
  querySource: {
    type: String,
    default: '',
  },
  dedupStatus: {
    type: String as () => 'keep' | 'dup' | '',
    default: '',
  },
  gridSize: {
    type: Number,
    required: true,
  },
});

const emit = defineEmits([
    'clicked',
    'dblclicked',
    'select-toggled',
    'action',
    'selection-context-menu',
]);

const isTransitionDisabled = ref(false);
let transitionTimeout: NodeJS.Timeout | null = null;

const containerRef = ref<HTMLElement | null>(null);
const rootRef = ref<HTMLElement | null>(null);

// Enlarged selection (Settings > Grid): scale the whole tile; near the edges of the scrolling
// area grow inward so the tile is not clipped.
const isHovered = ref(false);
function onTileEnter() {
  isHovered.value = true;
  claimTileHover(rootRef.value, releaseHover);
}
function onTileLeave() {
  isHovered.value = false;
  releaseTileHover(releaseHover);
}
function releaseHover() {
  isHovered.value = false;
}
const enlargePct = computed(() => {
  if (config.settings.grid.viewMode === 'filmstrip') return 100;
  // The selected tile uses its own size; any other tile under the cursor uses the hover size.
  const pct = Number(props.isActive ? config.settings.thumbEnlargePct : (isHovered.value ? config.settings.thumbHoverEnlargePct : 100)) || 100;
  return pct > 100 ? pct : 100;
});
const enlargeOrigin = ref('50% 50%');
function updateEnlargeOrigin() {
  const el = rootRef.value;
  const parent = el?.offsetParent as HTMLElement | null;
  const scroller = el?.closest('.virtual-scroller') as HTMLElement | null;
  if (!el || !parent || !scroller) { enlargeOrigin.value = '50% 50%'; return; }
  const w = el.offsetWidth, h = el.offsetHeight;
  const x = parent.offsetLeft + el.offsetLeft;
  const y = parent.offsetTop + el.offsetTop;
  const ox = w * (enlargePct.value - 100) / 200;
  const oy = h * (enlargePct.value - 100) / 200;
  const hx = x < ox ? 'left' : (x + w + ox > scroller.clientWidth ? 'right' : 'center');
  const hy = y < oy ? 'top' : (y + h + oy > scroller.scrollHeight ? 'bottom' : 'center');
  enlargeOrigin.value = `${hx} ${hy}`;
}
const enlargeStyle = computed((): CSSProperties | undefined => {
  if (enlargePct.value <= 100) return undefined;
  return {
    transform: `scale(${enlargePct.value / 100})`,
    transformOrigin: enlargeOrigin.value,
    zIndex: 20,
    ...(config.settings.thumbHighlightEnabled && props.isActive ? {} : { boxShadow: '0 6px 18px rgba(0,0,0,0.55)' }),
  };
});
watch(enlargePct, (pct) => {
  if (pct > 100) updateEnlargeOrigin();
}, { immediate: true, flush: 'post' });
const contextMenuRef = ref<InstanceType<typeof ContextMenu> | null>(null);
const previewVideoRef = ref<HTMLVideoElement | null>(null);
const containerWidth = ref(0);
const containerHeight = ref(0);
let resizeObserver: ResizeObserver | null = null;
let previewTimer: ReturnType<typeof setTimeout> | null = null;
let animatedImagePreviewTimer: ReturnType<typeof setTimeout> | null = null;
const showVideoPreview = ref(false);
const isVideoPreviewReady = ref(false);
const showAnimatedImagePreview = ref(false);
const isAnimatedImagePreviewReady = ref(false);
const originalUnavailable = computed(() => isOriginalUnavailable(props.file));
const isVideoFile = computed(() => props.file?.file_type === 2);
const isLivePhoto = computed(() => props.file?.media_subtype === 'live_photo' && !!props.file?.live_photo_video_path);
const isMotionPhoto = computed(() => props.file?.media_subtype === 'motion_photo');
const isRawJpegPair = computed(() => props.file?.media_subtype === 'raw_jpeg_pair');
const rawJpegPairBadge = computed(() => formatRawPairBadge(props.file?.live_photo_video_path));
const previewVideoPath = computed(() => isLivePhoto.value ? props.file.live_photo_video_path : props.file?.file_path);
const canPreviewVideo = computed(() => (
  !originalUnavailable.value && (isVideoFile.value || isLivePhoto.value)
  && !!previewVideoPath.value
  && !isWebViewVideoPlaybackDisabled(previewVideoPath.value)
  // The companion video is checked live before playback.
  && (isLivePhoto.value || !props.file.cloud_only)
));
const ANIMATABLE_IMAGE_EXTENSIONS = new Set(['gif', 'png', 'apng', 'webp', 'avif']);
const isAnimatableImageFile = computed(() => ANIMATABLE_IMAGE_EXTENSIONS.has(
  getFileExtension(props.file?.name || props.file?.file_path || '').toLowerCase(),
));
const isGifFile = computed(() => getFileExtension(props.file?.name || props.file?.file_path || '').toLowerCase() === 'gif');
const animatedImagePreviewSrc = computed(() => getAssetSrc(props.file?.file_path || '', Number(props.file?.modified_at || 0)));
const canPreviewAnimatedImage = computed(() => !originalUnavailable.value && !props.file?.cloud_only
  && isAnimatableImageFile.value && !!animatedImagePreviewSrc.value);
const isGeometryGridStyle = computed(() => config.settings.grid.style === 2 || config.settings.grid.style === 3);
// Pair previews can have a different crop than the RAW dimensions used by layout.
const fitRawPairPreview = computed(() => isGeometryGridStyle.value && isRawJpegPair.value
  && config.settings.groupRawJpegPairs && config.settings.rawPairDisplaySource === 'jpeg'
  && !!props.file?.live_photo_video_path);
const shouldScaleThumbnail = computed(() => !fitRawPairPreview.value
  && config.settings.thumbInnerZoom !== false
  && (config.settings.grid.style === 0 || config.settings.grid.style === 1 || isGeometryGridStyle.value));
const thumbnailCornerClass = computed(() => (
  config.settings.grid.thumbnailCorners === 1 ? 'rounded-none' : 'rounded-box'
));
// Card style: the picture is always square-cornered; only the highlighted (selected / current) card frame is rounded.
const cardOuterCornerClass = computed(() => (
  config.settings.grid.style === 0
    ? (props.isSelected || props.isActive ? 'rounded-box' : 'rounded-none')
    : thumbnailCornerClass.value
));
const imageCornerClass = computed(() => (config.settings.grid.style === 0 ? 'rounded-none' : thumbnailCornerClass.value));
const thumbnailSrc = ref(props.file.thumbnail || '');
const isThumbnailLoaded = ref(false);
let thumbnailRetryCount = 0;

watch(
  [() => props.file?.id, () => props.file?.thumbnail],
  ([, src]) => {
    thumbnailSrc.value = String(src || '');
    isThumbnailLoaded.value = false;
    thumbnailRetryCount = 0;
  },
  { immediate: true },
);

function handleThumbnailLoad() {
  isThumbnailLoaded.value = true;
}

function retryThumbnail() {
  const isThumbnailProtocol = thumbnailSrc.value.startsWith('data:image/')
    || thumbnailSrc.value.startsWith('thumb://localhost')
    || thumbnailSrc.value.startsWith('http://thumb.localhost')
    || thumbnailSrc.value.startsWith('https://thumb.localhost');
  if (thumbnailRetryCount > 0 || !isThumbnailProtocol) {
    return;
  }
  thumbnailRetryCount++;
  isThumbnailLoaded.value = false;
  const retryUrl = getThumbUrl(props.file.id, true, config.settings.thumbnailSize, Number(props.file.modified_at || 0));
  thumbnailSrc.value = `${retryUrl}${retryUrl.includes('?') ? '&' : '?'}repair=true`;
}

// Robust ResizeObserver setup using watch to handle v-if
watch(containerRef, (el) => {
  if (resizeObserver) {
    resizeObserver.disconnect();
    resizeObserver = null;
  }
  if (el) {
    resizeObserver = new ResizeObserver((entries) => {
      for (const entry of entries) {
        containerWidth.value = entry.contentRect.width;
        containerHeight.value = entry.contentRect.height;
      }
    });
    resizeObserver.observe(el);
  }
});

onBeforeUnmount(() => {
  if (resizeObserver) {
    resizeObserver.disconnect();
  }
  stopMediaPreview();
  releaseTileHover(releaseHover);
});

watch(() => config.settings.grid.style, () => {
  isTransitionDisabled.value = true;
  if (transitionTimeout) {
    clearTimeout(transitionTimeout);
  }
  transitionTimeout = setTimeout(() => {
    isTransitionDisabled.value = false;
  }, 500);
});

watch(() => props.file.rotate, () => {
  isTransitionDisabled.value = true;
  if (transitionTimeout) {
    clearTimeout(transitionTimeout);
  }
  transitionTimeout = setTimeout(() => {
    isTransitionDisabled.value = false;
  }, 500);
});

watch(() => [props.file.file_path, props.file.live_photo_video_path], () => {
  stopMediaPreview();
});

function startMediaPreview() {
  if (!canPreviewVideo.value && !canPreviewAnimatedImage.value) return;
  claimHoverPreview(stopMediaPreview);
  startVideoPreview();
  startAnimatedImagePreview();
}

function stopMediaPreview() {
  stopVideoPreview();
  stopAnimatedImagePreview();
  releaseHoverPreview(stopMediaPreview);
}

let videoPreviewRequest = 0;

function startVideoPreview() {
  if (!canPreviewVideo.value || previewTimer || showVideoPreview.value) return;

  const request = ++videoPreviewRequest;
  previewTimer = setTimeout(async () => {
    previewTimer = null;
    const available = await getGStreamerAvailability();
    if (request !== videoPreviewRequest || !available) return;
    if (!canPreviewVideo.value || !previewVideoPath.value) return;
    // The catalog flag can be stale; playing an online-only video would download it.
    if (request !== videoPreviewRequest) return;

    isVideoPreviewReady.value = false;
    showVideoPreview.value = true;
    await nextTick();

    const video = previewVideoRef.value;
    if (!video || request !== videoPreviewRequest) return;

    video.src = getAssetSrc(previewVideoPath.value);
    video.muted = true;

    try {
      await video.play();
    } catch {
      stopMediaPreview();
    }
  }, 400);
}

function stopVideoPreview() {
  videoPreviewRequest++;
  if (previewTimer) {
    clearTimeout(previewTimer);
    previewTimer = null;
  }

  const video = previewVideoRef.value;
  if (video) {
    video.pause();
    video.removeAttribute('src');
    video.load();
  }

  isVideoPreviewReady.value = false;
  showVideoPreview.value = false;
}

let animatedImagePreviewRequest = 0;

function startAnimatedImagePreview() {
  if (!canPreviewAnimatedImage.value || animatedImagePreviewTimer || showAnimatedImagePreview.value) return;

  const request = ++animatedImagePreviewRequest;
  const filePath = props.file?.file_path || '';
  animatedImagePreviewTimer = setTimeout(() => {
    animatedImagePreviewTimer = null;
    if (!canPreviewAnimatedImage.value) return;
    // The catalog flag can be stale; loading an online-only image would download it.
    if (request !== animatedImagePreviewRequest || props.file?.file_path !== filePath
      || !canPreviewAnimatedImage.value) return;
    isAnimatedImagePreviewReady.value = false;
    showAnimatedImagePreview.value = true;
  }, 400);
}

function stopAnimatedImagePreview() {
  animatedImagePreviewRequest++;
  if (animatedImagePreviewTimer) {
    clearTimeout(animatedImagePreviewTimer);
    animatedImagePreviewTimer = null;
  }
  isAnimatedImagePreviewReady.value = false;
  showAnimatedImagePreview.value = false;
}

function handleDoubleClick(event: MouseEvent) {
  if (isGifFile.value) {
    // The hover preview and viewer must not share an animated GIF resource.
    // Tear down the thumbnail image first, then give the viewer a fresh asset
    // URL so Chromium creates a new decoder from frame zero.
    stopMediaPreview();
    const filePath = props.file?.file_path;
    if (filePath) {
      uiStore.updateFileVersion(filePath);
    }
  }

  emit('dblclicked', {
    shiftKey: event.shiftKey,
    metaKey: event.metaKey,
    ctrlKey: event.ctrlKey,
  });
}

function handleContextMenu(event: MouseEvent) {
  event.preventDefault();
  event.stopPropagation();
  if (props.selectMode) {
    emit('selection-context-menu', event);
    return;
  }
  if (!props.isSelected) {
    emit('clicked', false);
  }
  contextMenuRef.value?.open?.(event.clientX, event.clientY);
}


const cardAspect = computed(() => Math.max(0.3, Number(config.settings.grid.cardAspect) || 1));
const labelLines = computed(() => Math.min(3, Math.max(1, Number(config.settings.grid.labelLines) || 1)));

// Rectangle the picture really occupies inside the card when it is shown whole (scaling "Fit"):
// badges are placed on it so the letterbox bands stay empty.
const badgeBoxStyle = computed((): CSSProperties => {
  const full: CSSProperties = { left: '0', top: '0', right: '0', bottom: '0' };
  const { style, scaling } = config.settings.grid;
  if (style !== 0 || scaling !== 0) return full;
  const size = props.gridSize;
  const boxW = size;
  const boxH = size / cardAspect.value;
  let w = Number(props.file.width || 0);
  let h = Number(props.file.height || 0);
  if (!(w > 0 && h > 0)) return full;
  if (normalizedRotate.value % 180 !== 0) [w, h] = [h, w];
  const scale = Math.min(boxW / w, boxH / h);
  const rw = w * scale;
  const rh = h * scale;
  return { left: `${(boxW - rw) / 2}px`, top: `${(boxH - rh) / 2}px`, width: `${rw}px`, height: `${rh}px` };
});

const layoutStyle = computed(() => {
  const { style } = config.settings.grid;
  const size = props.gridSize;
  if (style === 0) return { width: `${size}px`, height: `${size / cardAspect.value}px` };
  if (style === 1) return { width: '100%', height: `${size}px` };
  return { width: '100%', height: '100%' };
});

// Optional thick bar along the bottom edge of the current thumbnail (full colour, easy to spot).
const showHighlightBar = computed(() => props.isActive && config.settings.thumbHighlightBar !== false);
const highlightBarStyle = computed((): CSSProperties => {
  const color = config.settings.thumbHighlightEnabled
    ? (config.settings.thumbHighlightColor || '#f59e0b')
    : 'var(--color-primary)';
  return { background: props.isContentActive ? color : `color-mix(in srgb, ${color} 60%, transparent)` };
});

// Optional custom colour for the border around the current thumbnail.
const highlightStyle = computed((): CSSProperties | undefined => {
  if (!config.settings.thumbHighlightEnabled || !props.isActive) return undefined;
  const color = config.settings.thumbHighlightColor || '#f59e0b';
  const c = props.isContentActive ? color : `color-mix(in srgb, ${color} 50%, transparent)`;
  // Thicker frame (border + inset ring) and a soft glow so the current thumbnail stands out.
  return {
    borderColor: c,
    boxShadow: `inset 0 0 0 2px ${c}, 0 0 10px 1px ${c}`,
    position: 'relative',
    zIndex: 5,
  };
});

const imgStyle = computed((): CSSProperties => {
  const { style } = config.settings.grid;
  const size = props.gridSize;
  const isRotated = props.file.rotate && props.file.rotate % 180 !== 0;

  if (isRotated) {
    let w = containerWidth.value;
    let h = containerHeight.value;

    // Optimization: For fixed-size grid (style 0), we know dimensions immediately
    if ((w === 0 || h === 0) && style === 0) {
      w = size;
      h = size / cardAspect.value;
    }

    if (w > 0 && h > 0) {
      return {
        position: 'absolute',
        left: '50%',
        top: '50%',
        width: `${h}px`,
        height: `${w}px`,
        maxWidth: 'none',
        maxHeight: 'none',
        flex: 'none',
        transform: `translate(-50%, -50%) rotate(${props.file.rotate}deg)`,
        opacity: 1,
      };
    }
    
    // Fallback: Hide until dimensions are known to prevent blinking/glitches
    return { opacity: 0 };
  }

  // Standard behavior for non-swapped rotations (0, 180, 360...)
  return {
    ...layoutStyle.value,
    transform: `rotate(${props.file.rotate || 0}deg)`,
    opacity: 1,
  } as CSSProperties;
});

const previewMediaStyle = computed((): CSSProperties => {
  const { opacity: _opacity, ...style } = imgStyle.value;
  return style;
});

const uiStore = useUIStore();
const isContentActive = computed(() =>
  uiStore.activePane === 'content' && uiStore.inputStack.length === 0
);
const { locale, messages, t } = useI18n();
const localeMsg = computed(() => messages.value[locale.value] as any);

const menuItems = useFileMenuItems(
  toRef(props, 'file'),
  localeMsg,
  isMac,
  t,
  (action) => emit('action', action),
  { showInAlbum: true },
);

const getGridLabelText = (file: any, option: number) => {
  switch (option) {
    case 0: return '';
    // whole name; CSS clamps it to the available lines with an ellipsis at the end (the extension is in the badge)
    case 1: return file.name || ' ';
    case 2: return formatFileSize(getMediaItemSize(file)) || ' ';
    case 3: return formatDimensionText(file.width, file.height) || ' ';
    case 4: return formatTimestamp(file.taken_date, 'date_time') || ' ';
    case 5: return file.geo_name || ' ';
    case 6: return formatCameraInfo(file.e_make, file.e_model) || ' ';
    case 7: return file.e_lens_model || ' ';
    case 8: return formatCaptureSettings(file.e_focal_length, file.e_exposure_time, file.e_f_number, file.e_iso_speed, file.e_exposure_bias) || ' ';
    default: return '';
  }
};

const getGridLabelTooltip = (file: any, option: number) => {
  if (option === 1) return file.name;
  const text = getGridLabelText(file, option);
  return text === ' ' ? '' : text;
};

type ThumbnailBadge = {
  key: string;
  icon?: Component;
  icons?: Array<{
    icon: Component;
  }>;
  label?: string;
  iconClass?: string;
  iconStyle?: CSSProperties;
  trailingIcon?: Component;
  trailingIconClass?: string;
  trailingIconStyle?: CSSProperties;
};

const normalizedRotate = computed(() => {
  const rotate = Number(props.file.rotate || 0) % 360;
  return rotate < 0 ? rotate + 360 : rotate;
});

const videoDurationBadge = computed(() => formatVideoDurationBadge(props.file));

const thumbnailBadge = computed(() => {
  const summary = Number(config.settings.grid.thumbnailBadge || 0);
  if (summary === THUMBNAIL_BADGE.EMPTY) return '';

  const file = props.file || {};
  switch (summary) {
    case THUMBNAIL_BADGE.FILE_FORMAT: {
      const formatLabel = (file.format_label || '').trim();
      if (formatLabel) return formatLabel.toUpperCase();
      const extension = getFileExtension(file.name || file.file_path || '').trim();
      return extension ? extension.toUpperCase() : '';
    }
    case THUMBNAIL_BADGE.ISO:
      return file.e_iso_speed ? `ISO ${formatCaptureSettingValue(file.e_iso_speed)}` : '';
    case THUMBNAIL_BADGE.SHUTTER_SPEED:
      return formatCaptureSettingValue(file.e_exposure_time);
    case THUMBNAIL_BADGE.APERTURE: {
      const fNumber = formatCaptureSettingValue(file.e_f_number).trim();
      return fNumber ? (fNumber.toLowerCase().startsWith('f/') ? fNumber : `f/${fNumber}`) : '';
    }
    case THUMBNAIL_BADGE.FOCAL_LENGTH:
      return formatCaptureSettingValue(file.e_focal_length);
    case THUMBNAIL_BADGE.EXPOSURE:
      return formatCaptureSettingValue(file.e_exposure_bias);
    default:
      return '';
  }
});

const hasBottomMediaBadges = computed(() => (
  isLivePhoto.value || isMotionPhoto.value || isRawJpegPair.value || props.file?.file_type === 2 || Boolean(props.dedupStatus)
));

// Badge below the upscaled one: lock = the photo has a locked viewport, bookmark = it has a saved one.
const viewportBadgeIcon = computed<Component | null>(() => {
  if (standaloneViewer.value || config.settings.grid.viewportBadges === false) return null;
  void savedViewportsVersion.value;
  const saved = getSavedViewport(props.file?.file_path);
  if (!saved) return null;
  return saved.locked === true ? IconLock : IconBookmark;
});

// Badge below the rating: the photo has an upscaled result (2 = HQ: better model / only one, 1 = LQ: fast model).
const upscaleBadgeLevel = computed(() => {
  if (standaloneViewer.value || config.settings.grid.upscaleBadges === false) return 0;
  return upscaleLevel(props.file?.file_path);
});

const statusBadges = computed<ThumbnailBadge[]>(() => {
  const badges: ThumbnailBadge[] = [];
  const metaIcons: ThumbnailBadge['icons'] = [];
  const rating = Number(props.file.rating || 0);
  const cullingFlag = Number(props.file.culling_flag ?? props.file.cullingFlag ?? 0);
  const cullingIcon = cullingFlag === 1
    ? IconFlagFilled
    : cullingFlag === 2
      ? IconFlagOff
      : undefined;
  const cullingIconClass = cullingFlag === 1
    ? 'text-primary'
    : cullingFlag === 2
      ? 'text-error'
      : undefined;

  // Rating (star + number), favourite (heart) and culling (flag) are separate badges in this
  // order, so the gap is the same between each pair of them.
  const hasFavorite = Boolean(props.file.is_favorite);
  const hasRating = rating > 0;
  if (hasRating) {
    badges.push({
      key: 'rating',
      icon: IconStarFilled,
      iconClass: 'text-warning',
      label: `${rating}`,
    });
  }
  if (hasFavorite) {
    badges.push({
      key: 'favorite',
      icon: IconHeartFilled,
      iconClass: 'text-error',
    });
  }
  if (cullingIcon) {
    badges.push({
      key: cullingFlag === 1 ? 'culling-pick' : 'culling-reject',
      icon: cullingIcon,
      iconClass: cullingIconClass,
    });
  }
  
  if (props.file.has_tags) metaIcons.push({ icon: IconTag });
  if (props.file.has_collections) metaIcons.push({ icon: IconCollection });
  if (metaIcons.length > 0) {
    badges.push({
      key: 'meta',
      icons: metaIcons,
    });
  }

  return badges;
});
</script>
