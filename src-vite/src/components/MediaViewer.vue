<template>
  <Teleport to="body" :disabled="!previewFullScreen">
  <div 
    :class="['w-full flex flex-col items-center justify-center', previewFullScreen ? 'fixed inset-0 z-[200]' : 'relative', isFullScreen ? 'bg-base-200' : '', toolbarOnly ? '' : 'h-full group']"
    :style="toolbarOnly ? undefined : viewBackgroundStyle"
    @mousemove="handleMouseMove"
    @mouseover="handleRawControlsHover"
    @mouseleave="handleMouseLeave"
    @contextmenu.prevent
    ref="containerRef"
  >
    <!-- Toolbar -->
    <div 
      v-if="showToolbar"
      id="responsiveDiv"
      ref="toolbarRef"
      :class="computedToolbarClass"
      :style="toolbarToneStyle"
      data-tauri-drag-region
    >
      <!-- App Icon + Title (left side, ImageViewer on Windows) -->
      <div v-if="showDesktopWindowControls && mode === 2 && showWindowControlsBar" class="absolute left-0 top-0 h-10 flex items-center px-3 select-none" data-tauri-drag-region>
        <img :src="iconLogo" class="w-5 h-5 mr-2 rounded" data-tauri-drag-region />
        <span class="text-nowrap text-sm text-base-content/70 overflow-hidden whitespace-pre text-ellipsis" data-tauri-drag-region>
          {{ $t('image_viewer.title') }}
        </span>
      </div>
      <div ref="buttonsRef" class="flex items-center space-x-1">
        <TButton
          :icon="IconPrev"
          :disabled="fileIndex <= 0 || isSlideShow || !canInteract"
          :tooltip="$t('image_viewer.toolbar.prev')"
          @click="triggerPrev" 
        />
        <TButton
          :icon="IconNext"
          :disabled="fileIndex < 0 || fileIndex >= fileCount - 1 || isSlideShow || !canInteract"
          :tooltip="$t('image_viewer.toolbar.next')"
          @click="triggerNext" 
        />
        <div class="flex items-center gap-0.5">
          <TButton
            :icon="isSlideShow ? IconPause : IconPlay"
            :disabled="fileIndex < 0 || !canSlideShow || !canInteract"
            :selected="isSlideShow && canSlideShow"
            :tooltip="!canSlideShow
              ? $t('image_viewer.toolbar.slide_show')
              : (isSlideShow ? $t('image_viewer.toolbar.pause') : $t('image_viewer.toolbar.slide_show'))"
            @click="handleToggleSlideShow"
          />
          <ContextMenu v-if="isSlideShow && canSlideShow"
            :menuItems="slideShowIntervalMenuItems"
            :disabled="fileIndex < 0 || !canSlideShow || !canInteract"
            @open-change="handleMenuOpenChange"
            @click.stop
          >
            <template #trigger="{ toggle }">
              <button
                class="h-8 min-w-8 px-1 inline-flex items-center justify-center gap-0.5 rounded-box text-xs cursor-pointer"
                :class="[
                  fileIndex < 0 || !canSlideShow || !canInteract
                    ? 'cursor-default text-base-content/30'
                    : 'text-base-content/70 hover:bg-base-100/30'
                ]"
                :disabled="fileIndex < 0 || !canSlideShow || !canInteract"
                :title="$t('settings.image_view.slide_show_interval', { second: getSlideShowInterval(effectiveSlideShowIntervalIndex) })"
                @click.stop="toggle"
              >
                <span>{{ currentSlideShowIntervalLabel }}</span>
                <IconArrowDown class="w-3 h-3" />
              </button>
            </template>
          </ContextMenu>
        </div>
        <TButton
          :icon="IconZoomOut"
          :disabled="fileIndex < 0 || imageScale <= imageMinScale || isSlideShow || !canInteract"
          :tooltip="$t('image_viewer.toolbar.zoom_out')"
          :shortcut="shortcut('view.zoomOut')"
          @click="handleZoomOut"
        />
        <TButton
          :icon="IconZoomIn"
          :disabled="fileIndex < 0 || imageScale >= imageMaxScale || isSlideShow || !canInteract"
          :tooltip="$t('image_viewer.toolbar.zoom_in')"
          :shortcut="shortcut('view.zoomIn')"
          @click="handleZoomIn" 
        />
        <TButton
          :icon="!isZoomFit ? IconZoomFit : IconZoomActual"
          :disabled="fileIndex < 0 || isSlideShow || !canInteract"
          :tooltip="!isZoomFit ? $t('image_viewer.toolbar.zoom_fit') : $t('image_viewer.toolbar.zoom_actual')"
          :shortcut="shortcut('view.zoomFit')"
          @click="$emit('update:isZoomFit', !isZoomFit)"
        />
        <TButton
          :icon="IconInformation"
          :disabled="fileIndex < 0 || !canInteract"
          :tooltip="$t('image_viewer.toolbar.info_tip')"
          :shortcut="shortcut('view.infoTip')"
          @click="toggleInfoTip()"
        />
        <TButton
          v-if="file?.file_type !== 2 && !standaloneViewer"
          :icon="IconBookmark"
          :disabled="fileIndex < 0 || isSlideShow || !canInteract"
          :selected="hasSavedViewport && !isSlideShow"
          :tooltip="hasSavedViewport ? $t('image_viewer.toolbar.viewport_clear') : $t('image_viewer.toolbar.viewport_save')"
          :shortcut="shortcut(hasSavedViewport ? 'view.clearViewport' : 'view.saveViewport')"
          @click="toggleSavedViewport"
        />
        <TButton
          :icon="IconRotate"
          :disabled="fileIndex < 0 || isSlideShow || !canInteract"
          :iconStyle="{ transform: `rotate(${file?.rotate ?? 0}deg)`, transition: 'transform 0.3s' }"
          :selected="(file?.rotate ?? 0) % 360 !== 0 && !isSlideShow"
          :tooltip="$t('menu.meta.rotate')"
          :shortcut="shortcut('meta.rotate')"
          @click="$emit('item-action', { action: 'rotate', index: fileIndex })"
        />
        <template v-if="showExtraIcons">
          <TButton
            :icon="file?.is_favorite ? IconHeartFilled : IconHeart"
            :disabled="fileIndex < 0 || isSlideShow || !canInteract"
            :selected="file?.is_favorite && !isSlideShow"
            :tooltip="file?.is_favorite ? $t('menu.meta.unfavorite') : $t('menu.meta.favorite')"
            :shortcut="shortcut('meta.favorite')"
            @click="$emit('item-action', { action: 'favorite', index: fileIndex })"
          />
          <ContextMenu
            :menuItems="ratingMenuItems"
            :disabled="fileIndex < 0 || isSlideShow || !canInteract"
            @open-change="handleMenuOpenChange"
            @click.stop
          >
            <template #trigger="{ toggle }">
              <TButton
                :icon="Number(file?.rating || 0) > 0 ? IconStarFilled : IconStar"
                :disabled="fileIndex < 0 || isSlideShow || !canInteract"
                :selected="Number(file?.rating || 0) > 0 && !isSlideShow"
                :tooltip="$t('rating.title')"
                :shortcut="ratingShortcutLabel"
                @click.stop="toggle"
              />
            </template>
          </ContextMenu>
          <TButton
            :icon="Number(file?.culling_flag ?? file?.cullingFlag ?? 0) === 1 ? IconFlagFilled : IconFlag"
            :disabled="fileIndex < 0 || isSlideShow || !canInteract"
            :selected="Number(file?.culling_flag ?? file?.cullingFlag ?? 0) === 1 && !isSlideShow"
            :tooltip="`${$t('culling.title')}: ${$t('culling.picks')}`"
            :shortcut="shortcut('meta.culling.pick')"
            @click="$emit('item-action', { action: 'culling-pick-toggle', index: fileIndex })"
          />
          <TButton
            :icon="Number(file?.culling_flag ?? file?.cullingFlag ?? 0) === 2 ? IconFlagFilled : IconFlagOff"
            :disabled="fileIndex < 0 || isSlideShow || !canInteract"
            :selected="Number(file?.culling_flag ?? file?.cullingFlag ?? 0) === 2 && !isSlideShow"
            :tooltip="`${$t('culling.title')}: ${$t('culling.rejected')}`"
            :shortcut="shortcut('meta.culling.reject')"
            @click="$emit('item-action', { action: 'culling-reject-toggle', index: fileIndex })"
          />
          <TButton
            :icon="IconTag"
            :disabled="fileIndex < 0 || isSlideShow || !canInteract"
            :selected="file?.has_tags && !isSlideShow"
            :tooltip="$t('menu.meta.tag')"
            :shortcut="shortcut('meta.tag')"
            @click="$emit('item-action', { action: 'tag', index: fileIndex })"
          />
          <TButton
            :icon="IconCollection"
            :disabled="fileIndex < 0 || isSlideShow || !canInteract"
            :selected="file?.has_collections && !isSlideShow"
            :tooltip="$t('menu.meta.collection')"
            :shortcut="shortcut('meta.collection')"
            @click="$emit('item-action', { action: 'add-to-collection', index: fileIndex })"
          />
          <!-- <TButton
            v-if="mode !== 2"
            :icon="IconFileInfo"
            :disabled="fileIndex < 0 || isSlideShow || !canInteract"
            :tooltip="$t('menu.file.show_info')"
            :shortcut="shortcut('meta.info')"
            @click="$emit('item-action', { action: 'info', index: fileIndex })"
          /> -->
        </template>
        <!-- Linked viewport control (Compare mode only) -->
        <template v-if="mode === 2 && showSyncViewportControl">
          <IconSeparator class="t-icon-size-sm text-base-content/30" />
          <TButton
            :icon="IconLink"
            :selected="isSyncViewport"
            :tooltip="isSyncViewport ? $t('image_viewer.toolbar.sync_viewport_off') : $t('image_viewer.toolbar.sync_viewport_on')"
            @click="$emit('item-action', { action: 'toggle-sync-viewport' })"
          />
        </template>
        <ContextMenu v-if="mode !== 2"
          ref="contextMenuRef"
          :iconMenu="IconMore"
          :menuItems="singleFileMenuItems"
          :disabled="fileIndex < 0 || isSlideShow || !canInteract"
          @open-change="handleMenuOpenChange"
          @click.stop
        />
        <IconSeparator v-if="mode !== 2" class="t-icon-size-sm text-base-content/30" />
        <TButton
          :icon="!isFullScreen ? IconFullScreen : IconRestoreScreen"
          :tooltip="!isFullScreen ? $t('image_viewer.toolbar.fullscreen') : $t('image_viewer.toolbar.exit_fullscreen')"
          :disabled="!canInteract"
          :shortcut="shortcut('view.toggleFullscreen')"
          @click="toggleFullScreen"
        />
        <TButton
          v-if="file?.file_type !== 2"
          :icon="hasViewportLock ? IconLock : IconUnlock"
          :disabled="fileIndex < 0 || isSlideShow || !canInteract"
          :selected="hasViewportLock && !isSlideShow"
          :tooltip="hasViewportLock ? $t('image_viewer.toolbar.viewport_unlock') : $t('image_viewer.toolbar.viewport_lock')"
          :shortcut="shortcut('view.viewportLock')"
          @click.stop="toggleViewportLock"
        />
        <TButton
          v-if="file?.file_type !== 2"
          :icon="IconHandLock"
          :disabled="!canInteract"
          :selected="config.settings.viewportLockMode === 1"
          :tooltip="config.settings.viewportLockMode === 1 ? $t('image_viewer.toolbar.viewport_lock_mode_free') : $t('image_viewer.toolbar.viewport_lock_mode_block')"
          :shortcut="shortcut('view.viewportLockMode')"
          @click.stop="toast.info($t(toggleViewportLockMode(config) === 1 ? 'image_viewer.viewport_lock_mode_free' : 'image_viewer.viewport_lock_mode_block'))"
        />
        <TButton
          v-if="file?.file_type !== 2"
          :icon="IconLockCarry"
          :disabled="!canInteract"
          :selected="config.settings.viewportLockCarry === true"
          :tooltip="config.settings.viewportLockCarry === true ? $t('image_viewer.toolbar.viewport_lock_carry_off') : $t('image_viewer.toolbar.viewport_lock_carry_on')"
          :shortcut="shortcut('view.viewportLockCarry')"
          @click.stop="toast.info($t(toggleViewportLockCarry(config) ? 'image_viewer.viewport_lock_carry_on' : 'image_viewer.viewport_lock_carry_off'))"
        />
        <div v-if="file?.file_type !== 2" data-upscale-button class="inline-flex" @contextmenu.prevent.stop="openUpscaleMenu">
          <TButton
            :icon="IconSparkles"
            :disabled="!canInteract || !isUpscalablePath(file?.file_path || '')"
            :selected="upscaleState !== 'off'"
            :tooltip="upscaleState === 'off' ? $t('image_viewer.toolbar.upscale') : upscaleState === 'pending' ? $t('image_viewer.toolbar.upscale_working') : $t('image_viewer.toolbar.upscale_off')"
            :shortcut="shortcut('view.upscale')"
            @click.stop="onUpscaleButton"
          />
        </div>
        <TButton
          v-if="file?.file_type !== 2"
          :icon="panMode === PAN_FREE ? IconArrowsCrossFilled : IconArrowsCross"
          :disabled="!canInteract"
          :selected="panMode !== PAN_OFF"
          :tooltip="$t(`image_viewer.${PAN_MODE_LABEL_KEYS[panMode]}`)"
          :shortcut="shortcut('view.cyclePanBeyondEdges')"
          @click.stop="toast.info($t(`image_viewer.${PAN_MODE_LABEL_KEYS[cyclePanMode(config)]}`))"
        />
        <div v-if="file?.file_type !== 2" data-navigator-button class="inline-flex">
          <TButton
            :icon="IconNavigator"
            :disabled="!canInteract"
            :selected="[1, 4, 5].includes(Number(config.settings.navigatorViewMode))"
            :tooltip="$t('image_viewer.toolbar.navigator_mode', { mode: navigatorModeLabel(Number(config.settings.navigatorViewMode ?? 0)) })"
            @click.stop="openNavigatorMenu"
          />
        </div>
        <TButton v-if="isFullScreen"
          :icon="config.mediaViewer.fullScreenToolbarPinned ? IconPin : IconUnPin"
          :selected="config.mediaViewer.fullScreenToolbarPinned === true"
          :disabled="!canInteract"
          :tooltip="config.mediaViewer.fullScreenToolbarPinned ? $t('image_viewer.toolbar.unpin') : $t('image_viewer.toolbar.pin')"
          @click.stop="config.mediaViewer.fullScreenToolbarPinned = !config.mediaViewer.fullScreenToolbarPinned"
        />
        <TButton v-if="mode !== 2 && !isFullScreen"
          :icon="config.mediaViewer.isPinned ? IconPin : IconUnPin"
          :disabled="fileIndex < 0 || !canInteract"
          :tooltip="!config.mediaViewer.isPinned ? $t('image_viewer.toolbar.pin') : $t('image_viewer.toolbar.unpin')"
          @click="toggleToolbarPin"
        />
        <TButton
          v-if="isFullScreen || (mode === 0 && config.mediaViewer.isPinned)"
          :icon="IconClose"
          :tooltip="$t('image_viewer.toolbar.close')"
          :disabled="!canInteract"
          @click.stop="$emit('close')"
        />
      </div>
    </div>

    <!-- Window Control Buttons (top-right) -->
    <div v-if="showWindowControlsBar && showWindowControls && showDesktopWindowControls" class="absolute top-0 right-0 z-90 flex items-center" @mousedown.stop>
      <IconWinMinus 
        class="p-3 w-12 h-10 text-base-content/70 hover:text-base-content hover:bg-base-100 transition-colors duration-300 cursor-pointer" 
        @click.stop="minimizeWindow" 
      />
      <component :is="isMaximized ? IconWinRestore : IconWinMaximize" 
        class="p-3 w-12 h-10 text-base-content/70 hover:text-base-content hover:bg-base-100 transition-colors duration-300 cursor-pointer" 
        @click.stop="toggleMaximizeWindow" 
      />
      <IconClose 
        class="p-3 w-12 h-10 text-base-content/70 hover:text-base-content hover:bg-red-500 transition-colors duration-300 cursor-pointer" 
        @click.stop="$emit('close')" 
      />
    </div>

    <!-- Elements below only rendered when not toolbar-only -->
    <template v-if="!toolbarOnly">
    <!-- Close Button (Top Right) -->
    <button 
      v-if="mode === 0 && !config.mediaViewer.isPinned && !isFullScreen"
      class="preview-press-button absolute right-2 top-2 z-90 p-2 rounded-full text-base-content/70 bg-base-100/30 hover:text-base-content hover:bg-base-100/70 cursor-pointer"
      @click.stop="$emit('close')"
      @dblclick.stop
    >
      <span class="preview-press-icon flex pointer-events-none"><IconClose class="w-5 h-5" /></span>
    </button>

    <div
      ref="mediaAreaRef"
      class="flex-1 w-full min-h-0 relative"
      @dblclick="$emit('media-dblclick')"
      @contextmenu.prevent="handleBackgroundContextMenu"
    >
      <Transition name="fade">
      <div
        v-if="showStatusBadges && (quickViewStatusBadges.length > 0 || statusFeedbackVisible)"
        class="pointer-events-none absolute left-4 top-4 z-30 flex max-w-[calc(100%-2.5rem)] flex-wrap gap-1"
      >
        <div v-if="unfavoriteFeedback && !file?.is_favorite" class="thumb-badge"
          role="status" :aria-label="$t('menu.meta.unfavorite')">
          <IconHeart class="h-3.5 w-3.5" />
        </div>
        <div v-else-if="statusFeedbackVisible && quickViewStatusBadges.length === 0" class="thumb-badge">—</div>
        <div
          v-for="badge in quickViewStatusBadges"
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
          <span v-if="badge.label" class="leading-none">{{ badge.label }}</span>
          <component
            v-if="badge.trailingIcon"
            :is="badge.trailingIcon"
            :class="['h-3.5 w-3.5 shrink-0', badge.trailingIconClass]"
          />
        </div>
      </div>
      </Transition>

      <!-- Previous Button (Overlay, media-area anchored) -->
      <button
        v-if="!isSlideShow && (showOverlayNav || previewFullScreen)"
        class="preview-press-button absolute left-2 top-1/2 -translate-y-1/2 z-70 p-2 rounded-full bg-base-100/30 backdrop-blur-md transition-opacity duration-200"
        :class="[
          isHoverLeft ? (hasPrevious ? 'opacity-100 pointer-events-auto hover:text-base-content hover:bg-base-100/80 cursor-pointer' : 'opacity-30 cursor-default') : 'opacity-0 pointer-events-none'
        ]"
        :disabled="!hasPrevious"
        @click.stop="triggerPrev"
        @dblclick.stop
      >
        <span class="preview-press-icon flex pointer-events-none"><IconLeft class="w-8 h-8" /></span>
      </button>

      <!-- Next Button (Overlay, media-area anchored) -->
      <button
        v-if="!isSlideShow && (showOverlayNav || previewFullScreen)"
        class="preview-press-button absolute right-2 top-1/2 -translate-y-1/2 z-70 p-2 rounded-full bg-base-100/30 backdrop-blur-md transition-opacity duration-200"
        :class="[
          isHoverRight ? (hasNext ? 'opacity-100 pointer-events-auto hover:text-base-content hover:bg-base-100/80 cursor-pointer' : 'opacity-30 cursor-default') : 'opacity-0 pointer-events-none'
        ]"
        :disabled="!hasNext"
        @click.stop="triggerNext"
        @dblclick.stop
      >
        <span class="preview-press-icon flex pointer-events-none"><IconRight class="w-8 h-8" /></span>
      </button>

      <div
        v-if="isLivePhotoLike"
        :class="[
          'absolute inset-0 z-10 transition-opacity duration-150',
          isLivePhotoPlaying ? 'opacity-100' : 'pointer-events-none opacity-0',
        ]"
      >
        <Video
          class="h-full w-full"
          :filePath="livePhotoVideoPath"
          :rotate="file?.rotate ?? 0"
          :isZoomFit="isZoomFit"
          :isSlideShow="isSlideShow"
          :isActive="isPlaybackActive && isLivePhotoPlaying"
          :playOnActivate="true"
          :viewportState="livePhotoViewport"
          :showControls="false"
          :showPlayOverlay="false"
          @message-from-video-viewer="handleMessageFromImageViewer"
          @slideshow-next="emit('slideshow-next')"
          @context-menu="handleContextMenu"
          @pointerdown.capture="handleOverlayPointerDown"
          @pointerup.capture="handleOverlayPointerUp"
          @pointercancel.capture="resetOverlayPointer"
        ></Video>
      </div>

      <div
        v-if="file?.file_type === 1 || file?.file_type === 3"
        :class="[
          isLivePhotoLike
            ? 'absolute inset-0 z-20 transition-opacity duration-150'
            : 'contents',
          isLivePhotoLike && (isLivePhotoPlaying ? 'pointer-events-none opacity-0' : 'opacity-100'),
        ]"
      >
        <Image
          ref="mediaRef"
          :showAfAreas="showAfAreas"
          :afAreaFeedbackRequest="afAreaFeedbackRequest"
          :filePath="file?.file_path"
          :fileId="file?.id"
          :fileAlbumId="file?.album_id"
          :fileKeepPreview="!!file?.is_favorite || Number(file?.rating || 0) > 0"
          :allowViewportFollow="mode === 2"
          :hideCursorWhenIdle="mode === 2"
          :fileSize="Number(file?.size || 0)"
          :fileCreatedAt="Number(file?.created_at || 0)"
          :fileBitDepth="Number(file?.bit_depth || 0)"
          :fileType="file?.file_type"
          :originalUnavailable="originalUnavailable"
          :rawPairPath="file?.media_subtype === 'raw_jpeg_pair' ? file?.live_photo_video_path : ''"
          :fileVersion="file?.modified_at || 0"
          :imageWidth="file?.width"
          :imageHeight="file?.height"
          :thumbnailSrc="file?.thumbnail || ''"
          :showThumbnailPlaceholder="showThumbnailPlaceholder"
          :showInlineLoading="mode === 2"
          :suppressAutoNavigator="suppressAutoNavigator && !previewFullScreen"
          :nextFilePath="nextFilePath"
          :neighborFilePaths="neighborFilePaths"
          :rotate="file?.rotate ?? 0"
          :isZoomFit="isZoomFit"
          :isSlideShow="isSlideShow"
          :slideShowTransitionMode="slideShowTransitionMode"
          @update:isZoomFit="(val: boolean) => $emit('update:isZoomFit', val)"
          @scale="(e) => $emit('scale', e)"
          @viewport-change="(e) => $emit('viewport-change', e)"
          @saved-viewport-change="(v: boolean) => hasSavedViewport = v"
          @viewport-lock-change="(v: boolean) => hasViewportLock = v"
          @upscale-change="(v: string) => upscaleState = v"
          @loupe-change="(v: boolean) => loupeActive = v"
          @message-from-image-viewer="handleMessageFromImageViewer"
          @context-menu="handleContextMenu"
          @pointerdown.capture="handleOverlayPointerDown"
          @pointerup.capture="handleOverlayPointerUp"
          @pointercancel.capture="resetOverlayPointer"
        ></Image>
      </div>

      <button
        v-if="isLivePhotoLike"
        class="absolute left-4 bottom-4 z-60 inline-flex h-10 items-center gap-2 rounded-box bg-base-100/70 px-3 text-sm font-medium text-base-content/70 shadow"
        :class="originalUnavailable ? 'cursor-default opacity-50' : 'hover:bg-base-100 hover:text-base-content cursor-pointer'"
        :disabled="originalUnavailable"
        @mouseenter="startLivePhotoPreview"
        @mouseleave="isLivePhotoPlaying = false"
        @click.stop
        @dblclick.stop
      >
        <IconLivePhoto class="h-4 w-4" />
        <span class="text-xs font-semibold uppercase tracking-wider leading-none">{{ isLivePhoto ? t('image_viewer.live') : t('image_viewer.motion') }}</span>
      </button>

      <div
        v-if="file?.file_type === 2"
        class="absolute inset-0 z-20"
      >
        <Video
          ref="mediaRef"
          class="h-full w-full"
          :filePath="file?.file_path"
          :fileId="file?.id"
          :thumbnailSrc="file?.thumbnail || ''"
          :originalUnavailable="originalUnavailable"
          :rotate="file?.rotate ?? 0"
          :isZoomFit="isZoomFit"
          :isSlideShow="isSlideShow"
          :isActive="isPlaybackActive"
          @scale="(e) => $emit('scale', e)"
          @viewport-change="(e) => $emit('viewport-change', e)"
          @message-from-video-viewer="handleMessageFromImageViewer"
          @slideshow-next="emit('slideshow-next')"
          @context-menu="handleContextMenu"
          @pointerdown.capture="handleOverlayPointerDown"
          @pointerup.capture="handleOverlayPointerUp"
          @pointercancel.capture="resetOverlayPointer"
        ></Video>
      </div>
    </div>

    </template>

    <ContextMenu
      ref="navigatorContextMenuRef"
      class="absolute h-0 w-0 overflow-hidden pointer-events-none"
      :menuItems="navigatorMenuItems"
      @open-change="handleMenuOpenChange"
    >
      <template #trigger><span /></template>
    </ContextMenu>

    <ContextMenu
      ref="upscaleContextMenuRef"
      class="absolute h-0 w-0 overflow-hidden pointer-events-none"
      :menuItems="upscaleMenuItems"
      @open-change="handleMenuOpenChange"
    >
      <template #trigger><span /></template>
    </ContextMenu>

    <ContextMenu
      ref="backgroundContextMenuRef"
      class="absolute h-0 w-0 overflow-hidden pointer-events-none"
      :menuItems="viewBackgroundMenuItems"
      @open-change="handleMenuOpenChange"
    >
      <template #trigger><span /></template>
    </ContextMenu>
  </div>
  </Teleport>
</template>

<script setup lang="ts">
import { OVERLAY_CLICK_MOVE_TOLERANCE } from '@/common/constants';
import { defineAsyncComponent, ref, computed, watch, onMounted, onUpdated, onBeforeUnmount, nextTick, type Component, type CSSProperties } from 'vue';
import { useI18n } from 'vue-i18n';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { runPreviewWindowOperation, recoverPreviewWindowFocus } from '@/common/previewWindow';
import { config, libConfig } from '@/common/config';
import { useToast } from '@/common/toast';
import { cyclePanMode, normalizePanMode, PAN_MODE_LABEL_KEYS, PAN_FREE, PAN_OFF } from '@/common/panBeyondEdges';
import { toggleViewportLockCarry, toggleViewportLockMode } from '@/common/viewportLock';
import { isUpscalablePath } from '@/common/upscaler';
import { open as openFileDialog } from '@tauri-apps/plugin-dialog';
import { toggleInfoTip } from '@/common/infoTip';
import { isWin, isMac, isLinux, getSlideShowInterval, getThumbUrl, isFullPictureUrl } from '@/common/utils';
import { withQuery } from '@/common/hybridPreview';
import { getShortcutLabel, ShortcutActionId, ShortcutPlatform, VIEW_BACKGROUND_SHORTCUTS } from '@/common/shortcuts';
import { isOriginalUnavailable, setFileAccessibility } from '@/common/availability';
import { getMotionPhotoVideoPath, checkFileAccessibility } from '@/common/api';

import Image from '@/components/Image.vue';
import { emit as tauriEmit } from '@tauri-apps/api/event';
import TButton from '@/components/TButton.vue';
import { 
  IconLeft, 
  IconRight,
  IconPrev,
  IconNext,
  IconPlay,
  IconPause,
  IconArrowDown,
  IconZoomIn,
  IconZoomOut,
  IconZoomFit,
  IconZoomActual,
  IconBookmark,
  IconFullScreen,
  IconRestoreScreen,
  IconPin,
  IconUnPin,
  IconLock,
  IconUnlock,
  IconSparkles,
  IconNavigator,
  IconLockCarry,
  IconHandLock,
  IconArrowsCross,
  IconArrowsCrossFilled,
  IconSeparator,
  IconClose,
  IconMore,
  IconHeart,
  IconHeartFilled,
  IconFlag,
  IconFlagFilled,
  IconFlagOff,
  IconStar,
  IconStarFilled,
  IconCollection,
  IconTag,
  IconComment,
  IconRotate,
  IconFileInfo,
  IconInformation,
  IconDot,
  IconWinMinus,
  IconWinMaximize,
  IconWinRestore,
  IconLink,
  IconPalette,
  IconVideoPlay,
  IconLivePhoto,
  IconExclamation,
} from '@/common/icons';
import ContextMenu from '@/components/ContextMenu.vue';
import iconLogo from '@/assets/images/icon.png';
import { standaloneViewer } from '@/common/standalone';
import { openUpscaleStudio, isUpscaleStudioPath } from '@/common/upscaleStudio';
import { useFileMenuItems } from '@/common/fileMenu';

const Video = defineAsyncComponent(() => import('@/components/Video.vue'));

const props = defineProps({
  // 0: quick view, 1: filmstrip, 2: image viewer
  mode: {
    type: Number,
    default: 0
  },
  isFullScreen: {
    type: Boolean,
    default: false
  },
  file: {
    type: Object,
    default: null
  },
  hasPrevious: {
    type: Boolean,
    default: false
  },
  hasNext: {
    type: Boolean,
    default: false
  },
  fileIndex: {
    type: Number,
    default: -1
  },
  fileCount: {
    type: Number,
    default: 0
  },
  neighborFilePaths: {
    type: Array,
    default: () => [],
  },
  nextFilePath: {
    type: String,
    default: ''
  },
  suppressAutoNavigator: { type: Boolean, default: false },
  showThumbnailPlaceholder: {
    type: Boolean,
    default: false,
  },
  isSlideShow: {
    type: Boolean,
    default: false
  },
  canSlideShow: {
    type: Boolean,
    default: true
  },
  slideShowIntervalIndex: {
    type: Number,
    default: null
  },
  canInteract: {
    type: Boolean,
    default: true
  },
  imageScale: {
    type: Number,
    default: 1
  },
  imageMinScale: {
    type: Number,
    default: 0
  },
  imageMaxScale: {
    type: Number,
    default: 10
  },
  isZoomFit: {
    type: Boolean,
    default: true
  },
  showSyncViewportControl: {
    type: Boolean,
    default: false,
  },
  isPlaybackActive: {
    type: Boolean,
    default: true
  },
  isSyncViewport: {
    type: Boolean,
    default: false
  },
  showWindowControls: {
    type: Boolean,
    default: false
  },
  showToolbar: {
    type: Boolean,
    default: true
  },
  showOverlayNav: {
    type: Boolean,
    default: true
  },
  toolbarOnly: {
    type: Boolean,
    default: false
  },
  forceToolbarVisible: {
    type: Boolean,
    default: false
  },
});

const isLivePhotoPlaying = ref(false);
const isLivePhoto = computed(() => props.file?.media_subtype === 'live_photo' && !!props.file?.live_photo_video_path);
const isMotionPhoto = computed(() => props.file?.media_subtype === 'motion_photo');
// Both Apple Live Photos and Android Motion Photos play a short video layered
// over the still image, so they share the same UI/playback path.
const isLivePhotoLike = computed(() => isLivePhoto.value || isMotionPhoto.value);
const motionPhotoVideoPath = ref<string | null>(null);
const livePhotoVideoPath = computed(() =>
  isLivePhoto.value ? props.file?.live_photo_video_path : motionPhotoVideoPath.value,
);
const livePhotoViewport = ref<Record<string, number | boolean> | null>(null);
const panMode = computed(() => normalizePanMode(config.settings.panBeyondEdges));
const hasViewportLock = ref(false);   // the viewport of the current image is locked
const upscaleState = ref('off');   // upscaled result of a small photo: off / pending / on
const hasSavedViewport = ref(false);   // current image has a saved viewport (zoom + position)
let motionPhotoVideoRequestSeq = 0;

function startLivePhotoPreview() {
  if (originalUnavailable.value || !livePhotoVideoPath.value) return;
  emit('activate');
  const viewport = mediaRef.value?.getViewportState?.();
  // Preserve the still image's visible region for the Live Photo preview.
  // Video.applyViewportState() remaps that normalized viewport to the video's
  // own source dimensions, so mismatched image/video sizes still line up.
  livePhotoViewport.value = viewport
    ? { ...viewport, isZoomFit: false }
    : null;
  isLivePhotoPlaying.value = true;
}

watch(
  () => [props.file?.id, props.file?.media_subtype, props.file?.modified_at],
  async ([fileId, mediaSubtype]) => {
    const requestSeq = ++motionPhotoVideoRequestSeq;
    isLivePhotoPlaying.value = false;
    livePhotoViewport.value = null;
    motionPhotoVideoPath.value = null;
    // For Motion Photos the embedded MP4 has to be extracted (cached) before
    // the generic video pipeline can play it.
    if (mediaSubtype === 'motion_photo' && fileId != null) {
      try {
        const path = await getMotionPhotoVideoPath(fileId);
        if (requestSeq === motionPhotoVideoRequestSeq) {
          motionPhotoVideoPath.value = path;
        }
      } catch (error) {
        if (requestSeq === motionPhotoVideoRequestSeq) {
          console.error('Failed to prepare motion photo video:', error);
        }
      }
    }
  },
  { immediate: true },
);

const emit = defineEmits([
  'prev', 
  'next', 
  'toggle-slide-show', 
  'update:slideShowIntervalIndex',
  'close', 
  'scale', 
  'update:isZoomFit', 
  'item-action', 
  'toggle-full-screen', 
  'slideshow-next', 
  'media-dblclick', 
  'viewport-change',
  'view-background-change',
  'activate',
  'toggle-af-areas',
]);

const { locale, messages, t } = useI18n();
const localeMsg = computed(() => messages.value[locale.value] as any);

const contextMenuRef = ref<any>(null);
const backgroundContextMenuRef = ref<any>(null);
const containerRef = ref<HTMLElement | null>(null);
const mediaAreaRef = ref<HTMLElement | null>(null);
const mediaRef = ref<any>(null);
const toast = useToast();
const showAfAreas = computed({
  get: () => Boolean(config.mediaViewer.showAfAreas),
  set: (value: boolean) => {
    config.mediaViewer.showAfAreas = value;
    void tauriEmit('af-area-display-changed', value).catch(console.error);
  },
});
const afAreaFeedbackRequest = ref<{ filePath: string; fileVersion: number } | null>(null);
function toggleAfAreas() {
  if (props.fileIndex < 0 || !props.canInteract || ![1, 3].includes(Number(props.file?.file_type))) return;
  if (props.toolbarOnly) {
    emit('toggle-af-areas');
    return;
  }
  const enabled = !showAfAreas.value;
  // Only the clicked pane may notify, and only for the file present at this click.
  afAreaFeedbackRequest.value = enabled ? {
    filePath: props.file?.file_path || '',
    fileVersion: props.file?.modified_at || 0,
  } : null;
  showAfAreas.value = enabled;
}

const isHoverLeft = ref(false);
const isHoverRight = ref(false);
const isHoverTop = ref(false);
const isHoverBottom = ref(false);
const toolbarPosition = ref<'top' | 'bottom'>('top');
const hasOpenMenu = ref(false);

// Responsive toolbar
const containerWidth = ref(0);
const buttonsRef = ref<HTMLElement | null>(null);
const toolbarRef = ref<HTMLElement | null>(null);
// Drag to 100 % (loupe) in progress: the top toolbar is hidden meanwhile (also when pinned).
const loupeActive = ref(false);

// ---------------------------------------------------------------------------------------------------------------
// Pinned full screen toolbar without its background: the icons turn white or black by the brightness of the photo
// under them (Settings: toolbarIconsAdaptive = 'perIcon' each icon by its own spot, 'all' one color for the bar,
// 'off' the colors of the theme). The photo is read from the shown layers (photo, upscaled result, tiles); a layer
// the browser does not let read (other origin) is replaced by the thumbnail of the file.
// ---------------------------------------------------------------------------------------------------------------
const toolbarAdaptiveMode = computed<'off' | 'perIcon' | 'all'>(() => {
  const mode = (config.settings as any).toolbarIconsAdaptive;
  return mode === 'off' || mode === 'all' ? mode : 'perIcon';
});
const toolbarAdaptiveActive = computed(() => isFullScreen.value
  && config.settings.toolbarIconsOnlyPinned !== false
  && config.mediaViewer.fullScreenToolbarPinned === true
  && toolbarAdaptiveMode.value !== 'off');
// Brightness of the photo under an icon -> its color (limits in Settings as grey levels 0-255, compared as relative
// luminance), with a margin of TONE_MARGIN grey levels against flicker at the limits:
//   dark spots keep the colors of the theme (grey icons of a dark theme), lighter spots white icons, light spots
//   black ones, white / very pale spots dark grey ones.
const TONE_MARGIN = 8;
const TONE_READABLE_BELOW = 20;
function greyLuminance(level: number): number {
  return srgbToLinear(Math.max(0, Math.min(255, level)));
}
function toneLimits() {
  const settings = config.settings as any;
  const level = (value: any, fallback: number) => (Number.isFinite(Number(value)) ? Number(value) : fallback);
  const theme = level(settings.toolbarToneThemeBelow, 100);
  const black = level(settings.toolbarToneBlackFrom, 135);
  const darkGrey = level(settings.toolbarToneDarkGreyFrom, 225);
  return {
    themeBelow: greyLuminance(theme), themeKeep: greyLuminance(theme + TONE_MARGIN),
    blackFrom: greyLuminance(black), blackKeep: greyLuminance(black - TONE_MARGIN),
    darkGreyFrom: darkGrey > 255 ? 2 : greyLuminance(darkGrey), darkGreyKeep: darkGrey > 255 ? 2 : greyLuminance(darkGrey - TONE_MARGIN),
  };
}
const toolbarToneStyle = computed<CSSProperties>(() => {
  const value = Math.max(0, Math.min(255, Number((config.settings as any).toolbarToneDarkGreyColor ?? 80) || 0));
  return { '--toolbar-icon-darkgrey': `rgb(${value} ${value} ${value})` } as CSSProperties;
});
let toneCanvas: HTMLCanvasElement | null = null;
const taintedSources = new Set<string>();
let toneFallback: { fileId: number; bitmap: ImageBitmap | null } | null = null;
let toneTimer: ReturnType<typeof setInterval> | null = null;
let toneSignature = '';      // state the colors were computed for
let toneSeen = '';           // state seen by the previous check (the colors change only once it stays the same)
let toneFresh = true;        // another photo: the margin against flicker does not carry the tones of the last one

function srgbToLinear(value: number): number {
  const c = value / 255;
  return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
}
function luminanceOf(r: number, g: number, b: number): number {
  return 0.2126 * srgbToLinear(r) + 0.7152 * srgbToLinear(g) + 0.0722 * srgbToLinear(b);
}
function viewerBackgroundLuminance(): number {
  let el: HTMLElement | null = containerRef.value;
  while (el) {
    const match = getComputedStyle(el).backgroundColor.match(/rgba?\(([\d.]+)[, ]+([\d.]+)[, ]+([\d.]+)(?:[,/ ]+([\d.]+))?/);
    if (match && (match[4] === undefined || Number(match[4]) > 0.5)) return luminanceOf(Number(match[1]), Number(match[2]), Number(match[3]));
    el = el.parentElement;
  }
  return 0;
}
// Average color of a part of an image element (source pixels), or null when it cannot be read.
// Only pixels the page may read: an image of this page (blob:, data:), not one of the app's other origins (preview,
// thumb, original file). Drawing one of those would make the shared canvas unreadable for good.
function readableSource(key: string): boolean {
  if (key.startsWith('blob:') || key.startsWith('data:') || key.startsWith('thumb:')) return true;
  try { return new URL(key, window.location.href).origin === window.location.origin; } catch { return false; }
}
function averageLuminance(source: CanvasImageSource, sx: number, sy: number, sw: number, sh: number, key: string): number | null {
  if (taintedSources.has(key) || !readableSource(key) || sw <= 0 || sh <= 0) return null;
  if (!toneCanvas) { toneCanvas = document.createElement('canvas'); toneCanvas.width = 8; toneCanvas.height = 8; }
  const ctx = toneCanvas.getContext('2d', { willReadFrequently: true });
  if (!ctx) return null;
  try {
    ctx.clearRect(0, 0, 8, 8);
    ctx.drawImage(source, sx, sy, sw, sh, 0, 0, 8, 8);
    const data = ctx.getImageData(0, 0, 8, 8).data;
    let sum = 0, count = 0;
    for (let i = 0; i < data.length; i += 4) {
      if (data[i + 3] < 8) continue;
      sum += luminanceOf(data[i], data[i + 1], data[i + 2]);
      count++;
    }
    return count > 0 ? sum / count : null;
  } catch {
    taintedSources.add(key);   // another origin: the browser does not let the pixels be read
    toneCanvas = null;         // that canvas cannot be read any more: a new one next time
    return null;
  }
}
// The thumbnail of the file, fetched as data and decoded into a bitmap of this page: always readable (an <img> from
// the thumbnail address is not, the browser counts it as another origin).
function fallbackThumbnail(): ImageBitmap | null {
  const fileId = Number((props.file as any)?.id || 0);
  if (fileId <= 0) return null;
  if (toneFallback?.fileId !== fileId) {
    toneFallback?.bitmap?.close();
    const entry: { fileId: number; bitmap: ImageBitmap | null } = { fileId, bitmap: null };
    toneFallback = entry;
    void fetch(getThumbUrl(fileId, false, 512))
      .then((response) => (response.ok ? response.blob() : Promise.reject(new Error(String(response.status)))))
      .then((blob) => createImageBitmap(blob))
      .then((bitmap) => {
        if (toneFallback !== entry) { bitmap.close(); return; }
        entry.bitmap = bitmap;
        toneSignature = '';   // compute again with it
      })
      .catch(() => {});
  }
  return toneFallback?.bitmap ?? null;
}
// The picture of a photo layer the page may not read, fetched from its address as data and decoded here (reduced to
// 1600 px): the same picture as on screen, unlike the thumbnail. Not for very big originals (the thumbnail then).
const layerBitmaps = new Map<string, ImageBitmap | null>();   // src -> bitmap (null: being fetched or failed)
const LAYER_BITMAP_MAX_PIXELS = 40_000_000;
function layerBitmap(img: HTMLImageElement): ImageBitmap | null {
  const src = img.currentSrc || img.src;
  if (!src || img.naturalWidth * img.naturalHeight > LAYER_BITMAP_MAX_PIXELS) return null;
  if (layerBitmaps.has(src)) return layerBitmaps.get(src) || null;
  layerBitmaps.set(src, null);
  while (layerBitmaps.size > 4) {
    const oldest = layerBitmaps.keys().next().value as string;
    layerBitmaps.get(oldest)?.close();
    layerBitmaps.delete(oldest);
  }
  const long = Math.max(img.naturalWidth, img.naturalHeight);
  const ratio = Math.min(1, 1600 / Math.max(1, long));
  // A picture made by the app is big and uncompressed: for this a small copy is enough.
  void fetch(isFullPictureUrl(src) ? withQuery(src, 'tone=1600') : src)
    .then((response) => (response.ok ? response.blob() : Promise.reject(new Error(String(response.status)))))
    .then((blob) => createImageBitmap(blob, ratio < 1
      ? { resizeWidth: Math.max(1, Math.round(img.naturalWidth * ratio)), resizeHeight: Math.max(1, Math.round(img.naturalHeight * ratio)), resizeQuality: 'medium' }
      : {}))
    .then((bitmap) => {
      if (!layerBitmaps.has(src)) { bitmap.close(); return; }
      layerBitmaps.set(src, bitmap);
      toneSignature = '';   // compute again with it
    })
    .catch(() => {});
  return null;
}

// Brightness of the photo under a rectangle of the screen (the rest of the rectangle: the viewer background).
function luminanceUnder(rect: DOMRect, layers: HTMLImageElement[], background: number): number {
  const cx = rect.left + rect.width / 2, cy = rect.top + rect.height / 2;
  const area = Math.max(1, rect.width * rect.height);
  let photoBox: DOMRect | null = null;
  let photoImg: HTMLImageElement | null = null;
  for (let i = layers.length - 1; i >= 0; i--) {
    const img = layers[i];
    const box = img.getBoundingClientRect();
    if (cx < box.left || cx > box.right || cy < box.top || cy > box.bottom) continue;
    if (!photoBox || box.width * box.height > photoBox.width * photoBox.height) { photoBox = box; photoImg = img; }
    const left = Math.max(rect.left, box.left), right = Math.min(rect.right, box.right);
    const top = Math.max(rect.top, box.top), bottom = Math.min(rect.bottom, box.bottom);
    if (right <= left || bottom <= top) continue;
    const kx = img.naturalWidth / box.width, ky = img.naturalHeight / box.height;
    const value = averageLuminance(img, (left - box.left) * kx, (top - box.top) * ky, (right - left) * kx, (bottom - top) * ky, img.currentSrc || img.src);
    if (value === null) continue;   // not readable: the layer below
    const cover = ((right - left) * (bottom - top)) / area;
    return value * cover + background * (1 - cover);
  }
  // No readable layer: the picture of the photo layer fetched as data, else the thumbnail of the file, laid over the
  // box of the photo.
  const fetched = photoImg ? layerBitmap(photoImg) : null;
  const thumb = fetched || (photoBox ? fallbackThumbnail() : null);
  if (thumb && photoBox) {
    const left = Math.max(rect.left, photoBox.left), right = Math.min(rect.right, photoBox.right);
    const top = Math.max(rect.top, photoBox.top), bottom = Math.min(rect.bottom, photoBox.bottom);
    if (right > left && bottom > top) {
      const kx = thumb.width / photoBox.width, ky = thumb.height / photoBox.height;
      const value = averageLuminance(thumb, (left - photoBox.left) * kx, (top - photoBox.top) * ky, (right - left) * kx, (bottom - top) * ky, fetched ? 'thumb:layer' : `thumb:${toneFallback?.fileId}`);
      if (value !== null) {
        const cover = ((right - left) * (bottom - top)) / area;
        return value * cover + background * (1 - cover);
      }
    }
  }
  return background;
}
function toneFor(luminance: number, previous: string | undefined, themeIsDark: boolean): 'theme' | 'light' | 'dark' | 'darkgrey' {
  const limits = toneLimits();
  if (luminance >= limits.darkGreyFrom || (previous === 'darkgrey' && luminance >= limits.darkGreyKeep)) return 'darkgrey';
  if (luminance >= limits.blackFrom || (previous === 'dark' && luminance >= limits.blackKeep)) return 'dark';
  // A light theme has dark icons: on dark spots they would vanish, so white is used there.
  if (themeIsDark && (luminance <= limits.themeBelow || (previous === 'theme' && luminance <= limits.themeKeep))) return 'theme';
  return 'light';
}
// The icon would still be readable in this tone on this spot (contrast of black / white against the spot).
function toneReadable(tone: string, luminance: number): boolean {
  // Black and dark grey: also readable a little below the limit set in Settings (TONE_READABLE_BELOW grey levels), so
  // an icon on a slightly darker spot can keep its neighbours' tone.
  const settings = config.settings as any;
  const level = (value: any, fallback: number) => (Number.isFinite(Number(value)) ? Number(value) : fallback);
  if (tone === 'dark') {                                   // black: contrast >= 3
    return luminance >= 0.10 || luminance >= greyLuminance(level(settings.toolbarToneBlackFrom, 135) - TONE_READABLE_BELOW);
  }
  if (tone === 'darkgrey') {                               // dark grey (its color from Settings): contrast >= 1.75
    const color = Math.max(0, Math.min(255, level(settings.toolbarToneDarkGreyColor, 80)));
    return (luminance + 0.05) / (greyLuminance(color) + 0.05) >= 1.75
      || luminance >= greyLuminance(level(settings.toolbarToneDarkGreyFrom, 225) - TONE_READABLE_BELOW);
  }
  if (tone === 'light') return luminance <= 0.37;          // white: contrast >= 2.5
  return luminance <= toneLimits().themeKeep + 0.03;       // grey of the theme
}
// An icon whose tone differs from most of its neighbours (two on each side, selected icons with their accent color
// left out) takes the neighbours' tone when that tone is still readable on its spot and its own spot is not clearly
// light or dark: a small change of the photo should not make single icons jump out of the row. Decided from the
// first tones of all icons at once, so two icons at a border cannot swap.
function toneIsClear(tone: string, luminance: number): boolean {
  if (tone === 'dark' || tone === 'darkgrey') return luminance >= 0.45;    // clearly light spot (e.g. white): stays
  if (tone === 'light') return luminance <= 0.06;   // clearly dark spot: stays white
  return luminance <= 0.06;
}
function smoothTones(tones: string[], values: number[], skip: boolean[]) {
  const order = tones.map((_, i) => i).filter((i) => !skip[i]);
  const first = [...tones];
  order.forEach((index, at) => {
    const near = [order[at - 2], order[at - 1], order[at + 1], order[at + 2]].filter((i) => i !== undefined);
    const counts = new Map<string, number>();
    near.forEach((i) => counts.set(first[i], (counts.get(first[i]) || 0) + 1));
    let major = '', majorCount = 0, tie = false;
    counts.forEach((count, tone) => {
      if (count > majorCount) { major = tone; majorCount = count; tie = false; }
      else if (count === majorCount) tie = true;
    });
    if (!major || tie || major === first[index] || majorCount * 2 <= near.length) return;   // a clear majority only
    if (toneReadable(major, values[index]) && !toneIsClear(first[index], values[index])) tones[index] = major;
  });
}
// The theme has light icons (a dark theme)?
function themeIconsAreLight(): boolean {
  const button = toolbarRef.value?.querySelector<HTMLElement>('.btn');
  if (!button) return true;
  const saved = button.dataset.tone;
  delete button.dataset.tone;   // the color of the theme, not of the tone
  const match = getComputedStyle(button).color.match(/rgba?\(([\d.]+)[, ]+([\d.]+)[, ]+([\d.]+)/);
  if (saved) button.dataset.tone = saved;
  return match ? luminanceOf(Number(match[1]), Number(match[2]), Number(match[3])) > 0.3 : true;
}
function clearToolbarTones() {
  toolbarRef.value?.querySelectorAll<HTMLElement>('[data-tone]').forEach((el) => { delete el.dataset.tone; });
  toneSignature = '';
}
function updateToolbarTones() {
  const toolbar = toolbarRef.value;
  if (!toolbar || !toolbarAdaptiveActive.value) return;
  const layers = Array.from(containerRef.value?.querySelectorAll<HTMLImageElement>('.slide-wrapper img') || [])
    .filter((img) => img.complete && img.naturalWidth > 0 && img.getBoundingClientRect().width > 0 && getComputedStyle(img).opacity !== '0');
  const buttons = Array.from(toolbar.querySelectorAll<HTMLElement>('.btn'));
  // The check runs a few times a second and only reads the positions; the colors are computed when something changed
  // and then stayed still for one check (not while the photo is being moved or zoomed).
  const signature = [toolbarAdaptiveMode.value, ...layers.map((img) => {
    const box = img.getBoundingClientRect();
    return `${img.currentSrc || img.src}@${Math.round(box.left)},${Math.round(box.top)},${Math.round(box.width)}`;
  }), ...buttons.map((b) => Math.round(b.getBoundingClientRect().left))].join('|');
  // Buttons drawn anew (another photo, a changed group of icons) have no tone yet: compute again.
  if (buttons.some((button) => !button.dataset.tone)) toneSignature = '';
  if (signature !== toneSeen) {
    toneSeen = signature;   // still moving
    return;
  }
  if (signature === toneSignature) return;
  toneSignature = signature;
  const background = viewerBackgroundLuminance();
  const themeIsDark = themeIconsAreLight();
  const values = buttons.map((button) => luminanceUnder(button.getBoundingClientRect(), layers, background));
  if (toolbarAdaptiveMode.value === 'all') {
    const average = values.length ? values.reduce((a, b) => a + b, 0) / values.length : background;
    const tone = toneFor(average, toneFresh ? undefined : buttons.find((b) => b.dataset.tone)?.dataset.tone, themeIsDark);
    buttons.forEach((button) => { button.dataset.tone = tone; });
  } else {
    // Each icon by the brightness under it blended with its neighbours' (two on each side; selected icons with the
    // accent color left out), unless that tone would not be readable on its own spot: nearly equal spots get one tone.
    const skip = buttons.map((button) => button.classList.contains('bg-base-100/30'));
    const order = buttons.map((_, i) => i).filter((i) => !skip[i]);
    const blended = values.map((value, index) => {
      const at = order.indexOf(index);
      if (at < 0) return value;
      let sum = value, weight = 1;
      [[-1, 0.6], [1, 0.6], [-2, 0.3], [2, 0.3]].forEach(([offset, w]) => {
        const other = order[at + offset];
        if (other !== undefined) { sum += values[other] * w; weight += w; }
      });
      return sum / weight;
    });
    const tones: string[] = buttons.map((button, index) => {
      const previous = toneFresh ? undefined : button.dataset.tone;
      const tone = toneFor(blended[index], previous, themeIsDark);
      return toneReadable(tone, values[index]) ? tone : toneFor(values[index], previous, themeIsDark);
    });
    smoothTones(tones, values, skip);
    buttons.forEach((button, index) => { button.dataset.tone = tones[index]; });
  }
  toneFresh = false;
}
// (the watchers are below isFullScreen, which they read)
const buttonsWidth = ref(0);
const rawControlsWidth = ref(0);
const rawControlsHovered = ref(false);
let observedRawControls: HTMLElement | null = null;
const rawToolbarNeedsTop = computed(() => rawControlsWidth.value > 0
  && containerWidth.value < buttonsWidth.value + 2 * rawControlsWidth.value + 48);

function measureRawControls() {
  const controls = containerRef.value?.querySelector<HTMLElement>('[data-raw-preview-controls]') || null;
  if (controls !== observedRawControls) {
    if (observedRawControls) resizeObserver?.unobserve(observedRawControls);
    observedRawControls = controls;
    if (controls) resizeObserver?.observe(controls);
  }
  rawControlsWidth.value = controls?.offsetWidth || 0;
  if (!rawControlsWidth.value) rawControlsHovered.value = false;
}

onUpdated(measureRawControls);

function handleRawControlsHover(e: MouseEvent) {
  rawControlsHovered.value = !!(e.target as Element)?.closest('[data-raw-preview-controls]');
  if (rawControlsHovered.value) handleMouseLeave();
}
const filenameMaxWidth = computed(() => {
  if (containerWidth.value > 0 && buttonsWidth.value > 0) {
    const val = (containerWidth.value / 2) - (buttonsWidth.value / 2) - 100;
    return Math.max(0, val);
  }
  return 200; // Fallback
});
const showExtraIcons = computed(() => containerWidth.value > 600);
// Window control state (Windows + ImageViewer mode)
const showDesktopWindowControls = isWin || isLinux;
// Preview owns its fullscreen session; the standalone viewer delegates to its window.
const previewFullScreen = ref(false);
const isFullScreen = computed(() => props.isFullScreen || previewFullScreen.value);
let fullscreenBusy = false;
let previewDisposed = false;
let windowWasFullScreen = false;
let windowWasMaximized = false;
let unlistenPreviewResize: (() => void) | undefined;
function stopPreviewResizeListener() {
  unlistenPreviewResize?.();
  unlistenPreviewResize = undefined;
}

async function restorePreviewWindow() {
  const appWindow = getCurrentWindow();
  if (!windowWasFullScreen) {
    if (await appWindow.isFullscreen()) await appWindow.setFullscreen(false);
    if (isWin && windowWasMaximized) {
      await new Promise(resolve => setTimeout(resolve, 80));
      await appWindow.maximize();
    }
  }
  await recoverPreviewWindowFocus();
}

async function exitPreviewFullScreen() {
  return runPreviewWindowOperation(async (cancelFocusRecovery) => {
    if (!previewFullScreen.value) return;
    cancelFocusRecovery();
    fullscreenBusy = true;
    try {
      await restorePreviewWindow();
      previewFullScreen.value = false;
      // Closing a preview restores the window without forgetting its viewing mode.
      if (!previewDisposed) config.mediaViewer.isFullScreen = false;
      stopPreviewResizeListener();
    } catch (error) {
      console.error('Failed to exit preview fullscreen', error);
    } finally {
      fullscreenBusy = false;
    }
  });
}

async function toggleFullScreen() {
  if (props.mode === 2) {
    emit('toggle-full-screen');
    return;
  }
  if (fullscreenBusy) return;
  if (previewFullScreen.value) return exitPreviewFullScreen();
  fullscreenBusy = true;
  return runPreviewWindowOperation(async (cancelFocusRecovery) => {
    if (previewDisposed) { fullscreenBusy = false; return; }
    cancelFocusRecovery();
    stopPreviewResizeListener();
    const appWindow = getCurrentWindow();
    let capturedWindowState = false;
    try {
      windowWasFullScreen = await appWindow.isFullscreen();
      windowWasMaximized = await appWindow.isMaximized();
      capturedWindowState = true;
      if (!windowWasFullScreen) {
        if (isWin && windowWasMaximized) {
          await appWindow.unmaximize();
          await new Promise(resolve => setTimeout(resolve, 80));
        }
        await appWindow.setFullscreen(true);
      }
      if (previewDisposed) {
        await restorePreviewWindow();
        return;
      }
      previewFullScreen.value = true;
      unlistenPreviewResize = await appWindow.onResized(async () => {
        if (!fullscreenBusy && previewFullScreen.value && !(await appWindow.isFullscreen())) {
          void exitPreviewFullScreen();
        }
      });
      if (previewDisposed) {
        unlistenPreviewResize?.();
        await restorePreviewWindow();
      } else {
        config.mediaViewer.isFullScreen = true;
      }
    } catch (error) {
      console.error('Failed to enter preview fullscreen', error);
      unlistenPreviewResize?.();
      if (capturedWindowState) {
        await restorePreviewWindow().catch(error => console.error('Failed to restore preview window', error));
      }
      previewFullScreen.value = false;
    } finally {
      fullscreenBusy = false;
    }
  });
}

const desktopAppWindow = showDesktopWindowControls ? getCurrentWindow() : null;
const isMaximized = ref(false);

const minimizeWindow = () => desktopAppWindow?.minimize();
const toggleMaximizeWindow = () => {
  desktopAppWindow?.isMaximized().then((maximized) => {
    if (maximized) {
      isMaximized.value = false;
      desktopAppWindow?.unmaximize();
    } else {
      isMaximized.value = true;
      desktopAppWindow?.maximize();
    }
  });
};
const closeWindow = () => desktopAppWindow?.close();
const shortcutPlatform: ShortcutPlatform = isMac ? 'mac' : (isLinux ? 'linux' : 'windows');
const shortcut = (actionId: ShortcutActionId) => getShortcutLabel(actionId, shortcutPlatform);
const ratingShortcutLabel = computed(() => {
  const first = shortcut('meta.rating.clear');
  const last = shortcut('meta.rating.five');
  return first && last ? `${first}-${last}` : '';
});
const effectiveSlideShowIntervalIndex = computed(() => {
  return props.slideShowIntervalIndex ?? config.settings.slideShowInterval;
});
const currentSlideShowIntervalLabel = computed(() => `${getSlideShowInterval(effectiveSlideShowIntervalIndex.value)}s`);
const slideShowTransitionMode = computed(() => Number(config.settings.slideShowTransition ?? 0));
const viewBackgroundColors = ['transparent', '#000000', '#333333', '#808080', '#d3d3d3', '#ffffff'];
const viewBackgroundSwatches: CSSProperties[] = [
  { background: 'linear-gradient(135deg, var(--color-base-100) 0 50%, var(--color-base-300) 50% 100%)' },
  ...viewBackgroundColors.slice(1).map(backgroundColor => ({ backgroundColor })),
];
const viewBackgroundStyle = computed(() => {
  const backgroundColor = viewBackgroundColors[Number(config.settings.viewBackground ?? 0)] ?? viewBackgroundColors[0];
  return isFullScreen.value && backgroundColor === 'transparent'
    ? undefined
    : { backgroundColor };
});
const viewBackgroundMenuItems = computed(() => {
  const labels = localeMsg.value.settings.image_view.view_background_options || [];
  const selectedBackground = Number(config.settings.viewBackground ?? 0);
  return [
    {
      label: localeMsg.value.settings.shortcuts.actions.cycle_background,
      icon: IconPalette,
      shortcut: shortcut('view.cycleBackground'),
      action: cycleViewBackground,
    },
    { label: '-', action: null },
    ...VIEW_BACKGROUND_SHORTCUTS.map(({ actionId, value }) => ({
    label: labels[value],
    swatch: viewBackgroundSwatches[value],
    selected: selectedBackground === value,
    shortcut: shortcut(actionId),
    action: () => emit('view-background-change', value),
    })),
  ];
});
// const ratingButtonTooltip = computed(() => {
//   const rating = Number(props.file?.rating || 0);
//   return rating > 0 ? `${localeMsg.value.rating.title}: ${rating}` : localeMsg.value.rating.title;
// });
const ratingMenuItems = computed(() => {
  const rating = Number(props.file?.rating || 0);
  return [
    {
      label: localeMsg.value.rating.clear_rating,
      icon: IconStar,
      shortcut: shortcut('meta.rating.clear'),
      action: () => emit('item-action', { action: 'rating-0', index: props.fileIndex }),
    },
    { label: '-', action: null },
    {
      label: localeMsg.value.rating.five_stars,
      icon: rating === 5 ? IconStarFilled : IconStar,
      shortcut: shortcut('meta.rating.five'),
      action: () => emit('item-action', { action: 'rating-5', index: props.fileIndex }),
    },
    {
      label: localeMsg.value.rating.four_stars,
      icon: rating === 4 ? IconStarFilled : IconStar,
      shortcut: shortcut('meta.rating.four'),
      action: () => emit('item-action', { action: 'rating-4', index: props.fileIndex }),
    },
    {
      label: localeMsg.value.rating.three_stars,
      icon: rating === 3 ? IconStarFilled : IconStar,
      shortcut: shortcut('meta.rating.three'),
      action: () => emit('item-action', { action: 'rating-3', index: props.fileIndex }),
    },
    {
      label: localeMsg.value.rating.two_stars,
      icon: rating === 2 ? IconStarFilled : IconStar,
      shortcut: shortcut('meta.rating.two'),
      action: () => emit('item-action', { action: 'rating-2', index: props.fileIndex }),
    },
    {
      label: localeMsg.value.rating.one_star,
      icon: rating === 1 ? IconStarFilled : IconStar,
      shortcut: shortcut('meta.rating.one'),
      action: () => emit('item-action', { action: 'rating-1', index: props.fileIndex }),
    },
  ];
});

const slideShowIntervalOptions = [1, 3, 5, 10, 15, 30];
const slideShowIntervalMenuItems = computed(() => {
  const currentInterval = getSlideShowInterval(effectiveSlideShowIntervalIndex.value);
  return slideShowIntervalOptions.map((seconds, index) => ({
    label: `${seconds}s`,
    icon: currentInterval === seconds ? IconDot : null,
    action: () => {
      if (props.slideShowIntervalIndex !== null) {
        emit('update:slideShowIntervalIndex', index);
      } else {
        config.settings.slideShowInterval = index;
      }
    },
  }));
});

type StatusBadge = {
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
};

const quickViewStatusBadges = computed<StatusBadge[]>(() => {
  const badges: StatusBadge[] = [];
  const metaIcons: StatusBadge['icons'] = [];
  const rating = Number(props.file?.rating || 0);
  const cullingFlag = Number(props.file?.culling_flag ?? props.file?.cullingFlag ?? 0);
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
  const hasFavorite = Boolean(props.file?.is_favorite);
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
  if (props.file?.has_tags) metaIcons.push({ icon: IconTag });
  if (props.file?.has_collections) metaIcons.push({ icon: IconCollection });
  if (props.file?.comments?.length > 0) metaIcons.push({ icon: IconComment });
  if (metaIcons.length > 0) {
    badges.push({
      key: 'meta',
      icons: metaIcons,
    });
  }
  if (isOriginalUnavailable(props.file)) {
    badges.push({ key: 'unavailable', icon: IconExclamation, iconClass: 'text-warning/70' });
  }

  return badges;
});

const statusFeedbackVisible = ref(false);
const unfavoriteFeedback = ref(false);
let statusFeedbackTimer: ReturnType<typeof setTimeout> | undefined;
function sameStatusBadges(badges: StatusBadge[], previous: StatusBadge[]) {
  return badges.length === previous.length && badges.every((badge, index) => {
    const other = previous[index];
    return badge.key === other.key && badge.icon === other.icon && badge.label === other.label
      && badge.iconClass === other.iconClass && badge.trailingIcon === other.trailingIcon
      && badge.trailingIconClass === other.trailingIconClass
      && badge.icons?.length === other.icons?.length
      && (badge.icons || []).every((entry, i) => entry.icon === other.icons![i].icon);
  });
}
function clearStatusFeedback() {
  clearTimeout(statusFeedbackTimer);
  statusFeedbackVisible.value = false;
  unfavoriteFeedback.value = false;
}
watch(
  [quickViewStatusBadges, () => props.file?.id, () => libConfig._libraryId, isFullScreen],
  ([badges, fileId, libraryId, fullscreen], [previousBadges, previousId, previousLibrary, wasFullscreen]) => {
    if (!fullscreen || !wasFullscreen || fileId !== previousId || libraryId !== previousLibrary) {
      clearStatusFeedback();
      return;
    }
    if (sameStatusBadges(badges, previousBadges)) return;
    clearStatusFeedback();
    statusFeedbackVisible.value = true;
    unfavoriteFeedback.value = previousBadges.some(badge => badge.key === 'favorite')
      && !badges.some(badge => badge.key === 'favorite');
    statusFeedbackTimer = setTimeout(clearStatusFeedback, 1200);
  },
);

const fullScreenToolbarVisible = computed(() =>
  props.forceToolbarVisible || (props.showToolbar && (config.mediaViewer.fullScreenToolbarPinned === true || isHoverTop.value || hasOpenMenu.value)),
);
// Full screen: the status badges (rating / favourite / culling) only flash briefly after a change and are
// hidden while the top toolbar is shown or pinned, because there they would cover the info tooltip.
const showStatusBadges = computed(() => isFullScreen.value
  ? statusFeedbackVisible.value && !fullScreenToolbarVisible.value
  : props.mode === 0 || props.mode === 2,
);

const showWindowControlsBar = computed(() => {
  return props.showToolbar && !(showDesktopWindowControls && props.mode === 2 && props.isFullScreen);
});
let resizeObserver: ResizeObserver | null = null;

// A click on the photo that merely closes an open menu (e.g. the upscale models) must not also act on the photo (step
// zoom, drag, loupe): the menu closes on mousedown, so swallow that press and the mouseup/click that follow it.
const swallowMenuClosingClick = (event: MouseEvent) => {
  if (event.button !== 0 || !hasOpenMenu.value) return;
  const target = event.target as Node | null;
  if (!target || !mediaAreaRef.value?.contains(target)) return;
  event.stopPropagation();
  const eat = (e: Event) => e.stopPropagation();
  const done = () => {
    document.removeEventListener('mouseup', eat, true);
    document.removeEventListener('click', done, true);
    clearTimeout(timer);
  };
  const timer = setTimeout(done, 800);
  document.addEventListener('mouseup', eat, true);
  document.addEventListener('click', (e) => { e.stopPropagation(); done(); }, { capture: true, once: true });
};

onMounted(() => {
  document.addEventListener('mousedown', swallowMenuClosingClick, true);
  resizeObserver = new ResizeObserver((entries) => {
    measureRawControls();
    for (const entry of entries) {
      if (entry.target === containerRef.value) {
        containerWidth.value = entry.contentRect.width;
      } else if (entry.target === buttonsRef.value) {
        buttonsWidth.value = entry.contentRect.width;
      }
    }
  });

  if (containerRef.value) {
    resizeObserver.observe(containerRef.value);
  }
  if (buttonsRef.value) {
    resizeObserver.observe(buttonsRef.value);
  }
  // Restore on opening Quick Preview. Merely mounting the embedded filmstrip
  // pane (including at app startup) must not take over the main window.
  if (props.mode === 0 && config.mediaViewer.isFullScreen) {
    void toggleFullScreen();
  }
});

watch(toolbarAdaptiveActive, (active) => {
  if (toneTimer) { clearInterval(toneTimer); toneTimer = null; }
  clearToolbarTones();
  if (active) {
    toneSignature = '';
    toneSeen = '';
    toneTimer = setInterval(updateToolbarTones, 200);
    void nextTick(() => { updateToolbarTones(); updateToolbarTones(); });   // the first state counts as still
  }
}, { immediate: true });
watch(toolbarAdaptiveMode, () => { toneSignature = ''; });
watch(() => (props.file as any)?.id, () => { toneFresh = true; toneSignature = ''; });
watch(() => [config.settings.toolbarToneThemeBelow, config.settings.toolbarToneBlackFrom, config.settings.toolbarToneDarkGreyFrom], () => { toneSignature = ''; });

onBeforeUnmount(() => {
  if (toneTimer) { clearInterval(toneTimer); toneTimer = null; }
  document.removeEventListener('mousedown', swallowMenuClosingClick, true);
  clearStatusFeedback();
  previewDisposed = true;
  stopPreviewResizeListener();
  void exitPreviewFullScreen();
  if (resizeObserver) {
    resizeObserver.disconnect();
  }
});

function toggleToolbarPin() {
  if (config.mediaViewer.isPinned) {
    toolbarPosition.value = config.mediaViewer.pinnedPosition === 'bottom' ? 'bottom' : 'top';
  } else {
    config.mediaViewer.pinnedPosition = toolbarPosition.value;
  }
  config.mediaViewer.isPinned = !config.mediaViewer.isPinned;
}

function handleMouseMove(e: MouseEvent) {
  handleRawControlsHover(e);
  if (rawControlsHovered.value) return;
  if (!containerRef.value) return;

  const containerRect = containerRef.value.getBoundingClientRect();
  if (containerRect.width <= 0 || containerRect.height <= 0) return;
  const containerY = e.clientY - containerRect.top;
  const containerHeight = containerRect.height;
  if (!config.mediaViewer.isPinned) {
    toolbarPosition.value = containerY < containerHeight * 0.5 ? 'top' : 'bottom';
  }

  if (!mediaAreaRef.value) {
    isHoverTop.value = containerY < 60;
    isHoverBottom.value = containerY > containerHeight - 60;
    return;
  }

  // Prev/next hover logic: based on actual media display area (accounts for panels/toolbar layout).
  const mediaRect = mediaAreaRef.value.getBoundingClientRect();
  if (mediaRect.width <= 0 || mediaRect.height <= 0) {
    isHoverLeft.value = false;
    isHoverRight.value = false;
    isHoverTop.value = containerY < 60;
    isHoverBottom.value = containerY > containerHeight - 60;
    return;
  }

  const mediaX = e.clientX - mediaRect.left;
  const mediaY = e.clientY - mediaRect.top;
  const withinMediaY = mediaY >= 0 && mediaY <= mediaRect.height;
  isHoverLeft.value = withinMediaY && mediaX >= 0 && mediaX < mediaRect.width * 0.1;
  isHoverRight.value = withinMediaY && mediaX <= mediaRect.width && mediaX > mediaRect.width * 0.9;
  const isHoveringNavigation = isHoverLeft.value || isHoverRight.value;
  isHoverTop.value = !isHoveringNavigation && containerY < 60;
  isHoverBottom.value = !isHoveringNavigation && containerY > containerHeight - 60;
}

function handleMouseLeave(e?: MouseEvent) {
  isHoverLeft.value = false;
  isHoverRight.value = false;
  isHoverBottom.value = false;
  // The pointer reached the very top edge of the screen / window (the last pixel row, a window border or a
  // title bar above the viewer already counts as leaving): keep the top toolbar shown instead of hiding it.
  const rect = containerRef.value?.getBoundingClientRect();
  const leftThroughTop = !!e && !!rect && e.clientY <= rect.top + 4;
  if (!leftThroughTop) isHoverTop.value = false;
}

// Right click on a photo with at least one saved upscaled result opens the Upscale menu (the list of the models) at
// the cursor; Shift + right click (and a photo without results) keeps the usual menu.
async function handleContextMenu(e: MouseEvent) {
  const x = e.clientX, y = e.clientY;
  if (!e.shiftKey) {
    const info = await mediaRef.value?.getUpscaleMenu?.();
    if (info && (info.models.some((m: any) => m.saved) || info.custom?.length > 0)) {
      showUpscaleMenu(info, { x, y });
      return;
    }
  }
  if (contextMenuRef.value) {
    contextMenuRef.value.open(x, y);
  }
}

function handleBackgroundContextMenu(e: MouseEvent) {
  const target = e.target as HTMLElement;
  if (target.closest('button')) return;
  backgroundContextMenuRef.value?.open(e.clientX, e.clientY);
}

function cycleViewBackground() {
  config.cycleViewBackground();
  emit('view-background-change', config.settings.viewBackground);
}

const computedToolbarClass = computed(() => {
  const base = toolbarClassFor();
  return loupeActive.value && config.settings.toolbarHideOnLoupe !== false ? `${base} opacity-0! pointer-events-none` : base;
});
function toolbarClassFor(): string {
  const commonClasses = 'absolute z-80 h-10 flex flex-row items-center justify-center select-none';

  if (isFullScreen.value) {
    // Pinned (Settings: toolbarIconsOnlyPinned): only the icons while the cursor is elsewhere, the background comes
    // back under the cursor (and while one of its menus is open).
    const iconsOnly = config.settings.toolbarIconsOnlyPinned !== false && config.mediaViewer.fullScreenToolbarPinned === true && !hasOpenMenu.value;
    const extras = [
      'toolbar-icons-only',
      config.settings.toolbarIconsShadow === true ? 'toolbar-icons-outline' : '',
      toolbarAdaptiveMode.value !== 'off' ? 'toolbar-icons-adaptive' : '',
      config.settings.toolbarSelectedNoBackground !== false ? 'toolbar-selected-plain' : '',
    ].filter(Boolean).join(' ');
    const background = iconsOnly ? `bg-transparent ${extras}` : 'bg-base-100/30';
    const floatingClasses = `left-1/2 top-4 -translate-x-1/2 px-2 rounded-box ${background} hover:bg-base-100/70 transition-[opacity,transform,background-color] duration-300 ease-in-out`;
    return `${commonClasses} ${floatingClasses} ${fullScreenToolbarVisible.value ? 'opacity-100' : 'opacity-0'}`;
  }

  const isPinned = props.mode === 2 ? true : config.mediaViewer.isPinned;

  if (isPinned) {
    // Keep the edge where the floating toolbar was pinned.
    if (props.mode !== 2 && config.mediaViewer.pinnedPosition === 'bottom') {
      return `${commonClasses} relative bottom-0 left-0 w-full order-last`;
    }
    return `${commonClasses} relative top-0 left-0 w-full`;
  } else {
    // Floating Hover Bar
    const floatingClasses = 'left-1/2 -translate-x-1/2 px-2 rounded-box bg-base-100/30 hover:bg-base-100/70 transition-[opacity,transform] duration-300 ease-in-out';
    
    if (toolbarPosition.value === 'bottom' && !rawToolbarNeedsTop.value) {
       if (rawControlsHovered.value && !hasOpenMenu.value) {
         return `${commonClasses} ${floatingClasses} bottom-4 invisible opacity-0 pointer-events-none`;
       }
       if (isHoverBottom.value || hasOpenMenu.value) {
          if (props.file.file_type === 2) {
            return `${commonClasses} ${floatingClasses} bottom-8 opacity-100`;
          } else {
            return `${commonClasses} ${floatingClasses} bottom-4 opacity-100`;
          }
       } else {
          if (props.file.file_type === 2) {
            return `${commonClasses} ${floatingClasses} bottom-8 opacity-0`;
          } else {
            return `${commonClasses} ${floatingClasses} bottom-4 opacity-0`;
          }
       }
    } else {
       if (isHoverTop.value || (rawToolbarNeedsTop.value && isHoverBottom.value) || hasOpenMenu.value) {
          return `${commonClasses} ${floatingClasses} top-4 opacity-100`;
       } else {
          return `${commonClasses} ${floatingClasses} top-4 opacity-0`;
       }
    }
  }
}

const handleMenuOpenChange = (isOpen: boolean) => {
  hasOpenMenu.value = isOpen;
};

// Expose methods for parent component (ImageViewer)
const zoomIn = () => mediaRef.value?.zoomIn();
const zoomOut = () => mediaRef.value?.zoomOut();
const zoomActual = () => mediaRef.value?.zoomActual();
const zoomFitWidth = () => mediaRef.value?.zoomFitWidth?.();
const zoomFitScreen = () => mediaRef.value?.zoomFitScreen?.();
const zoomActualSize = () => mediaRef.value?.zoomActualSize?.();
const rotateView = (delta = 90) => mediaRef.value?.rotateView(delta);
const togglePlay = () => mediaRef.value?.togglePlay?.();
const getViewportState = () => mediaRef.value?.getViewportState?.();
const applyViewportState = (viewport: any, silent = false) => mediaRef.value?.applyViewportState?.(viewport, silent);
const getPanAxes = (): { x: boolean; y: boolean } => mediaRef.value?.getPanAxes?.() ?? { x: false, y: false };
const panBy = (dx: number, dy: number, instant = true): boolean => !!mediaRef.value?.panBy?.(dx, dy, instant);
const endKeyboardPan = () => mediaRef.value?.endKeyboardPan?.();
const saveViewport = () => mediaRef.value?.saveViewport?.();
const clearSavedViewport = () => mediaRef.value?.clearSavedViewport?.();
const toggleSavedViewport = () => mediaRef.value?.toggleSavedViewport?.();
const toggleViewportLock = () => mediaRef.value?.toggleViewportLock?.();
const toggleUpscale = () => mediaRef.value?.toggleUpscale?.();
const cycleUpscale = (direction: 1 | -1) => mediaRef.value?.cycleUpscale?.(direction);

// The navigator button: a menu with the display modes of the navigator (the same as in Settings > Viewer).
const navigatorContextMenuRef = ref<any>(null);
const navigatorMenuItems = ref<any[]>([]);
const navigatorModeLabels = computed<string[]>(() => {
  const all = messages.value as any;
  const own: string[] = all?.[locale.value]?.settings?.image_view?.navigator_view_options ?? [];
  const english: string[] = all?.en?.settings?.image_view?.navigator_view_options ?? [];
  return Array.from({ length: Math.max(own.length, english.length) }, (_, i) => own[i] ?? english[i]);
});
const navigatorModeLabel = (mode: number) => navigatorModeLabels.value[mode] ?? String(mode);
const setNavigatorMode = (mode: number) => {
  config.setNavigatorViewMode(mode);
  void tauriEmit('settings-navigatorViewMode-changed', mode).catch(() => {});   // the other windows
};
const openNavigatorMenu = () => {
  const current = Number(config.settings.navigatorViewMode ?? 0);
  navigatorMenuItems.value = navigatorModeLabels.value.map((label, mode) => ({
    label,
    icon: current === mode ? IconDot : null,
    action: () => setNavigatorMode(mode),
  }));
  const box = (document.querySelector('[data-navigator-button]') as HTMLElement | null)?.getBoundingClientRect();
  void nextTick(() => navigatorContextMenuRef.value?.open(box ? box.left : 80, box ? box.bottom + 4 : 60));
};

// The upscale button: a click (or a right click) opens the menu of the better models, where a saved result can also
// be deleted (the X). Without a better model the click switches between the original and the upscaled photo.
const upscaleContextMenuRef = ref<any>(null);
const upscaleMenuItems = ref<any[]>([]);

const buildUpscaleMenuItems = (info: any) => {
  const items: any[] = info.models.map((model: any) => ({
    label: model.saved ? `${model.label} (${t('image_viewer.upscale_model_saved')})` : model.label,
    icon: info.shown === model.id ? IconDot : null,
    action: () => mediaRef.value?.selectUpscaleModel?.(model.id),
    ...(model.saved ? { remove: () => mediaRef.value?.deleteUpscaleResult?.(model.id), removeTitle: t('image_viewer.upscale_delete_result') } : {}),
  }));
  for (const custom of info.custom ?? []) {
    items.push({
      label: custom.label,
      icon: info.shown === `custom:${custom.id}` ? IconDot : null,
      action: () => mediaRef.value?.selectUpscaleCustom?.(custom.id),
      remove: () => mediaRef.value?.deleteUpscaleCustom?.(custom.id),
      removeTitle: t('image_viewer.upscale_delete_result'),
    });
  }
  items.push({ label: t('image_viewer.upscale_add_custom'), icon: null, action: () => void pickUpscaleCustom() });
  if (props.file?.file_path && isUpscaleStudioPath(String(props.file.file_path))) {
    const path = String(props.file.file_path);
    items.push({ label: t('image_viewer.upscale_studio'), icon: null, action: () => void openUpscaleStudio(path) });
  }
  if (info.active || info.pending) {
    items.push({ label: t('image_viewer.upscale_show_original'), icon: !info.active ? IconDot : null, action: () => mediaRef.value?.showUpscaleOriginal?.() });
  }
  return items;
};

// Adds pictures made outside of Lap (for example by supir_test.py) to the results of the photo.
const pickUpscaleCustom = async () => {
  try {
    const selected = await openFileDialog({
      title: t('image_viewer.upscale_add_custom_title'),
      multiple: true,
      directory: false,
      filters: [{ name: t('image_viewer.upscale_custom_pictures'), extensions: ['png', 'jpg', 'jpeg', 'webp', 'bmp', 'tif', 'tiff'] }],
    });
    if (!selected || (Array.isArray(selected) && !selected.length)) return;
    await mediaRef.value?.addUpscaleCustom?.(Array.isArray(selected) ? selected : [selected]);
  } catch (error) {
    showMessage(String(error), true);
  }
};

const showUpscaleMenu = (info: any, at?: { x: number; y: number }) => {
  upscaleMenuItems.value = buildUpscaleMenuItems(info);
  const box = at ? null : (document.querySelector('[data-upscale-button]') as HTMLElement | null)?.getBoundingClientRect();
  const x = at ? at.x : box ? box.left : 80;
  const y = at ? at.y : box ? box.bottom + 4 : 60;
  void nextTick(() => upscaleContextMenuRef.value?.open(x, y));
};

const onUpscaleButton = async () => {
  const info = await mediaRef.value?.getUpscaleMenu?.();
  if (info && (info.models.length > 0 || info.custom?.length > 0)) {
    showUpscaleMenu(info);
    return;
  }
  toggleUpscale();
};

const openUpscaleMenu = async () => {
  const info = await mediaRef.value?.getUpscaleMenu?.();
  if (info && (info.models.length > 0 || info.custom?.length > 0)) showUpscaleMenu(info);
};
const typeZoomDigit = (digit: string) => mediaRef.value?.typeZoomDigit?.(digit);
const getZoomPercent = () => mediaRef.value?.getZoomPercent?.() ?? 0;
const setZoomPercent = (percent: number) => mediaRef.value?.setZoomPercent?.(percent) ?? false;
const toggleZoomLock = () => mediaRef.value?.toggleZoomLock?.();
const getCurrentImageSrc = () => mediaRef.value?.getCurrentImageSrc?.() || '';
const clearPreloadCache = (filePath?: string) => mediaRef.value?.clearPreloadCache?.(filePath);
const showMessage = (message: string, isWarning: boolean = false) => {
  if (isWarning) {
    toast.warning(message, { placement: 'bottom-right' });
    return;
  }
  toast.info(message, { placement: 'bottom-right' });
};

const triggerPrev = () => {
  if (props.hasPrevious) {
    emit('prev');
  } else {
    showMessage((localeMsg.value as any).tooltip.image_viewer.first_image);
  }
}

const triggerNext = () => {
  if (props.hasNext) {
    emit('next');
  } else {
    showMessage((localeMsg.value as any).tooltip.image_viewer.last_image);
  }
}

const handleToggleSlideShow = () => {
  if (!props.isSlideShow) {
    emit('update:isZoomFit', true);
  }
  emit('toggle-slide-show');
}

const handleZoomIn = () => {
  if (props.toolbarOnly || !mediaRef.value) {
    emit('item-action', { action: 'zoom-in', index: props.fileIndex });
    return;
  }
  zoomIn();
};

const handleZoomOut = () => {
  if (props.toolbarOnly || !mediaRef.value) {
    emit('item-action', { action: 'zoom-out', index: props.fileIndex });
    return;
  }
  zoomOut();
};

const handleOverlayClick = () =>{
  if(props.mode === 0){
    emit('close')
  }
}

let overlayPointer: { id: number; x: number; y: number } | null = null;

const resetOverlayPointer = () => {
  overlayPointer = null;
};

const isOverlayBackdropTarget = (event: PointerEvent) => {
  const target = event.target;
  const currentTarget = event.currentTarget;

  if (!(currentTarget instanceof HTMLElement)) return false;
  if (!(target instanceof Element)) return false;
  if (target === currentTarget) return true;

  if (target.closest(
    'img, video, button, a, input, select, textarea, label, [role="button"], [data-raw-preview-controls], [data-image-navigator], [data-video-play-overlay], .vjs-tech, .vjs-control-bar, .vjs-control, .vjs-big-play-button, .vjs-menu'
  )) {
    return false;
  }

  return currentTarget.contains(target);
};

const handleOverlayPointerDown = (event: PointerEvent) => {
  if ((event.pointerType === 'mouse' || event.pointerType === 'pen') && event.button !== 0) {
    resetOverlayPointer();
    return;
  }
  const isBackdropTarget = isOverlayBackdropTarget(event);
  if (hasOpenMenu.value && isBackdropTarget) {
    resetOverlayPointer();
    return;
  }
  overlayPointer = isBackdropTarget
    ? { id: event.pointerId, x: event.clientX, y: event.clientY }
    : null;
};

const handleOverlayPointerUp = (event: PointerEvent) => {
  if ((event.pointerType === 'mouse' || event.pointerType === 'pen') && event.button !== 0) {
    resetOverlayPointer();
    return;
  }
  const pointer = overlayPointer;
  resetOverlayPointer();
  if (
    !pointer
    || pointer.id !== event.pointerId
    || !isOverlayBackdropTarget(event)
    || Math.abs(event.clientX - pointer.x) > OVERLAY_CLICK_MOVE_TOLERANCE
    || Math.abs(event.clientY - pointer.y) > OVERLAY_CLICK_MOVE_TOLERANCE
  ) {
    return;
  }
  handleOverlayClick();
};

const handleMessageFromImageViewer = (payload: { message: string }) => {
  if (payload.message === 'prev') {
    triggerPrev();
  } else if (payload.message === 'next') {
    triggerNext();
  } else if (payload.message === 'close') {
    handleOverlayClick();
  }
};

defineExpose({
  isFullScreen,
  exitPreviewFullScreen,
  toggleFullScreen,
  zoomIn,
  zoomOut,
  zoomActual,
  zoomFitWidth,
  zoomFitScreen,
  zoomActualSize,
  rotateView,
  togglePlay,
  toggleAfAreas,
  cycleRawPreview: () => !isLivePhotoPlaying.value && mediaRef.value?.cycleRawPreview?.(),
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
  cycleUpscale,
  typeZoomDigit,
  getZoomPercent,
  setZoomPercent,
  toggleZoomLock,
  navigateImage: (point: { normX: number; normY: number }) => mediaRef.value?.navigateImage?.(point),
  zoomNavigator: (factor: number) => mediaRef.value?.zoomNavigator?.(factor),
  toggleZoomFit: () => mediaRef.value?.toggleZoomFit?.(),
  getCurrentImageSrc,
  clearPreloadCache,
  showMessage,
  triggerPrev,
  triggerNext
});

const originalUnavailable = computed(() => isOriginalUnavailable(props.file));
watch(originalUnavailable, unavailable => {
  if (unavailable) isLivePhotoPlaying.value = false;
});
let accessRequest = 0;
async function refreshOriginalAccess() {
  const path = props.file?.file_path;
  const request = ++accessRequest;
  const libraryId = libConfig._libraryId;
  if (!path) return;
  try {
    const available = await checkFileAccessibility(path);
    if (request === accessRequest && libraryId === libConfig._libraryId) setFileAccessibility(path, available);
  } catch { /* An IPC failure is not evidence that the original is offline. */ }
}
watch(() => [props.file, props.file?.file_path, libConfig._libraryId], refreshOriginalAccess, { immediate: true });

const selectedFile = computed(() => props.file);

const singleFileMenuItems = computed(() => {
  if (props.mode === 2) return [];

  return useFileMenuItems(
    selectedFile,
    localeMsg,
    isMac,
    t,
    (action) => emit('item-action', { action, index: props.fileIndex })
  ).value;
});
</script>

<style scoped>
/* Pinned full screen toolbar without its background (the rules apply while the cursor is not on it). */
/* Icons by the brightness of the photo under them (data-tone set by updateToolbarTones); a selected button keeps
   its own colors (it has a background). */
.toolbar-icons-adaptive:not(:hover) :deep(.btn[data-tone="light"]:not(.bg-base-100\/30)) {
  color: rgb(255 255 255 / 0.92);
}
.toolbar-icons-adaptive:not(:hover) :deep(.btn[data-tone="dark"]:not(.bg-base-100\/30)) {
  color: rgb(0 0 0 / 0.88);
}
.toolbar-icons-adaptive:not(:hover) :deep(.btn[data-tone="darkgrey"]:not(.bg-base-100\/30)) {
  color: var(--toolbar-icon-darkgrey, rgb(80 80 80));
}
.toolbar-icons-adaptive:not(:hover) :deep(.btn:is([data-tone="light"], [data-tone="dark"], [data-tone="darkgrey"])[aria-disabled="true"]:not(.bg-base-100\/30)) {
  opacity: 0.45;
}
.toolbar-icons-adaptive:not(:hover) :deep(.btn:is([data-tone="light"], [data-tone="dark"], [data-tone="darkgrey"]) svg.text-base-content\/30) {
  color: inherit;
}
/* Selected (switched on) buttons without their square background (Settings: toolbarSelectedNoBackground): the accent
   color of the icon marks them. */
.toolbar-selected-plain:not(:hover) :deep(.btn.bg-base-100\/30) {
  background-color: transparent;
}
/* Optional narrow outline (Settings: toolbarIconsShadow) in the opposite tone; none on selected buttons that keep
   their background. */
.toolbar-icons-outline:not(:hover) :deep(.btn:not(.bg-base-100\/30) svg) {
  --icon-outline: color-mix(in srgb, var(--color-base-100) 85%, transparent);
  filter: drop-shadow(0.6px 0 0 var(--icon-outline)) drop-shadow(-0.6px 0 0 var(--icon-outline))
    drop-shadow(0 0.6px 0 var(--icon-outline)) drop-shadow(0 -0.6px 0 var(--icon-outline));
}
.toolbar-icons-outline.toolbar-selected-plain:not(:hover) :deep(.btn.bg-base-100\/30 svg) {
  --icon-outline: color-mix(in srgb, var(--color-base-100) 85%, transparent);
  filter: drop-shadow(0.6px 0 0 var(--icon-outline)) drop-shadow(-0.6px 0 0 var(--icon-outline))
    drop-shadow(0 0.6px 0 var(--icon-outline)) drop-shadow(0 -0.6px 0 var(--icon-outline));
}
.toolbar-icons-outline.toolbar-icons-adaptive:not(:hover) :deep(.btn[data-tone="light"]:not(.bg-base-100\/30) svg),
.toolbar-icons-outline.toolbar-icons-adaptive.toolbar-selected-plain:not(:hover) :deep(.btn.bg-base-100\/30[data-tone="light"] svg) {
  --icon-outline: rgb(25 25 25 / 0.85);
}
.toolbar-icons-outline.toolbar-icons-adaptive:not(:hover) :deep(.btn:is([data-tone="dark"], [data-tone="darkgrey"]):not(.bg-base-100\/30) svg),
.toolbar-icons-outline.toolbar-icons-adaptive.toolbar-selected-plain:not(:hover) :deep(.btn.bg-base-100\/30:is([data-tone="dark"], [data-tone="darkgrey"]) svg) {
  --icon-outline: rgb(235 235 235 / 0.85);
}
/* Disable text selection while dragging */
* {
  user-select: none;
}
 
@media (max-width: 600px) {
  #responsiveDiv {
    visibility: hidden;
  }
}
@media (min-width: 600px) {
  #responsiveDiv {
    visibility: visible;
  }
}
</style>
