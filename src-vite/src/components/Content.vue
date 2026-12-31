<template>

  <div
    ref="contentRootRef"
    tabindex="-1"
    class="relative flex-1 flex flex-col select-none outline-none"
    :class="{ 'opacity-50 pointer-events-none': uiStore.isInputActive('ManageLibraries') }"
    :style="cardBgStyle"
    @focus="activateContentPane"
    @mousedown.capture="activateContentPane"
    @mouseenter="isContentHovered = true"
    @mouseleave="isContentHovered = false"
    @wheel.capture="handleContentWheel"
    @keydown="handleLocalKeyDown"
    @dragover.prevent
  >

    <!-- Loading overlay -->
    <transition name="fade">
      <div v-if="isProcessing || isUpdatingRawGrouping" class="absolute inset-0 bg-base-100/50 flex items-center justify-center z-50 rounded-box">
        <span class="loading loading-dots text-primary"></span>
      </div>
    </transition>

    <!-- title bar -->
    <div
      v-if="!showWelcomeContent"
      class="absolute top-0 left-0 right-0 px-2 h-[2.375rem] flex flex-row flex-nowrap items-center justify-between bg-base-300 z-30 overflow-hidden transition-transform duration-150"
      :class="barsHiddenNow ? '-translate-y-full pointer-events-none' : ''"
      :style="cardBgStyle"
      data-tauri-drag-region
    >
      <!-- title -->
      <div class="mr-1 flex flex-row items-center gap-1 min-w-0 flex-1 overflow-hidden" data-tauri-drag-region>
        <TButton v-if="tempViewMode !== 'none'"
          :icon="IconPrev"
          :buttonSize="'medium'"
          :tooltip="$t('toolbar.tooltip.back')"
          :selected="true"
          @click="exitTempViewMode"
        />
        <component v-if="currentTitleIcon" 
          :is="currentTitleIcon" 
          class="t-icon-size-sm shrink-0"
          :class="{ 'cursor-pointer text-primary': tempViewMode !== 'none' }" 
          @click="handleTitleClick"
        />
        <Breadcrumb
          v-if="contentTitle"
          :items="titleBreadcrumbItems"
          :highlight="tempViewMode !== 'none'"
          size="large"
          class="min-w-0 overflow-hidden"
          @navigate="handleTitleBreadcrumbNavigate"
        />
      </div>

      <!-- toolbar -->
      <div class="flex items-center gap-2 shrink-0">

        <!-- find file by name (Ctrl+F): narrows the list to files whose name contains the text -->
        <div v-if="nameFilterOpen && formatFilterAvailable" class="flex items-center gap-1">
          <input
            ref="nameFilterInputRef"
            v-model="nameFilterInput"
            type="text"
            class="input input-bordered input-sm w-52"
            :placeholder="$t('toolbar.filter.find_file')"
            @keydown.esc.stop.prevent="closeNameFilter"
            @keydown.enter.stop.prevent="finishNameFilterTyping"
            @keydown.ctrl.f.stop.prevent="focusNameFilter"
          />
          <button class="p-1 rounded-box text-base-content/60 hover:text-base-content hover:bg-base-100/30 cursor-pointer"
            :title="$t('toolbar.filter.range_clear')" @click="closeNameFilter"
          ><IconClose class="size-4" /></button>
        </div>

        <!-- file type options -->
        <DropDownSelect
          :icon="IconFilter"
          :options="[]"
          :triggerText="$t('toolbar.filter.title')"
          :disabled="isFavoritesFilterDisabled"
          :keepTextWhenDisabled="true"
          :selected="activeFavoritesOnly || activeRatedOnly || hasExtraToolbarFilters"
          :title="activeFavoritesOnly ? $t('toolbar.filter.favorites_only') : (activeRatedOnly ? $t('toolbar.filter.rated_only') : '')"
        >
          <template #trigger-suffix>
            <IconHeartFilled v-if="activeFavoritesOnly" class="w-4 h-4 shrink-0" />
            <span v-if="activeFormats.length > 0" class="text-xs font-semibold">{{ activeFormats.length === 1 ? activeFormats[0] : activeFormats.length }}</span>
            <IconSparklesFilled v-if="activeUpscaledFilter !== -1" class="w-4 h-4 shrink-0" />
            <span v-if="activeSizeRange[0] > 0 || activeSizeRange[1] > 0" class="text-xs font-semibold">MB</span>
            <span v-if="activeMpRange[0] > 0 || activeMpRange[1] > 0" class="text-xs font-semibold">MP</span>
            <template v-if="activeRatedOnly">
              <IconStarFilled class="w-4 h-4 shrink-0" />
              <span v-if="activeRatingFilter > 0" class="-ml-0.5">{{ activeRatingFilter }}</span>
            </template>
          </template>
          <template #menu-after>
            <div class="mx-2 my-1 border-t border-base-content/10"></div>
            <button v-if="!isLibrarySidebar" class="p-1 flex items-center text-sm whitespace-nowrap rounded-box hover:bg-base-100/30 hover:text-base-content cursor-pointer"
              role="menuitemcheckbox" :aria-checked="activeFavoritesOnly" @click="toggleFavoritesFilter">
              <span class="w-5"><IconOk v-if="activeFavoritesOnly" class="w-4 h-4" /></span>
              <span class="mr-4">{{ $t('toolbar.filter.favorites_only') }}</span>
            </button>
            <button v-if="!isLibrarySidebar" class="p-1 flex items-center text-sm whitespace-nowrap rounded-box hover:bg-base-100/30 hover:text-base-content cursor-pointer"
              role="menuitemcheckbox" :aria-checked="activeRatingFilter === RATE.ALL" @click="setRatingFilter(RATE.ALL)">
              <span class="w-5"><IconOk v-if="activeRatingFilter === RATE.ALL" class="w-4 h-4" /></span>
              <span class="mr-4">{{ $t('toolbar.filter.rated_only') }}</span>
            </button>
            <button v-for="stars in (isLibrarySidebar ? [] : ratingFilterOptions)" :key="stars"
              class="p-1 flex items-center text-sm whitespace-nowrap rounded-box hover:bg-base-100/30 hover:text-base-content cursor-pointer"
              role="menuitemcheckbox" :aria-checked="activeRatingFilter === stars" @click="setRatingFilter(stars)">
              <span class="w-5"><IconOk v-if="activeRatingFilter === stars" class="w-4 h-4" /></span>
              <span class="mr-4 flex items-center gap-0.5">
                <IconStarFilled v-for="n in stars" :key="n" class="w-3.5 h-3.5" />
              </span>
            </button>
            <template v-if="upscaledFilterAvailable">
              <div class="mx-2 my-1 border-t border-base-content/10"></div>
              <button class="p-1 flex items-center text-sm whitespace-nowrap rounded-box hover:bg-base-100/30 hover:text-base-content cursor-pointer"
                role="menuitemcheckbox" :aria-checked="activeUpscaledFilter === 1" @click="setUpscaledFilter(1)">
                <span class="w-5"><IconOk v-if="activeUpscaledFilter === 1" class="w-4 h-4" /></span>
                <span class="mr-4">{{ $t('toolbar.filter.upscaled_only') }}</span>
              </button>
              <button class="p-1 flex items-center text-sm whitespace-nowrap rounded-box hover:bg-base-100/30 hover:text-base-content cursor-pointer"
                role="menuitemcheckbox" :aria-checked="activeUpscaledFilter === 0" @click="setUpscaledFilter(0)">
                <span class="w-5"><IconOk v-if="activeUpscaledFilter === 0" class="w-4 h-4" /></span>
                <span class="mr-4">{{ $t('toolbar.filter.not_upscaled_only') }}</span>
              </button>
            </template>
            <FormatFilterItems
              v-if="formatFilterAvailable"
              :model-value="activeFormats"
              :params="currentQueryParams"
              @update:model-value="setFormatFilter"
            />
            <RangeFilterItems
              v-if="formatFilterAvailable"
              :title="$t('toolbar.filter.file_size')"
              unit="MB"
              :min="activeSizeRange[0]"
              :max="activeSizeRange[1]"
              :presets="sizePresets"
              @update="setSizeFilter"
            />
            <RangeFilterItems
              v-if="formatFilterAvailable"
              :title="$t('toolbar.filter.resolution')"
              unit="MP"
              :min="activeMpRange[0]"
              :max="activeMpRange[1]"
              :presets="mpPresets"
              @update="setMpFilter"
            />
          </template>
        </DropDownSelect>

        <!-- sort type options -->
        <DropDownSelect
          :icon="isRandomSort ? IconSortingShuffle : (config.search.sortOrder === 0 ? IconSortingAsc : IconSortingDesc)"
          :options="toolbarSortOptions"
          :defaultIndex="toolbarSortType"
          :extendOptions="toolbarSortExtendOptions"
          :defaultExtendIndex="toolbarSortOrder"
          :extendDisabled="isFixedOrderSort"
          :disabled="isSortControlDisabled"
          :selected="isSmartAlbumSortOverride"
          @select="handleSortTypeSelect"
        >
          <template #menu-after>
            <template v-if="isCustomSort && (customOrderFolderId > 0 || libraryOrderListId > 0 || customOrderAlbumId > 0)">
              <div class="mx-2 my-1 border-t border-base-content/10"></div>
              <button class="p-1 flex items-center text-sm whitespace-nowrap rounded-box hover:bg-base-100/30 hover:text-base-content cursor-pointer"
                @click="resetFolderCustomOrder">
                <span class="w-5"></span>
                <span class="mr-4">{{ $t('toolbar.filter.reset_custom_order') }}</span>
              </button>
            </template>
          </template>
        </DropDownSelect>

        <!-- global grouping options for query-backed grid views -->
        <DropDownSelect
          :icon="IconGroup"
          :options="toolbarGroupOptions"
          :defaultIndex="toolbarGroupIndex"
          :separatorsAfter="toolbarGroupOptions.length > 1 ? [0] : []"
          :disabled="isGroupControlDisabled"
          :selected="isSmartAlbumGroupOverride"
          @select="handleGroupSelect"
        />

        <!-- select and layout section -->
        <div class="flex flex-row items-center">
          <IconSeparator class="t-icon-size text-base-content/15" />
          
          <!-- refresh file list -->
          <!-- Bugfix: need to update album files when the album is updated -->
          <!-- <TButton
            :icon="IconRefresh"
            :tooltip="$t('toolbar.tooltip.refresh')"
            :disabled="isIndexing || showQuickView"
            @click="updateContent()"
          /> -->
          
          <!-- grid size slider -->
          <div class="flex flex-row items-center gap-2 px-2 shrink-0 group">
            <SliderInput v-model="gridSizePosition"
              :min="0" :max="100" :step="1" label="" :slider_width="80"
              :disabled="isMapView"
            />
          </div>

          <!-- grid styles cycle -->
          <TButton
            :icon="[IconCard, IconTile, IconJustified, IconJustified][config.settings.grid.style]"
            :iconStyle="{
              transform: `rotate(${config.settings.grid.style === 3 ? 90 : 0}deg)`,
            }"
            :tooltip="localeMsg.settings.grid.style_options[config.settings.grid.style]"
            :selected="isGridLayoutView"
            :disabled="tempViewMode === 'map'"
            @click="cycleGridStyle"
          />

          <!-- toggle filmstrip -->
          <TButton
            :icon="IconFilmstrip"
            :iconStyle="{ 
              transform: `rotate(${config.settings.grid.previewPosition === 0 ? 180 : (config.settings.grid.previewPosition === 2 ? 90 : (config.settings.grid.previewPosition === 3 ? 270 : 0))}deg)`, 
              transition: 'transform 0.3s ease-in-out' 
            }" 
            :tooltip="localeMsg.settings.grid.filmstrip_view.title"
            :selected="isFilmstripView"
            :disabled="tempViewMode === 'map'"
            @click="toggleFilmstripView"
          />

          <TButton
            :icon="IconMapDefault"
            :tooltip="$t('sidebar.map')"
            :selected="isMapView"
            @click="toggleMapView"
          />

          <IconSeparator class="t-icon-size text-base-content/15" />
          <!-- toggle select mode -->
          <TButton
            :icon="IconMultiSelect"
            :tooltip="$t('info_panel.select_title')"
            :selected="selectionPanelOpen"
            :disabled="isScanStreamingMode || isMapVisible"
            @click="toggleSelectMode"
          />

          <!-- toggle dedup panel -->
          <TButton
            :icon="IconSimilar"
            :tooltip="$t('info_panel.dedup.title')"
            :selected="isDedupPanelOpen"
            :disabled="isScanStreamingMode"
            @click="toggleDedupPanel"
          />

          <!-- toggle info panel -->
          <TButton
            :icon="IconInformation"
            :tooltip="$t('toolbar.tooltip.info')"
            :shortcut="shortcut('meta.info')"
            :selected="isInfoPanelOpen"
            @click="config.settings.infoInWindow ? toggleInfoWindow() : toggleInfoPanel()"
          />
        </div>

        <!-- window buttons (when the window title bar is hidden) -->
        <WindowControls v-if="showInlineWindowControls" class="ml-1" />
      </div>
    </div>

    <!-- insertion mark while reordering files by dragging (custom order) -->
    <div
      v-if="reorderIndicator"
      class="fixed z-[90] w-[3px] rounded bg-primary pointer-events-none"
      :style="{ left: `${reorderIndicator.x - 1}px`, top: `${reorderIndicator.y}px`, height: `${reorderIndicator.height}px` }"
    ></div>

    <!-- progress bar -->
    <div v-if="showTopProgressBar" class="absolute top-11 left-0 right-0 z-50">
      <ProgressBar :key="scanProgressSession" :percent="topProgressPercent" />
    </div>

    <!-- content view -->
    <div ref="contentViewDiv" class="relative flex-1 flex flex-row overflow-hidden">
      <div class="relative flex-1 flex flex-row overflow-hidden">
        <PhotoMapView
          v-if="mapViewMounted"
          v-show="isMapContentVisible"
          class="flex-1 min-w-0"
          :class="[topOffsetClass, layoutStatusBar ? 'mb-8' : 'mb-1']"
          :active="isMapContentVisible"
          :query-params="mapQueryParams"
          :query-source="currentQuerySource"
          :collection-id="currentCollectionId"
          :file-ids="currentSearchFileIds"
          :restore-view="mapTempViewState"
          :selected-file="fileList[selectedItemIndex]"
          @open-cluster="openMapClusterTempView"
          @select-file="selectMapFile"
          @preview-file="openMapPreviewFile"
          @restored="mapTempViewState = null"
        />
        <div v-if="!isMapContentVisible" ref="gridViewDiv"
          :class="[
            'flex-1 flex',
            gridViewLayoutClass,
            showFilmstripLayout ? [topOffsetClass, layoutStatusBar ? 'mb-8' : 'mb-1'] : ''
          ]"
        >
          <Transition name="selection-bar" appear>
          <div v-if="selectMode && !selectionPanelOpen" class="absolute top-12 right-4 z-20 flex items-center gap-1 rounded-box border border-base-content/10 bg-base-200/80 backdrop-blur-md px-2 py-1 shadow-sm"
            :class="{ 'pointer-events-none': uiStore.inputStack.length > 0 }"
            @pointerdown.stop @click.stop
          >
            <button class="flex items-center gap-1 rounded-box px-1 text-primary cursor-pointer"
              :aria-label="$t('toolbar.filter.show_selection_panel')"
              :title="$t('toolbar.filter.show_selection_panel')" @click="openSelectionPanel"
            >
              {{ selectedCount > 0 ? $t('toolbar.filter.select_count', { count: selectedCount.toLocaleString() }) : $t('info_panel.select_hint') }}
              <IconChevronsRight class="size-4" />
            </button>
            <button class="btn btn-ghost btn-xs btn-square" :aria-label="$t('toolbar.filter.exit_selection_mode')"
              :title="`${$t('toolbar.filter.exit_selection_mode')} (Esc)`" @click="handleSelectMode(false)"
            ><IconClose class="size-4" /></button>
          </div>
          </Transition>
          <div class="relative" 
            :class="{ 'flex-1': !showFilmstripLayout }"
            :style="{ 
              height: (showFilmstripLayout && !isFilmstripVertical) ? itemSize + 'px' : '',
              width: (showFilmstripLayout && isFilmstripVertical) ? itemWidth + 'px' : ''
            }"
          >
            <!-- grid view -->
            <div ref="gridScrollContainerRef" class="absolute w-full h-full">
              <Welcome v-if="showWelcomeContent" />
              <GridView v-else ref="gridViewRef"
                :class="{ 'opacity-0': scrollRestoring }"
                :selected-item-index="selectedItemIndex"
                :fileList="gridRows"
                :timeline-data="timelineData"
                :sort-type="currentQueryParams.sortType"
                :selectMode="selectMode"
                :content-ready="contentReady"
                :empty-message="emptyFilesMessage"
                :empty-hint="emptyFilesHint"
                :layout-version="layoutVersion"
                :group-by="effectiveGroupBy"
                :group-selected-counts="groupSelectedCounts"
                :group-selection-loading="groupSelectionLoading"
                :folder-group-roots="folderGroupRoots"
                :query-source="currentQuerySource"
                :dedup-statuses="dedupStatuses"
                :dragged-file-ids="draggedFileIds"
                :grid-size="gridSize"
                :selection-scroll-suppressed="dragMoveSelectionScrollSuppressed"
                @item-clicked="handleItemClicked"
                @item-dblclicked="handleItemDblClicked"
                @item-select-toggled="handleItemSelectToggled"
                @item-action="handleItemAction"
                @selection-context-menu="handleSelectionContextMenu"
                @date-group-select="handleDateGroupSelect"
                @group-select-toggled="handleGroupSelectToggled"
                @visible-range-update="handleVisibleRangeUpdate"
                @scroll="handleGridScroll"
                @layout-update="handleLayoutUpdate"
                @grid-size-change="setGridSize"
                @item-drag-start="markContentInternalDrag"
                @item-drag="updateContentDragPosition"
                @item-drag-end="clearContentInternalDrag"
              />
              <!-- Navigation buttons -->
              <div v-if="showFilmstripLayout"
                class="absolute z-10 inset-1 flex items-center justify-between pointer-events-none"
                :class="{ 'flex-col': isFilmstripVertical }"
              >
                <button 
                  :class="[
                    'preview-press-button p-2 rounded-full pointer-events-auto bg-base-100/30',
                    selectedItemIndex > 0 ? 'text-base-content/70 hover:text-base-content hover:bg-base-100/70 cursor-pointer' : 'text-base-content/30'
                  ]"
                  :disabled="selectedItemIndex <= 0"
                  @click="requestNavigate('prev')"
                  @dblclick.stop
                >
                  <span class="preview-press-icon flex pointer-events-none"><component :is="isFilmstripVertical ? IconArrowUp : IconLeft" class="w-8 h-8" /></span>
                </button>
                <button 
                  :class="[
                    'preview-press-button p-2 rounded-full pointer-events-auto bg-base-100/30',
                    selectedItemIndex < fileList.length - 1 ? 'text-base-content/70 hover:text-base-content hover:bg-base-100/70 cursor-pointer' : 'text-base-content/30'
                  ]"
                  :disabled="selectedItemIndex >= fileList.length - 1"
                  @click="requestNavigate('next')" 
                  @dblclick.stop
                >
                  <span class="preview-press-icon flex pointer-events-none"><component :is="isFilmstripVertical ? IconArrowDown : IconRight" class="w-8 h-8" /></span>
                </button> 
              </div>
            </div>
          </div>

          <div v-if="showFilmstripLayout"
            :class="isFilmstripVertical ? 'w-1 shrink-0' : 'h-1 shrink-0'"
          ></div>

          <!-- film strip preview -->
          <div v-if="showFilmstripLayout" ref="previewDiv"
            class="isolate flex-1 bg-base-200 overflow-hidden"
          >
            <div v-if="selectedItemIndex >= 0 && selectedItemIndex < fileList.length"
              class="w-full h-full flex items-center justify-center"
            >
              <MediaViewer
                ref="filmStripMediaRef"
                :suppress-auto-navigator="infoNavigatorVisible"
                @viewport-change="previewViewports.filmstrip = $event"
                @close="closeFilmstripFullScreen"
                :mode="1"
                :isFullScreen="false"
                :file="fileList[selectedItemIndex]"
                :nextFilePath="getNextImagePath(selectedItemIndex)"
                :neighborFilePaths="getNeighborImagePaths(selectedItemIndex)"
                :hasPrevious="selectedItemIndex > 0"
                :hasNext="selectedItemIndex < fileList.length - 1"
                :fileIndex="selectedItemIndex"
                :fileCount="fileList.length"
                :isSlideShow="isSlideShow"
                :canSlideShow="true"
                :imageScale="imageScale"
                :imageMinScale="imageMinScale"
                :imageMaxScale="imageMaxScale"
                v-model:isZoomFit="filmStripZoomFit"
                @prev="performNavigate('prev')"
                @next="performNavigate('next')"
                @toggle-slide-show="toggleSlideShow"
                @scale="onScale"
                @item-action="handleItemAction"
                @view-background-change="setPreviewViewBackground"
                @slideshow-next="handleSlideshowNext"
              />
            </div>
          </div> <!-- film strip preview -->
        </div> <!-- grid view -->

        <!-- custom scrollbar -->
        <div v-if="!isMapVisible && !showWelcomeContent && !showFilmstripLayout && fileList.length > 0"
          class="shrink-0" 
          :class="[ topOffsetClass, layoutStatusBar ? 'mb-8' : 'mb-1' ]"
        >
          <ScrollBar
            :total="scrollbarTotal"
            :pageSize="scrollbarPageSize"
            :modelValue="scrollPosition"
            :markers="scrollbarMarkers"
            :selectedIndex="scrollbarSelectedIndex"
            @update:modelValue="handleScrollUpdate"
            @select-item="handleTimelineSelectItem"
          ></ScrollBar>
        </div>

        <!-- Quick View Overlay -->
        <div v-if="showQuickView && fileList[selectedItemIndex]"
          class="absolute inset-0 z-60 flex items-center justify-center bg-base-200/95 backdrop-blur-lg overflow-hidden"
          :class="[ topOffsetClass, layoutStatusBar ? 'mb-8' : '' ]"
        >
          <div
            class="relative w-full h-full flex items-center justify-center"
            @mousemove="handleQuickViewMouseMove"
            @mouseleave="handleQuickViewMouseLeave"
          >
            <MediaViewer
              ref="quickViewMediaRef"
              :suppress-auto-navigator="infoNavigatorVisible"
              @viewport-change="previewViewports.quick = $event"
              :mode="0"
              :isFullScreen="false"
              :file="fileList[selectedItemIndex]"
              :nextFilePath="getNextImagePath(selectedItemIndex)"
                :neighborFilePaths="getNeighborImagePaths(selectedItemIndex)"
              :hasPrevious="selectedItemIndex > 0"
              :hasNext="selectedItemIndex < fileList.length - 1"
              :fileIndex="selectedItemIndex"
              :fileCount="fileList.length"
              :isSlideShow="isSlideShow"
              :canSlideShow="true"
              :imageScale="imageScale"
              :imageMinScale="imageMinScale"
              :imageMaxScale="imageMaxScale"
              :showOverlayNav="false"
              v-model:isZoomFit="quickViewZoomFit"
              @prev="performNavigate('prev')"
              @next="performNavigate('next')"
              @toggle-slide-show="toggleSlideShow"
              @scale="onScale"
              @item-action="handleItemAction"
              @view-background-change="setPreviewViewBackground"
              @close="closeQuickPreview()"
              @slideshow-next="handleSlideshowNext"
            />
            <div class="absolute inset-1 z-90 flex items-center justify-between pointer-events-none">
              <button
                :class="[
                  'preview-press-button p-2 rounded-full bg-base-100/30 transition-opacity duration-200',
                  quickViewHoverLeft
                    ? (selectedItemIndex > 0
                      ? 'opacity-100 pointer-events-auto text-base-content/70 hover:text-base-content hover:bg-base-100/70 cursor-pointer'
                      : 'opacity-30 pointer-events-none cursor-default text-base-content/30')
                    : 'opacity-0 pointer-events-none'
                ]"
                :disabled="selectedItemIndex <= 0"
                @pointerdown.stop
                @click.stop="requestNavigate('prev')"
                @dblclick.stop
              >
                <span class="preview-press-icon flex pointer-events-none"><IconLeft class="w-8 h-8" /></span>
              </button>
              <button
                :class="[
                  'preview-press-button p-2 rounded-full bg-base-100/30 transition-opacity duration-200',
                  quickViewHoverRight
                    ? (selectedItemIndex < fileList.length - 1
                      ? 'opacity-100 pointer-events-auto text-base-content/70 hover:text-base-content hover:bg-base-100/70 cursor-pointer'
                      : 'opacity-30 pointer-events-none cursor-default text-base-content/30')
                    : 'opacity-0 pointer-events-none'
                ]"
                :disabled="selectedItemIndex >= fileList.length - 1"
                @pointerdown.stop
                @click.stop="requestNavigate('next')"
                @dblclick.stop
              >
                <span class="preview-press-icon flex pointer-events-none"><IconRight class="w-8 h-8" /></span>
              </button>
            </div>
          </div>
        </div>
      </div>

      <!-- info panel splitter -->
      <div v-if="rightPanelLayoutVisible"
        class="w-1 shrink-0 cursor-col-resize splitter-indicator splitter-vertical"
        :class="{
          [topOffsetClass]: true,
          'mb-8': layoutStatusBar,
          'mb-1': !layoutStatusBar,
          'splitter-dragging': isDraggingInfoPanel,
        }" 
        @mousedown="startDraggingInfoPanelSplitter"
      ></div>

      <!-- info panel -->
      <div
        v-if="rightPanelMounted"
        class="relative shrink-0"
        :style="{ width: rightPanelLayoutVisible ? activeRightPanelWidth + 'px' : '0px' }"
      >
        <div
          :class="[
            'absolute right-0 z-40 pr-1 transition-transform duration-200 ease-in-out',
            rightPanelVisualVisible ? 'translate-x-0' : 'translate-x-full pointer-events-none',
          ]"
          :style="{ width: activeRightPanelWidth + 'px', top: config.settings.autoHideBars ? '0' : '2.375rem', bottom: layoutStatusBar ? '2rem' : '0.25rem' }"
        >
          <DedupPane
            v-if="renderedRightPanelContent === 'dedup'"
            ref="dedupPaneRef"
            :selected-file-id="fileList[selectedItemIndex]?.id"
            :dedup-scan-key="dedupScanKey"
            :similar-scan-key="similarScanKey"
            :panel-open="rightPanelContent === 'dedup'"
            :view-has-files="totalFileCount > 0"
            :source-version="dedupSourceVersion"
            :similarity-threshold="similarPhotoGroupingThreshold"
            :dedup-query-params="dedupQueryParams"
            :dedup-collection-id="dedupCollectionId"
            :dedup-file-ids="dedupFileIds"
            @close="config.rightPanel.show = false"
            @select-file="handleDedupSelectFile"
            @preview-file="handleDedupPreviewFile"
            @trash-selected-duplicates="handleDedupTrashSelectedDuplicates"
            @trash-all-duplicates="handleDedupTrashAllDuplicates"
            @trash-selected-similar="handleDedupTrashSelectedSimilar"
            @compare-selected-photos="handleDedupCompareSelectedPhotos"
            @culling-status-updated="handleDedupCullingStatusUpdated"
            @dedup-status-updated="dedupStatuses = $event"
          />
          <SelectionPanel
            v-else-if="renderedRightPanelContent === 'selection'"
            :file-count="fileList.length"
            :selected-files="selectionPreviewFiles"
            :selected-count="selectedCount"
            :originals-unavailable="selectionHasUnavailable"
            :clipboard-unavailable="selectionStorageUnavailable"
            :selected-size="selectedSize"
            :query-source="currentQuerySource"
            :more-actions="selectionMenuItems"
            @close="handleSelectMode(false); config.rightPanel.show = false"
            @select-all="selectAllInCurrentList"
            @select-none="selectNoneInCurrentList"
            @select-invert="invertSelectionInCurrentList"
            @move-within-library="!currentOriginalsUnavailable() && (showMoveTo = true)"
            @move-to-folder="onMoveToFolder"
            @copy-to-folder="onCopyToFolder"
            @copy-to-clipboard="clickCopyImages()"
            @remove-from-collection="removeSelectedFromCollection"
            @trash="openFileDeletion()"
            @rename="clickRename"
            @favorite-all="selectModeSetFavorites(true)"
            @unfavorite-all="selectModeSetFavorites(false)"
            @set-rating-all="selectModeSetRatings"
            @set-culling-all="selectModeSetCullingFlags"
            @tag-all="clickTag"
            @add-to-collection="clickAddToCollection"
            @unselect-file="unselectFileFromSelection"
            @more-action="action => action()"
            @more-action-menu="handleMoreActionMenu"
          />
          <FileInfo
            v-else-if="renderedRightPanelContent === 'info'"
            ref="fileInfoRef"
            :fileInfo="fileList[selectedItemIndex]"
            :empty="hasConfirmedEmptyContent"
            :refresh-file="refreshFileInfoFromPanel"
            :change-thumbnail="changeVideoThumbnailFromPanel"
            :navigator-viewport="infoNavigatorViewport"
            @navigator-visible="infoNavigatorVisible = $event"
            @navigator-navigate="navigateInfoPreview"
            @navigator-zoom="getActivePreviewMediaRef()?.zoomNavigator?.($event)"
            @navigator-toggle-fit="getActivePreviewMediaRef()?.toggleZoomFit?.()"
            @close="checkUnsavedChanges(() => config.rightPanel.show = false)" 
            @success="onFileSaved(true, $event)"
            @failed="onFileSaved(false)"
            @toggleFavorite="toggleFavorite"
            @setRating="setSelectedFileRating"
            @setCulling="setSelectedFileCullingFlag"
            @rotate="rotateSelected(90, true)"
            @quick-edit-tag="clickTag(true)"
            @quick-edit-collection="clickAddToCollection(true)"
            @edit-metadata="field => openCommentEditor(true, field)"
            @navigate-folder="handleInfoNavigateFolder"
            @navigate-metadata="handleNavigateMetadata"
            @navigate-person="handleNavigatePerson"
          />
        </div>
      </div>

    </div>

    <StatusBar
      v-if="config.settings.showStatusBar"
      :class="[ 'transition-transform duration-150', barsHiddenNow ? 'translate-y-full pointer-events-none' : '' ]"
      :style="cardBgStyle"
      :file-list="fileList"
      :selected-item-index="selectedItemIndex"
      :selection-count="selectMode ? selectedCount : 0"
      :selection-size="selectedSize"
      :total-file-count="totalFileCount"
      :total-file-size="totalFileSize"
      :scan-text="statusBarScanText"
      :show-update-icon="statusBarShowUpdateIcon"
      :is-update-animating="statusBarIsUpdateAnimating"
      :update-icon="statusBarUpdateIcon"
      :empty-message="statusBarEmptyMessage"
    />
  </div>

  <!-- rename -->
  <BatchRenameDialog
    v-if="batchRenameSelection"
    :files="batchRenameSelection.files"
    :library-id="batchRenameSelection.libraryId"
    @cancel="batchRenameSelection = null"
    @done="onBatchRenameDone"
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
    :errorMessage="errorMessage"
    @ok="onRenameFile"
    @cancel="showRenameMsgbox = false"
    @reset="errorMessage = ''"
  />

  <ConvertDialog
    v-if="convertTarget"
    :files="convertTarget.files"
    @close="convertTarget = null"
    @saved="onConvertSaved"
    @batch-done="onConvertBatchDone"
  />

  <RefreshFileInfoDialog
    v-if="fileRefreshSelection"
    :file-ids="fileRefreshSelection.ids"
    :library-id="fileRefreshSelection.libraryId"
    :finish-refresh="finishSelectedFileRefresh"
    @close="fileRefreshSelection = null"
  />

  <!-- move to -->
  <MoveTo
    v-if="showMoveTo"
    :title="`${$t('msgbox.move_to.title', { source: selectMode ? $t('toolbar.filter.select_count', { count: selectedCount.toLocaleString() }) : shortenFilename(fileList[selectedItemIndex]?.name || '', 32) })}`"
    :message="$t('msgbox.move_to.content')"
    :OkText="$t('msgbox.move_to.ok')" 
    :cancelText="$t('msgbox.cancel')"
    @ok="onMoveTo"
    @cancel="showMoveTo = false"
  />

  <FileConflictDialog
    v-if="fileConflictDialog.show"
    :name="fileConflictDialog.name"
    :destination="fileConflictDialog.destination"
    :showApplyAll="fileConflictDialog.showApplyAll"
    :allowReplace="fileConflictDialog.allowReplace"
    @resolve="resolveFileConflict"
  />

  <MessageBox
    v-if="showTrashMsgbox"
    position-key="file-delete"
    :title="deletePermanently ? $t('msgbox.file_delete.title', deleteConfirmationCount) : $t('msgbox.move_to_trash.title')"
    :message="fileDeletePlan ? undefined : trashMsgboxMessage"
    :OkText="deletePermanently ? $t('msgbox.file_delete.confirm', deleteConfirmationCount) : $t('msgbox.move_to_trash.ok')"
    :cancelText="$t('msgbox.cancel')"
    :warningOk="true"
    :focusCancel="false"
    :isLoading="isTrashDeleting"
    @ok="handleTrashMsgboxOk"
    @cancel="closeTrashMsgbox"
  >
    <template v-if="fileDeletePlan">
      <p class="text-sm">
        {{ fileDeleteSubtitle }}
        {{ deletePermanently ? $t('msgbox.file_delete.irreversible') : '' }}
      </p>
      <p v-if="fileDeletePlan.trashUnavailable" class="mt-2 text-sm text-warning">
        {{ $t('msgbox.file_delete.trash_unavailable') }}
      </p>
    </template>
    <div v-if="deletePreviewFiles.length" class="my-4 flex flex-wrap gap-3 rounded-box border border-base-content/10 bg-base-300/30 p-3">
      <div v-for="file in deletePreviewFiles" :key="file.id"
        class="relative h-12 w-12 shrink-0" :title="file.name">
        <div v-if="file.rawPair" class="absolute inset-0 translate-x-1 translate-y-1 rounded-box border border-base-content/20 bg-base-300"></div>
        <img :src="fileDeleteThumbnails[file.id] || file.thumbnail || thumbnailPlaceholder" :alt="file.name"
          class="relative h-full w-full rounded-box border border-base-content/20 bg-base-300 object-cover" />
      </div>
      <span v-if="deletePreviewItemCount > fileDeletePreviewLimit"
        class="flex h-12 w-12 shrink-0 items-center justify-center rounded-box bg-base-300 text-sm">
        +{{ deletePreviewItemCount - fileDeletePreviewLimit }}
      </span>
    </div>
    <template v-if="fileDeletePlan">
      <div v-if="rawPairDeleteCount" class="rounded-box border border-base-content/5 bg-base-300/30 p-3">
        <label class="flex items-center justify-between gap-4 text-sm">
          <span>{{ $t('msgbox.raw_pair_delete.scope') }}</span>
          <select v-model="rawPairDeleteScope" class="select select-bordered select-sm w-40 shrink-0" :disabled="isTrashDeleting">
            <option v-for="choice in rawPairDeleteChoices" :key="choice.value" :value="choice.value">
              {{ choice.label }}
            </option>
          </select>
        </label>
        <p v-if="singleDeleteCount" class="mt-2 text-xs text-base-content/70">{{ $t('msgbox.file_delete.mixed_hint') }}</p>
      </div>
    </template>
  </MessageBox>

  <MessageBox
    v-if="showTrashFailedMsgbox"
    :title="$t('msgbox.trash_failed.title')"
    :message="trashFailedMsgboxMessage"
    :OkText="$t('msgbox.trash_failed.ok')"
    :cancelText="$t('msgbox.cancel')"
    :warningOk="true"
    @ok="confirmTrashFailedPermanentDelete"
    @cancel="cancelTrashFailedMsgbox"
  />

  <!-- opening many files in an external app -->
  <MessageBox
    v-if="showExternalOpenWarningMsgbox"
    :title="$t('msgbox.open_external_many.title', { count: pendingExternalOpen?.paths.length ?? 0 })"
    :message="$t('msgbox.open_external_many.message', { count: pendingExternalOpen?.paths.length ?? 0 })"
    :OkText="$t('msgbox.open_external_many.ok')"
    :cancelText="$t('msgbox.cancel')"
    :warningOk="true"
    @ok="confirmExternalOpen"
    @cancel="cancelExternalOpen"
  />

  <ExternalAppsDialog
    v-if="showExternalAppsDialog"
    @cancel="showExternalAppsDialog = false"
  />

  <!-- tag -->
  <TaggingDialog 
    v-if="showTaggingDialog"
    :fileIds="fileIdsToTag"
    position-key="edit-tag"
    @ok="updateFileHasTags"
    @states-changed="syncTagStates"
    @cancel="showTaggingDialog = false"
  />

  <!-- add to collection -->
  <AddToCollectionDialog
    v-if="showAddToCollectionDialog"
    :fileIds="fileIdsToAddToCollection"
    position-key="edit-collection"
    @applied="handleCollectionsAdded"
    @deleted="handleCollectionDeleted"
    @cancel="showAddToCollectionDialog = false"
  />

  <!-- comment -->
  <EditMetadataDialog v-if="showCommentMsgbox && metadataFiles.length" :files="metadataFiles" :focus-field="metadataFocus"
    @saved="onMetadataSaved" @cancel="showCommentMsgbox = false" />

  <!-- Unsaved Changes Confirmation -->
  <MessageBox
    v-if="showUnsavedChangesMsgbox"
    :title="$t('msgbox.unsaved_changes.title') || 'Unsaved Changes'"
    :message="$t('msgbox.unsaved_changes.message') || 'You have unsaved changes. Do you want to save them?'"
    :OkText="$t('msgbox.image_editor.save') || 'Save'"
    :cancelText="$t('msgbox.cancel')"
    :thirdText="$t('msgbox.discard') || 'Discard'"
    :warningThird="true"
    @ok="confirmSave"
    @cancel="cancelDiscard"
    @third="confirmDiscard"
  />

  <IndexRecoveryDialog
    v-if="showIndexRecoveryMsgbox"
    :title="indexRecoveryTitle"
    :message="indexRecoveryMessage"
    :fileLabel="indexRecoveryFileLabel"
    :filePath="recoverySkipFilePath"
    :continueText="indexRecoveryOkText"
    :skipLabel="indexRecoverySkipLabel"
    :cancelText="$t('msgbox.cancel')"
    @continue="confirmIndexRecoveryContinue"
    @cancel="cancelIndexRecovery"
  />

  <!-- Drag-drop warning -->
  <MessageBox
    v-if="showDropWarning"
    :title="$t('msgbox.drop_import.title')"
    :message="$t('msgbox.drop_import.message')"
    :cancelText="''"
    @ok="showDropWarning = false"
    @cancel="showDropWarning = false"
  />

  <ModalDialog v-if="fileImportVisible" :title="$t('import_files.title')" :width="480"
    @cancel="fileImportVisible = false">
    <div class="text-sm break-all mb-3">{{ fileImportTarget }}</div>
    <div v-if="isImportingFiles" role="status" aria-live="polite" class="text-sm">
      {{ $t('import_files.progress', { processed: fileImportProcessed, total: fileImportTotal }) }}
      <progress class="progress w-full mt-2" :value="fileImportProcessed" :max="fileImportTotal"></progress>
    </div>
    <div v-else class="text-sm mb-2">{{ $t('import_files.summary', { imported: fileImportSuccess, failed: fileImportErrors.length }) }}</div>
    <div v-if="fileImportErrors.length" class="max-h-64 overflow-y-auto text-xs text-error whitespace-pre-wrap break-all select-text">
      <div v-for="(error, index) in fileImportErrors" :key="index" class="mb-2">{{ error }}</div>
    </div>
  </ModalDialog>

  <!-- Drop overlay -->
  <div v-if="isDragOver && acceptDrops" class="drop-overlay">
    <div class="drop-overlay-content">
      <IconDownload class="w-16 h-16"/>
      <span>{{ $t('msgbox.drop_import.overlay') }}</span>
    </div>
  </div>

  <PrintImage ref="printImageView" />

  <!-- Pops a More-actions submenu parent's children (e.g. "Open in external
       app...") at the clicked toolbar button, reusing ContextMenu's submenu
       rendering and the same multi-select menu actions. The trigger is empty;
       it's opened at button coordinates by handleMoreActionMenu, and its popup
       teleports to <body>. -->
  <div class="hidden">
    <ContextMenu
      ref="moreActionMenuRef"
      :iconMenu="null"
      :menuItems="moreActionMenuItems"
    >
      <template #trigger><span></span></template>
    </ContextMenu>
  </div>
</template>

<script setup lang="ts">
import { cyclePanMode, PAN_MODE_LABEL_KEYS } from '@/common/panBeyondEdges';
import { toggleViewportLockCarry, toggleViewportLockMode } from '@/common/viewportLock';
import { getVisibleEditableMetadataFields } from '@/common/fileInfoFields';
import EditMetadataDialog from "@/components/EditMetadataDialog.vue";
import { externalDragKind, updateExternalDrag, resetExternalDrag, finishExternalDrag } from '@/common/externalDrag';
import { getExternalDropUris, getExternalHttpDropUrls, getExternalFileDropPaths, fileUrlToPath, hasExternalDropIntent } from '@/common/externalDrop';

import PrintImage from '@/components/PrintImage.vue';
import { defineAsyncComponent, ref, shallowRef, watch, computed, createVNode, onMounted, onBeforeUnmount, nextTick, render, markRaw } from 'vue';
import { emit as tauriEmit, listen } from '@tauri-apps/api/event';
import { invoke } from '@tauri-apps/api/core';
import { isWatchedFolder, samePath } from '@/common/autoRescan';
import { ask, open as openDialog } from '@tauri-apps/plugin-dialog';
import { WebviewWindow, getCurrentWebviewWindow, getAllWebviewWindows } from '@tauri-apps/api/webviewWindow';
import { PREVIEW_WINDOW_FOCUS_RESTORED } from '@/common/previewWindow';
import { useI18n } from 'vue-i18n';
import { syncUpscaledFlagsCount, upscaleResultPath } from '@/common/upscaleBadges';
import { upscalerConfigured } from '@/common/upscaler';
import { openUpscaleStudio } from '@/common/upscaleStudio';
import { useToast } from '@/common/toast';
import { useUIStore } from '@/stores/uiStore';
import { getAlbum, getAllAlbums, recountAlbum, getQueryCountAndSum, getQueryTimeLine, getQueryFiles, getFilesByIds, getGroupedQueryRows, getGroupedFilePosition, getGroupFileIds, getQueryFileIds, syncAlbumFolderMtimes, browsePrioritize, reconcileRawJpegPairs,
         getSmartQueryCountAndSum, getSmartQueryTimeLine, getSmartQueryFiles, getSmartGroupedQueryRows, getSmartGroupFileIds, getSmartQueryFileIds, getSmartQueryFilePosition,
         copyImages, renameFile, moveFile, moveFileOutsideLibrary, copyFile, withFileTransferBatch, batchDeleteFiles, getFileThumb, getFileThumbById, getFileThumbs, getFileInfo,
         setFileRotate, setFileFavorite, setFileRating, setFileCullingFlag, batchUpdateFileMetadata, getTagsForFile, searchSimilarImages, generateEmbedding,
         revealPath, getTagName, indexAlbum, listenIndexProgress, listenIndexFinished, setAlbumCover, setDesktopWallpaper,
         updateFileInfo, refreshFileInfo, changeVideoThumbnail, getSupportedFormatExtensions, importFiles, importUrl, importFileBytes, getDragPayload, moveFilesCustomOrder, resetCustomOrder, moveLibraryCustomOrder, resetLibraryCustomOrder, resetAlbumCustomOrder, importClipboard, addFileToDb, addJpegRestartMarkers, checkFileExists, checkFileAccessibility, cancelIndexing as cancelIndexingApi, selectFolder, getFacesForFile, listenFaceIndexProgress,
         openFilesWithApp, getAppConfig, getIndexRecoveryInfo, clearIndexRecoveryInfo, setLastSelectedItemIndex, setLastScrollTop,
         dedupDelete, getQueryFilePosition, getFolderSearchExcluded,
         listCollections, createCollection, addFilesToCollection, removeFilesFromCollection, getFileCollections, getCollectionCountAndSum, getCollectionFiles, getCollectionGroupedQueryRows, getCollectionGroupFileIds, getCollectionQueryFileIds, fetchFolder, isDirectoryAccessible, checkAlbumAccessibility, addTagToFile, saveXmpMetadata } from '@/common/api';
import { config, libConfig } from '@/common/config';
import { createThumbnailScheduler } from '@/common/thumbnailScheduler';
import {
  gridSizeFromPosition,
  gridSizePositionFromGridSize,
  normalizeGridSizePosition,
  thumbnailProfile,
} from '@/common/thumbnailProfiles';
import { toggleInfoTip } from '@/common/infoTip';
import { getShortcutLabel, matchesShortcut, ShortcutActionId, ShortcutPlatform, VIEW_BACKGROUND_SHORTCUTS } from '@/common/shortcuts';
import { getSmartTagById } from '@/common/smartTags';
import { handleVideoPlaybackShortcut, handleVideoEscapeShortcut } from '@/common/video';
import { clearFolderFileCounts, setFolderFileCount, getCountedFolderPaths } from '@/composables/useAlbumSelection';
import { createEmptyLibraryCounts } from '@/stores/libraryStore';
import { getAlbumScanState, getAlbumScanIcon, shouldAnimateAlbumScanIcon } from '@/common/scanStatus';
import { CULLING, DATE_SORT, GROUP, LIB_ITEM, RATE, SIDEBAR, SELECTED_THUMBNAIL_LIMIT, RIGHT_PANEL_MIN_WIDTH, PANEL_ANIMATION_MS, MONTAGE_MAX_PHOTOS, LARGE_BATCH_CONFIRM_THRESHOLD, EXTERNAL_OPEN_WARNING_THRESHOLD } from '@/common/constants';
import { isWin, isMac, isLinux, separator,
         formatFileSize, formatDate, getCalendarDateRange, formatFolderBreadcrumb, getThumbnailDataUrl, getAssetSrc, getPreviewUrl,
         getCachedThumbnailDataUrl,
         clearCachedThumbnailDataUrl,
         extractFileName, combineFileName, getFolderPath, getFolderName, getSelectOptions, 
         getCountryName, getMediaItemSize, shortenFilename, getSlideShowInterval, copyFilePaths, getClipboardItemPaths, getFullPath, normalizePathForCompare, isWithinRootPath, shouldUseBackendPreview, isPreviewOnlyDocument } from '@/common/utils';

import DropDownSelect from '@/components/DropDownSelect.vue';
import ProgressBar from '@/components/ProgressBar.vue';
import GridView  from '@/components/GridView.vue';
import BatchRenameDialog from '@/components/BatchRenameDialog.vue';
const PhotoMapView = defineAsyncComponent(() => import('@/components/PhotoMapView.vue'));
import ContextMenu from '@/components/ContextMenu.vue';
import { MAX_NATIVE_DRAG_FILES, createDragPreview, isWindowDragEdge, isNativeFileDragActive, isReturningNativeFileDrag, startNativeFileDrag } from '@/common/nativeDrag';
import { isOriginalStorageUnavailable, isOriginalUnavailable, setFileAccessibility, setFolderAccessibility, requiresOriginalAction } from '@/common/availability';
import { useFileMenuItems } from '@/common/fileMenu';
import Welcome from '@/components/Welcome.vue';
import MediaViewer from '@/components/MediaViewer.vue';
import MessageBox from '@/components/MessageBox.vue';
import ModalDialog from '@/components/ModalDialog.vue';
import RefreshFileInfoDialog from '@/components/RefreshFileInfoDialog.vue';
import ConvertDialog from '@/components/ConvertDialog.vue';
import { fileInfoRevision } from '@/common/fileInfoRefresh';
import IndexRecoveryDialog from '@/components/IndexRecoveryDialog.vue';
import MoveTo from '@/components/MoveTo.vue';
import TButton from '@/components/TButton.vue';
import WindowControls from '@/components/WindowControls.vue';
import TaggingDialog from '@/components/TaggingDialog.vue';
import AddToCollectionDialog from '@/components/AddToCollectionDialog.vue';
import ExternalAppsDialog from '@/components/ExternalAppsDialog.vue';
import FileInfo from '@/components/FileInfo.vue';
import Breadcrumb from '@/components/Breadcrumb.vue';
import DedupPane from '@/components/DedupPane.vue';
import FormatFilterItems from '@/components/FormatFilterItems.vue';
import RangeFilterItems from '@/components/RangeFilterItems.vue';
import { getAspectRatio } from '@/common/layout';
import SelectionPanel from '@/components/SelectionPanel.vue';
import FileConflictDialog from '@/components/FileConflictDialog.vue';
import ScrollBar from '@/components/ScrollBar.vue';
import SliderInput from '@/components/SliderInput.vue';
import StatusBar from '@/components/StatusBar.vue';

import {
  IconFolders,
  IconGroup,
  IconFiles,
  IconFolder,
  IconFolderCog,
  IconTag,
  IconBolt,
  IconLocation,
  IconCameraAperture,
  IconLeft,
  IconRight,
  IconSeparator,
  IconCard,
  IconTile,
  IconJustified,
  IconSparklesFilled,
  IconFilmstrip,
  IconMapDefault,
  IconMultiSelect,
  IconClose,
  IconInformation,
  IconSearch,
  IconPhotoSearch,
  IconPersonSearch,
  IconFolderSearch,
  IconCalendar,
  IconCalendarMonth,
  IconCalendarDay,
  IconArrowUp,
  IconArrowDown,
  IconDownload,
  IconPrev,
  IconAdd,
  IconFlag,
  IconFlagFilled,
  IconFlagOff,
  IconStar,
  IconStarFilled,
  IconSimilar,
  IconCamera,
  IconHeartFilled,
  IconOk,
  IconHistory,
  IconCollection,
  IconFileSearch,
  IconPerson,
  IconSortingAsc,
  IconSortingDesc,
  IconSortingShuffle,
  IconFilter,
  IconChevronsRight,
} from '@/common/icons';

const thumbnailPlaceholder = new URL('@/assets/images/image-file.png', import.meta.url).href;

const props = defineProps({
  titlebar: String,
  libraryEmpty: Boolean
});

/// i18n
const { locale, messages, t } = useI18n();
const localeMsg = computed(() => messages.value[locale.value] as any);
const uiStore = useUIStore();

const contentTitle = ref("");

const titleSegments = computed(() => {
  if (!contentTitle.value) return [];
  const parts = contentTitle.value.split(' > ');
  return parts.length > 1 ? parts : [contentTitle.value];
});

const titleBreadcrumbItems = computed(() =>
  titleSegments.value.map((label, index) => ({
    label,
    path: String(index),
  }))
);

function handleTitleBreadcrumbNavigate(path: string) {
  const segmentIndex = Number(path);
  if (!Number.isInteger(segmentIndex)) return;

  if (segmentIndex === titleSegments.value.length - 1) {
    handleTitleClick();
    return;
  }

  handleBreadcrumbClick(segmentIndex);
}

function handleBreadcrumbClick(segmentIndex: number) {
  if (tempViewMode.value === 'album') {
    const segments = titleSegments.value;
    if (segmentIndex < 0 || segmentIndex >= segments.length - 1) return;

    const currentPath = currentQueryParams.value.searchFolder || '';
    if (!currentPath) return;

    const pathParts = currentPath.split(separator);
    const levelsToGoUp = segments.length - 1 - segmentIndex;
    const targetPath = pathParts.slice(0, Math.max(0, pathParts.length - levelsToGoUp)).join(separator);

    if (!targetPath || targetPath === currentPath) return;

    // Update breadcrumb title immediately to reflect parent navigation in temp album mode.
    contentTitle.value = segments.slice(0, segmentIndex + 1).join(' > ');

    const requestId = ++currentContentRequestId;
    clearContentRows();
    totalFileCount.value = 0;
    totalFileSize.value = 0;
    scrollPosition.value = 0;
    selectedItemIndex.value = 0;
    if (gridViewRef.value) {
      gridViewRef.value.scrollToPosition(0);
    }

    getFileList({ searchFolder: targetPath }, requestId);
    return;
  }

  const sidebarIndex = config.main.sidebarIndex;

  // Location: segments navigate the country > region > place path
  if (sidebarIndex === SIDEBAR.LOCATION) {
    if (segmentIndex === 1) {
      libConfig.location.name = null;
    } else if (segmentIndex === 0) {
      // A null country code means a pre-hierarchy selection, where the first
      // segment is the region itself, so only the place can be dropped.
      if (libConfig.location.cc !== null) libConfig.location.admin1 = null;
      libConfig.location.name = null;
    }
    return;
  }

  // Camera: clicking parent segment navigates to make only
  if (sidebarIndex === SIDEBAR.CAMERA) {
    if (segmentIndex === 0) {
      if (!config.camera.isCamera) {
        (libConfig.camera as any).lensModel = null;
      } else {
        libConfig.camera.model = null;
      }
    }
    return;
  }

  // Album folders: navigate to parent folder
  if (sidebarIndex === SIDEBAR.ALBUM) {
    const segments = titleSegments.value;
    // The first segment is the album/folder root name.
    // Remaining segments are relative path components.
    // To navigate to segmentIndex, we rebuild the folder path.
    const currentPath = libConfig.album.folderPath || '';

    if (!currentPath) return;

    // Split the current path to reconstruct the target path
    const pathParts = currentPath.split(separator);
    // segments[0] = root folder name, segments[1..] = path parts after root
    // segmentIndex=0 means navigate to root, so we go up (segments.length - 1 - segmentIndex) levels
    const levelsToGoUp = segments.length - 1 - segmentIndex;
    const targetPath = pathParts.slice(0, pathParts.length - levelsToGoUp).join(separator);

    // Update title immediately for responsive UI, defer folderPath update to
    // the expand-album-folder event handler so folderId stays consistent.
    contentTitle.value = segments.slice(0, segmentIndex + 1).join(' > ');
    tauriEmit('expand-album-folder', { albumId: libConfig.album.id, folderPath: targetPath });
  }
}

// album's folder mode
const isCurrentFolderExcluded = ref(false);
const isCurrentFolderMissing = ref(false);

const showFolderFiles = computed(() =>
  Boolean(config.main.sidebarIndex === SIDEBAR.ALBUM && libConfig.album.id && libConfig.album.id > 0 && !libConfig.album.selected)
);

const scanProgressSession = ref(0);

// div elements
const contentRootRef = ref<HTMLElement | null>(null);
const contentViewDiv = ref<HTMLDivElement | null>(null);
const gridViewDiv = ref<HTMLDivElement | null>(null);
const isContentHovered = ref(false);

// file list
const fileList = ref<any[]>([]);
const contentReady = ref(false);  // true after current view's content has loaded (empty or not), reset on navigation
const groupedRows = ref<any[]>([]);
const totalFileCount = ref(0);    // total files' count
const totalRowCount = ref(0);     // total render rows' count (group headers + files)
const totalFileSize = ref(0);     // total files' size

const selectedItemIndex = ref(-1);
let pendingInitialSelectedIndex = -1;
let pendingInitialScrollTop = 0;
// Rows of an Albums view must belong to the open album; drops rows that leaked in from a
// previously shown album through a late response.
function rowBelongsToCurrentView(file: any): boolean {
  if (!file || config.main.sidebarIndex !== SIDEBAR.ALBUM || libConfig.activePane === 'collection') return true;
  if (tempViewMode.value !== 'none' || !libConfig.album.id || libConfig.album.id <= 0) return true;
  const albumId = Number(file.album_id || 0);
  if (albumId <= 0 || albumId === Number(libConfig.album.id)) return true;
  // An album can contain another album (a subfolder added on its own): the parent's list includes those
  // files, and their rows carry the nested album's id. Dropping them left permanent empty slots.
  const folder = libConfig.album.selected ? '' : String(libConfig.album.folderPath || '');
  if (!folder || !file.file_path) return true;
  const norm = (v: string) => v.replace(/\\/g, '/').replace(/\/+$/, '').toLowerCase();
  return norm(String(file.file_path || '')).startsWith(norm(folder) + '/');
}
// Per-album and per-Library-item remembered selection + scroll (localStorage; survives restarts).
const ALBUM_STATE_KEY = 'lap.albumViewState.v1';
const ALBUM_STATE_MAX = 400;
let albumStateSaveKey: string | null = null;
let albumStateTimer: any = null;
let pendingAlbumRestore: { key: string; scrollTop: number; offset?: number } | null = null;
function currentAlbumStateKey(): string | null {
  // Library items (All files, Favorites, each rating, ...) remember their position too.
  if (config.main.sidebarIndex === SIDEBAR.LIBRARY && libConfig.activePane !== 'collection') {
    const item = (libConfig.library as any).item;
    if (!item || item === LIB_ITEM.SUBJECTS) return null;
    const sub = item === LIB_ITEM.RATINGS ? libConfig.rating.item
      : item === LIB_ITEM.CULLING ? libConfig.culling.item : '';
    return [libConfig._libraryId, 'library', item, sub ?? ''].join('|');
  }
  if (config.main.sidebarIndex !== SIDEBAR.ALBUM) return null;
  if (!libConfig.album.id || libConfig.album.id <= 0) return null;
  // folderId is not known yet right after a restart, so the key uses only stable values.
  return [libConfig._libraryId, libConfig.album.id, libConfig.album.selected ? '' : (libConfig.album.folderPath || '')].join('|');
}
function readAlbumStates(): Record<string, any> {
  try { return JSON.parse(localStorage.getItem(ALBUM_STATE_KEY) || '{}') || {}; } catch { return {}; }
}
function applyScrollAnchorActive() { return !!scrollAnchor && Date.now() <= scrollAnchor.until; }
function saveAlbumStateSoon() {
  if (albumStateTimer) clearTimeout(albumStateTimer);
  albumStateTimer = setTimeout(() => {
    albumStateTimer = null;
    const key = currentAlbumStateKey();
    if (!key || key !== albumStateSaveKey || tempViewMode.value !== 'none' || scrollGuardTop > 0 || applyScrollAnchorActive()) return;
    if (!contentReady.value || isLoading.value || pendingFocusedFileId || pendingAlbumRestore) return;
    const fileId = Number(fileList.value[selectedItemIndex.value]?.id || 0);
    if (fileId <= 0) return;
    const scrollTop = Number(gridViewRef.value?.getScrollTop() ?? 0) || 0;
    const itemTop = gridViewRef.value?.getItemTop?.(selectedItemIndex.value);
    const offset = typeof itemTop === 'number' && itemTop >= 0 ? itemTop - scrollTop : undefined;
    try {
      const all = readAlbumStates();
      delete all[key];
      all[key] = { fileId, scrollTop, offset };
      const keys = Object.keys(all);
      for (const k of keys.slice(0, Math.max(0, keys.length - ALBUM_STATE_MAX))) delete all[k];
      localStorage.setItem(ALBUM_STATE_KEY, JSON.stringify(all));
    } catch { /* storage unavailable */ }
  }, 500);
}
function enableAlbumStateSaveSoon() {
  const key = currentAlbumStateKey();
  setTimeout(() => {
    if (key && key === currentAlbumStateKey()) albumStateSaveKey = key;
  }, 900);
}
let scrollSaveTimer: any = null;
// After a restart, the list may reload and reset the grid to the top. While this guard
// is active the saved scroll is re-applied and not overwritten; user input ends it.
let scrollGuardTop = 0;
let scrollGuardUntil = 0;
// Anchor restore: keep a file at the same offset from the viewport top while the layout settles.
type ScrollAnchor = { key: string; index: number; offset: number; until: number; hardUntil: number; revealAt: number; lastTop: number; lastChange: number };
let scrollAnchor: ScrollAnchor | null = null;
let scrollAnchorTimer: any = null;
// True while the grid is being positioned after a restart/switch; the grid is hidden then so
// the user does not watch it sweep through the list while the layout grows.
const scrollRestoring = ref(false);
function finishScrollAnchor() {
  scrollAnchor = null;
  scrollRestoring.value = false;
  if (scrollAnchorTimer) { clearInterval(scrollAnchorTimer); scrollAnchorTimer = null; }
}
function startScrollAnchor(key: string, index: number, offset: number) {
  const now = Date.now();
  scrollAnchor = { key, index, offset, until: now + 3000, hardUntil: now + 30000, revealAt: now + 10000, lastTop: -1, lastChange: now };
  scrollRestoring.value = true;
  if (scrollAnchorTimer) clearInterval(scrollAnchorTimer);
  scrollAnchorTimer = setInterval(() => { applyScrollAnchor(); }, 120);
  applyScrollAnchor();
}
function applyScrollAnchor(): boolean {
  const a = scrollAnchor;
  if (!a) return false;
  const now = Date.now();
  if (now > a.until || now > a.hardUntil || a.key !== currentAlbumStateKey()) { finishScrollAnchor(); return false; }
  const grid = gridViewRef.value;
  const top = grid?.getItemTop?.(a.index);
  if (grid && typeof top === 'number' && top >= 0) {
    // The item's position keeps changing while rows above it are still being laid out;
    // keep following it until it has been stable for a moment.
    if (Math.abs(top - a.lastTop) > 1) {
      a.lastTop = top;
      a.lastChange = now;
      a.until = Math.min(a.hardUntil, Math.max(a.until, now + 3000));
    }
    const target = Math.max(0, top - a.offset);
    if (Math.abs(grid.getScrollTop() - target) > 1) grid.scrollToPosition(target);
    if (scrollRestoring.value && now - a.lastChange > 700) scrollRestoring.value = false;
  }
  if (scrollRestoring.value && now > a.revealAt) scrollRestoring.value = false;
  return true;
}
function endScrollGuard() { scrollGuardTop = 0; if (scrollAnchor) finishScrollAnchor(); }
function reapplyScrollGuard(current: number) {
  if (scrollGuardTop <= 0) return false;
  if (Date.now() > scrollGuardUntil) { scrollGuardTop = 0; return false; }
  if (current < scrollGuardTop - 2) gridViewRef.value?.scrollToPosition(scrollGuardTop);
  return true;
}
let hasRestoredInitialSelection = false;

// mutil select mode
const selectMode = ref(false);
const selectionPanelOpen = ref(false);
watch(selectMode, (active) => { if (!active) selectionPanelOpen.value = false; }, { flush: 'sync' });
const selectedCount = ref(0);
const selectedSize = ref(0);  // selected files size
const selectionChunkSize = computed(() => Number(config.main?.selectionChunkSize) || 200);
const isRealFileItem = (item: any) => !!item && !item.isPlaceholder && typeof item.id === 'number';
const isPendingFileItem = (item: any) => !item || item.isPlaceholder;

function createVirtualFileSlots(count: number) {
  return new Array(Math.max(0, Number(count || 0))).fill(null);
}
const isGroupRow = (item: any) => item?.type === 'group';
const isItemRow = (item: any) => item?.type === 'item';
const selectedFileIds = markRaw(new Set<number>());
const selectionVersion = ref(0);
const selectedFilesVersion = ref(0);
const selectionPreviewFiles = ref<any[]>([]);

let selectionPreviewRequestId = 0;
type SelectionRestoreState = {
  selectedIds: Set<number>;
  selectedSizes: Map<number, number>;
  selectedSize: number;
  viewportFileId: number;
  fallbackFileId: number;
};
let pendingSelectionRestore: SelectionRestoreState | null = null;
let isRestoringSelection = false;
let pendingFocusedFileId: number | null = null;
let isRestoringFocusedFile = false;
const setItemSelected = (index: number, selected: boolean) => {
  if (index < 0 || index >= fileList.value.length) return;
  if (!fileList.value[index] && !ensureGroupedFileAtIndex(index)) return;
  const item = fileList.value[index];
  if (!item) return;
  const fileId = Number(item?.id || 0);
  const previous = fileId > 0 ? selectedFileIds.has(fileId) : Boolean(item?.isSelected);
  if (previous === selected) {
    item.isSelected = selected;
    return;
  }
  item.isSelected = selected;
  if (fileId > 0) {
    if (selected) selectedFileIds.add(fileId);
    else selectedFileIds.delete(fileId);
  }
  applySelectionDelta(item, selected ? 1 : -1);
};
const getActionableSelectedItems = () =>
  fileList.value.filter(item => isRealFileItem(item) && (item.isSelected || selectedFileIds.has(Number(item.id))));
const selectedFiles = computed(() => {
  selectedFilesVersion.value;
  return selectMode.value ? getActionableSelectedItems() : [];
});

async function refreshSelectionPanelPreviews() {
  const requestId = ++selectionPreviewRequestId;
  if (!selectMode.value || selectedFileIds.size === 0) {
    selectionPreviewFiles.value = [];
    return;
  }

  const previewIds = Array.from(selectedFileIds).slice(0, SELECTED_THUMBNAIL_LIMIT);
  const filesById = new Map(getActionableSelectedItems().map(file => [Number(file.id), file]));
  const missingIds = previewIds.filter(id => !filesById.has(id));
  if (missingIds.length > 0) {
    const fetchedFiles = await getFilesByIds(missingIds);
    if (requestId !== selectionPreviewRequestId) return;
    for (const file of fetchedFiles || []) {
      const fileId = Number(file?.id || 0);
      if (fileId > 0) filesById.set(fileId, file);
    }
  }

  const previews = previewIds.map(id => filesById.get(id)).filter(Boolean);
  if (requestId !== selectionPreviewRequestId) return;
  selectionPreviewFiles.value = previews;
  await getFileListThumb(previews, { viewportBound: false });
}

watch([selectMode, selectedFilesVersion], () => {
  void refreshSelectionPanelPreviews();
});
const getMediaKind = (items: any[]): 'image' | 'video' | 'mixed' | 'empty' => {
  let hasImage = false;
  let hasVideo = false;
  for (const item of items) {
    if (item?.file_type === 1 || item?.file_type === 3) hasImage = true;
    else if (item?.file_type === 2) hasVideo = true;
    if (hasImage && hasVideo) return 'mixed';
  }
  if (hasImage) return 'image';
  if (hasVideo) return 'video';
  return 'empty';
};
const selectionMediaKind = computed(() => getMediaKind(selectedFiles.value));
type ImageViewerSession =
  | { mode: 'normal' }
  | { mode: 'compare'; files: any[] };

// A comparison window owns a snapshot of the selected files. Background content
// refreshes must not replace that source with the live file list.
const imageViewerSession = ref<ImageViewerSession>({ mode: 'normal' });
// True while the separate image viewer window exists, so selection changes can
// push updates without an async window lookup when no viewer is open.
const isImageViewerWindowOpen = ref(false);

// Auto-hide of the top bar + status bar (Settings). The bars float over the content
// when revealed, so showing/hiding never relayouts the grid.
// Custom background of the content area, top bar and status bar (Card style only).
const cardBgStyle = computed(() => (
  config.settings.grid.style === 0 && config.settings.grid.cardBgEnabled && config.settings.grid.cardBgColor
    ? { backgroundColor: config.settings.grid.cardBgColor }
    : undefined
));
const barsRevealed = ref(false);
const topOffsetClass = computed(() => (config.settings.autoHideBars ? 'mt-0' : 'mt-[2.375rem]'));
const layoutStatusBar = computed(() => !!config.settings.showStatusBar && !config.settings.autoHideBars);
const barsHiddenNow = computed(() => !!config.settings.autoHideBars && !barsRevealed.value);
const BAR_REVEAL_EDGE_PX = 8;
const BARS_HIDE_DELAY_MS = 400;
let barsHideTimer: ReturnType<typeof setTimeout> | null = null;
function cancelBarsHide() {
  if (barsHideTimer) { clearTimeout(barsHideTimer); barsHideTimer = null; }
}
// Menus, dropdowns and dialogs are teleported to <body>; while one is open the bars must stay.
function hasOpenPopup(): boolean {
  return !!document.body.querySelector(':scope > .menu, :scope > .fixed:not(.pointer-events-none)');
}
function onBarsMouseMove(event: MouseEvent) {
  if (!config.settings.autoHideBars) return;
  const scale = Number(config.settings.scale || 1);
  if (!barsRevealed.value) {
    if (event.clientY <= BAR_REVEAL_EDGE_PX * scale) barsRevealed.value = true;
    return;
  }
  if (barsPinned) return;
  const inBarZone = event.clientY <= 56 * scale || event.clientY >= window.innerHeight - 40 * scale;
  if (inBarZone || hasOpenPopup()) {
    cancelBarsHide();
    return;
  }
  if (!barsHideTimer) {
    barsHideTimer = setTimeout(() => {
      barsHideTimer = null;
      if (!barsPinned && !hasOpenPopup()) barsRevealed.value = false;
    }, BARS_HIDE_DELAY_MS);
  }
}
// A maximized/fullscreen window can have an invisible resize border along the top edge where the
// page gets no mouse events; the pointer then leaves the page near the top, which also reveals the bars.
function onBarsMouseLeave(event: MouseEvent) {
  if (!config.settings.autoHideBars || barsRevealed.value) return;
  const scale = Number(config.settings.scale || 1);
  if (event.clientY <= (BAR_REVEAL_EDGE_PX + 8) * scale) barsRevealed.value = true;
}
let barsPinned = false; // revealed with the keyboard: stays until S is pressed again
function toggleBarsByKey() {
  cancelBarsHide();
  if (!config.settings.autoHideBars) return;
  barsPinned = !barsRevealed.value;
  barsRevealed.value = barsPinned;
}
watch(() => config.settings.autoHideBars, () => { cancelBarsHide(); barsRevealed.value = false; barsPinned = false; });
onMounted(() => {
  window.addEventListener('mousemove', onBarsMouseMove);
  document.documentElement.addEventListener('mouseleave', onBarsMouseLeave);
});
onBeforeUnmount(() => {
  window.removeEventListener('mousemove', onBarsMouseMove);
  document.documentElement.removeEventListener('mouseleave', onBarsMouseLeave);
  cancelBarsHide();
});

// ---- the list of an image viewer ---------------------------------------------------------------------------------
// A viewer opened from a list keeps that list: when the main window switches to another album or Library item, the
// viewer goes on with the photos of the list it was opened from (not with the photo of the same number in the new one).
// While the main window shows the list of the viewer, the viewer follows it as before (selection, changes of the list).
type ViewerBinding = {
  key: string;                                 // which list the main window showed when the viewer was opened
  getIds: () => Promise<any>;                  // the ids of that list in its order (asked only when the list is left)
  ids: number[] | null;
  idsPromise: Promise<number[] | null> | null;
  items: Map<number, any>;
  lastId: number;                              // the photo the viewer shows (left pane) and its number in the list
  lastIndex: number;
  verified: boolean;
};
const viewerBindings = new Map<string, ViewerBinding>();

function currentListKey(): string {
  try {
    return JSON.stringify([
      libConfig._libraryId, currentQuerySource.value, currentCollectionId.value, getGroupingQueryParams(),
      currentSmartQueryParams.value ?? null, groupedModeActive.value,
      currentQuerySource.value === 'search' ? currentSearchFileIds.value.length : 0,
    ]);
  } catch {
    return `request-${currentContentRequestId}`;
  }
}

// The query of the list shown now, to ask for its ids later when the main window shows something else.
function captureQueryIdsGetter(): () => Promise<any> {
  const source = currentQuerySource.value;
  const collectionId = currentCollectionId.value;
  const smart = source === 'smart' && !!currentSmartQueryParams.value;
  let params: any = getGroupingQueryParams();
  try { params = JSON.parse(JSON.stringify(params)); } catch { /* the shallow copy stays */ }
  const searchIds = source === 'search' ? [...currentSearchFileIds.value] : [];
  return () => {
    if (source === 'search') return Promise.resolve(searchIds);
    if (source === 'collection' && collectionId) return getCollectionQueryFileIds(collectionId, params);
    if (smart) return getSmartQueryFileIds(params);
    return getQueryFileIds(params);
  };
}

function bindViewerList(label: string) {
  viewerBindings.set(label, {
    key: currentListKey(), getIds: captureQueryIdsGetter(), ids: null, idsPromise: null, items: new Map(),
    lastId: 0, lastIndex: -1, verified: false,
  });
}

function isViewerDetached(label: string) {
  const binding = viewerBindings.get(label);
  return !!binding && binding.key !== currentListKey();
}

function noteViewerShows(label: string, fileId: number, index: number) {
  const binding = viewerBindings.get(label);
  if (!binding) return;
  binding.lastId = Number(fileId) || 0;
  binding.lastIndex = index;
  if (binding.key === currentListKey()) {
    // the viewer follows the list of the main window again: forget what was loaded for the time it was away
    binding.ids = null;
    binding.idsPromise = null;
    binding.items.clear();
    binding.verified = false;
  }
}

function loadDetachedIds(binding: ViewerBinding): Promise<number[] | null> {
  if (!binding.idsPromise) {
    binding.idsPromise = binding.getIds().then((result: any) => {
      if (!Array.isArray(result)) { binding.idsPromise = null; return null; }
      binding.ids = result.map(Number);
      return binding.ids;
    }).catch(() => { binding.idsPromise = null; return null; });
  }
  return binding.idsPromise;
}

// The answer to a viewer asking for the photo at `requestIndex` of its own list (the main window shows another one).
async function answerDetachedRequest(label: string, binding: ViewerBinding, requestIndex: number, pane: string) {
  const ids = await loadDetachedIds(binding);
  if (!ids || viewerBindings.get(label) !== binding) return;
  const imageWindow = await WebviewWindow.getByLabel(label);
  if (!imageWindow) return;
  const direction = binding.lastIndex >= 0 && requestIndex < binding.lastIndex ? -1 : 1;
  let index = requestIndex;
  if (!binding.verified) {
    binding.verified = true;
    // the first answer from the list the viewer was left with: go on from the photo it shows, also when the order differs
    if (binding.lastId > 0 && binding.lastIndex >= 0 && ids[binding.lastIndex] !== binding.lastId) {
      const position = ids.indexOf(binding.lastId);
      if (position >= 0) index = requestIndex + (position - binding.lastIndex);
    }
  }
  if (ids.length === 0 || index < 0 || index >= ids.length) return;
  const wanted: number[] = [];
  for (let i = index - PRELOAD_BEHIND; i <= index + PRELOAD_AHEAD; i++) {
    if (i >= 0 && i < ids.length && !binding.items.has(ids[i])) wanted.push(ids[i]);
  }
  if (wanted.length) {
    const rows = await getFilesByIds(wanted);
    for (const row of Array.isArray(rows) ? rows : []) binding.items.set(Number(row.id), row);
    if (viewerBindings.get(label) !== binding) return;
  }
  const near: Record<number, any> = {};
  for (let i = index - PRELOAD_BEHIND; i <= index + PRELOAD_AHEAD; i++) {
    if (i >= 0 && i < ids.length) near[i] = binding.items.get(ids[i]);
  }
  // a photo that is gone from the library is skipped
  while (index >= 0 && index < ids.length && !isRealFileItem(near[index]) && Math.abs(index - requestIndex) <= PRELOAD_AHEAD) {
    index += direction;
  }
  const file = near[index];
  if (!isRealFileItem(file)) return;
  const next = near[index + 1];
  imageWindow.emit('update-img', {
    targetLabel: imageWindow.label,
    fileId: file.id,
    fileIndex: index,
    fileCount: ids.length,
    nextFilePath: isRealFileItem(next) && next.file_type === 1 ? next.file_path : '',
    neighborFilePaths: getNeighborImagePaths(index, near as any),
    pane,
    detached: true,
  });
  if (pane === 'left') {
    binding.lastId = Number(file.id);
    binding.lastIndex = index;
  }
}

// Deleted photos leave the lists of the viewers that were left with them, and the viewer moves to the next photo.
function pruneDetachedViewers(fileIds: number[]) {
  if (viewerBindings.size === 0) return;
  const deleted = new Set(fileIds.map(Number));
  const key = currentListKey();
  for (const [label, binding] of viewerBindings) {
    for (const id of deleted) binding.items.delete(id);
    if (binding.key === key || !binding.ids || !binding.ids.some(id => deleted.has(id))) continue;
    const shownDeleted = deleted.has(binding.lastId);
    const shownIndex = Math.max(binding.lastIndex, 0);
    binding.ids = binding.ids.filter(id => !deleted.has(id));
    binding.idsPromise = Promise.resolve(binding.ids);
    binding.verified = true;
    if (binding.ids.length === 0) {
      void WebviewWindow.getByLabel(label).then(win => win?.emit('update-img', {
        targetLabel: win.label, fileId: 0, fileIndex: -1, fileCount: 0, nextFilePath: '', pane: 'left', detached: true,
      }));
      continue;
    }
    let target = shownDeleted ? shownIndex : binding.ids.indexOf(binding.lastId);
    if (target < 0) target = shownIndex;
    void answerDetachedRequest(label, binding, Math.min(target, binding.ids.length - 1), 'left');
  }
}

function removeDeletedFilesFromImageViewerSession(fileIds: number[]) {
  pruneDetachedViewers(fileIds);
  const session = imageViewerSession.value;
  if (session.mode !== 'compare') return undefined;
  const deletedIds = new Set(fileIds);
  const files = session.files.filter(file => !deletedIds.has(Number(file.id)));
  if (files.length === session.files.length) return undefined;
  imageViewerSession.value = {
    ...session,
    files,
  };
  return files.length;
}

// JPEG converter dialog (Ctrl+Shift+F / file menu): the focused photo, or every selected one in select mode.
const convertTarget = ref<{ files: Array<{ filePath: string; fileName: string; folderId: number }> } | null>(null);

async function openConvertDialog() {
  if (convertTarget.value) return;
  const isConvertible = (file: any) =>
    isRealFileItem(file) && (file.file_type === 1 || file.file_type === 3) && !!file.file_path;
  let candidates: any[] = [];
  if (selectMode.value && selectedCount.value > 0) {
    const items = await getActionableSelectedItemsForAction();
    if (!items) return;
    candidates = items;
  } else {
    candidates = [fileList.value[selectedItemIndex.value]];
  }
  const files = candidates.filter(isConvertible).map((file: any) => ({
    filePath: String(file.file_path),
    fileName: String(file.name || file.file_path),
    folderId: Number(file.folder_id || 0),
  }));
  if (files.length === 0 || convertTarget.value) return;
  convertTarget.value = { files };
}

// Lossless: insert restart markers into the focused / selected JPEG files (in place).
async function addRestartMarkersToSelection() {
  const isJpeg = (file: any) =>
    isRealFileItem(file) && file.file_type === 1 && /\.(jpe?g|jpe|jfif?)$/i.test(String(file.file_path || ''));
  let candidates: any[] = [];
  if (selectMode.value && selectedCount.value > 0) {
    const items = await getActionableSelectedItemsForAction();
    if (!items) return;
    candidates = items;
  } else {
    candidates = [fileList.value[selectedItemIndex.value]];
  }
  const files = candidates.filter(isJpeg);
  if (files.length === 0) {
    toast.warning(t('restart_markers.no_jpeg'));
    return;
  }
  if (!await requireOriginalFiles(files)) return;
  const libraryId = libConfig._libraryId;
  let added = 0;
  let already = 0;
  let progressive = 0;
  let failed = 0;
  for (const file of files) {
    try {
      const status = await addJpegRestartMarkers(String(file.file_path));
      if (status === 0) {
        added++;
        const updated = await updateFileInfo(file.id, file.file_path);
        if (updated && libraryId === libConfig._libraryId) Object.assign(file, updated);
      } else if (status === 1) {
        already++;
      } else {
        progressive++;
      }
    } catch (error) {
      console.error('Failed to add restart markers:', error);
      failed++;
    }
  }
  if (libraryId !== libConfig._libraryId) return;
  if (added > 0) {
    refreshFileGeometryLayout();
    fileInfoRevision.value++;
  }
  const skipped = already + progressive;
  if (added > 0) {
    toast.success(t('restart_markers.added', { count: added.toLocaleString() })
      + (skipped > 0 ? ' ' + t('restart_markers.skipped', { count: skipped.toLocaleString() }) : ''));
  } else if (skipped > 0 && failed === 0) {
    toast.warning(t(progressive > 0 && already === 0 ? 'restart_markers.progressive' : 'restart_markers.already'));
  }
  if (failed > 0) toast.error(t('restart_markers.failed', { count: failed.toLocaleString() }));
}

async function onConvertSaved(savedPath: string) {
  const name = String(savedPath).split(/[\\/]/).pop() || savedPath;
  try {
    await indexAndInsertSavedFile(savedPath);
  } catch (error) {
    console.error('Failed to add the converted JPEG to the library:', error);
  }
  toast.success(t('convert.saved', { name }));
}

async function onConvertBatchDone(result: { saved: Array<{ path: string; folderId: number }>; failed: number }) {
  let indexed = 0;
  const folders = new Set<string>();
  for (const item of result.saved) {
    try {
      if (item.folderId > 0 && await addFileToDb(item.folderId, item.path)) {
        indexed++;
        folders.add(String(item.path).replace(/[\\/][^\\/]*$/, ''));
      }
    } catch (error) {
      console.error('Failed to add the converted JPEG to the library:', item.path, error);
    }
  }
  if (indexed > 0) {
    try {
      await refreshFolderSidebarCounts(Array.from(folders));
      await refreshLibraryTotalCount();
    } catch (error) {
      console.error('Failed to refresh counts after conversion:', error);
    }
    rememberFocusedFileForPresentationRefresh();
    pendingRestoreScrollTop.value = gridViewRef.value?.getScrollTop() ?? null;
    await updateContent(true);
  }
  if (result.saved.length > 0) toast.success(t('convert.batch_done', { count: result.saved.length }));
  if (result.failed > 0) toast.error(t('convert.batch_failed', { count: result.failed }));
}

const fileRefreshSelection = ref<{ ids: number[]; libraryId: string; requestId: number; groupSizes: Map<string, number> } | null>(null);
function startSelectedFileRefresh() {
  if (fileRefreshSelection.value || selectedFileIds.size === 0) return;
  fileRefreshSelection.value = {
    ids: Array.from(selectedFileIds), libraryId: libConfig._libraryId, requestId: currentContentRequestId,
    groupSizes: new Map(Array.from(groupMetaMap, ([id, meta]) => [id, meta.size])),
  };
}
async function finishSelectedFileRefresh(results: Array<{ file: any; size_delta: number; skipped: boolean }>) {
  const selection = fileRefreshSelection.value;
  if (!selection || selection.libraryId !== libConfig._libraryId || results.length === 0) return;
  // A cloud-only original can stay unread while its local XMP was imported.
  // Apply those metadata values without regenerating/downloading thumbnails.
  if (selection.requestId === currentContentRequestId) {
    const skipped = new Map(results.filter(result => result.skipped).map(result => [Number(result.file.id), result.file]));
    for (const file of fileList.value) {
      const updated = skipped.get(Number(file?.id));
      if (updated) Object.assign(file, updated);
    }
    refreshFileGeometryLayout();
  }
  fileInfoRevision.value++;
  void tauriEmit('tags-changed');
  results = results.filter(result => !result.skipped);
  if (!results.length) return;
  for (const { file } of results) clearCachedThumbnailDataUrl(file.id, config.settings.thumbnailSize);
  if (selection.requestId !== currentContentRequestId) return;
  const scrollTop = gridViewRef.value?.getScrollTop();
  const loadedFiles = new Map(fileList.value.filter(isRealFileItem).map(file => [Number(file.id), file]));
  const refreshedFiles: any[] = [];
  const groupDeltas = new Map<string, number>();
  for (const { file: updated, size_delta } of results) {
    totalFileSize.value += size_delta;
    selectedSize.value += size_delta;
    const groupId = fileIdToGroupId.get(Number(updated.id));
    if (groupId) {
      groupDeltas.set(groupId, (groupDeltas.get(groupId) || 0) + size_delta);
    }
    const file = loadedFiles.get(Number(updated.id));
    if (!file) continue;
    Object.assign(file, updated, { rawThumbnailStale: true });
    refreshedFiles.push(file);
  }
  refreshFileGeometryLayout();
  for (const [groupId, delta] of groupDeltas) {
    const meta = groupMetaMap.get(groupId);
    if (meta) meta.size = (selection.groupSizes.get(groupId) ?? meta.size) + delta;
  }
  for (const group of [...groupedTimelineGroups.value, ...groupedRows.value.filter(isGroupRow)]) {
    const id = String(group.groupId || group.group_id);
    if (groupDeltas.has(id)) group.size = groupMetaMap.get(id)?.size ?? group.size;
  }
  if (groupDeltas.size > 0) {
    const sizes = { ...groupSelectedSizeMap.value };
    for (const [id, delta] of groupDeltas) sizes[id] = Math.max(0, Number(sizes[id] || 0) + delta);
    groupSelectedSizeMap.value = sizes;
  }
  syncSelectionVersions();
  await nextTick();
  if (selection.libraryId !== libConfig._libraryId || selection.requestId !== currentContentRequestId) return;
  if (scrollTop !== undefined) gridViewRef.value?.scrollToPosition(scrollTop);
  await getFileListThumb(refreshedFiles, { bustCache: true, viewportBound: false });
}

const selectionAccessFiles = ref<any[]>([]);
const selectionAccessPending = ref(false);
const selectionHasUnavailable = computed(() => selectionAccessPending.value
  || selectionAccessFiles.value.some(isOriginalUnavailable)
  || getActionableSelectedItems().some(isOriginalUnavailable));
const selectionHasCloudOnly = computed(() => selectionAccessPending.value
  || selectionAccessFiles.value.some(file => file.cloud_only)
  || getActionableSelectedItems().some(file => file.cloud_only));
const CLIPBOARD_SELECTION_LIMIT = 10;
const clipboardSelection = computed(() => {
  const files = selectedFiles.value.slice(0, CLIPBOARD_SELECTION_LIMIT);
  const loadedIds = new Set(files.map(file => Number(file.id)));
  const missingIds: number[] = [];
  for (const id of selectedFileIds) {
    if (files.length + missingIds.length >= CLIPBOARD_SELECTION_LIMIT) break;
    if (!loadedIds.has(id)) missingIds.push(id);
  }
  return { files, missingIds };
});
const selectionStorageUnavailable = computed(() =>
  clipboardSelection.value.files.some(isOriginalStorageUnavailable));
let selectionAccessRequest = 0;
let selectionAccessTimer: ReturnType<typeof setTimeout> | null = null;
watch([selectMode, selectedFilesVersion, () => libConfig._libraryId], () => {
  const request = ++selectionAccessRequest;
  if (selectionAccessTimer) clearTimeout(selectionAccessTimer);
  selectionAccessFiles.value = [];
  const ids = Array.from(selectedFileIds);
  selectionAccessPending.value = selectMode.value && ids.length > getActionableSelectedItems().length;
  if (!selectionAccessPending.value) return;
  const libraryId = libConfig._libraryId;
  selectionAccessTimer = setTimeout(async () => {
    const states: any[] = [];
    for (let i = 0; i < ids.length; i += 500) {
      const files = await getFilesByIds(ids.slice(i, i + 500));
      if (request !== selectionAccessRequest || libraryId !== libConfig._libraryId) return;
      if (!files || files.length !== Math.min(500, ids.length - i)) {
        selectionAccessPending.value = false;
        return;
      }
      for (const file of files) states.push({ album_id: file.album_id, album_accessible: file.album_accessible, file_path: file.file_path, cloud_only: file.cloud_only });
    }
    selectionAccessFiles.value = states;
    selectionAccessPending.value = false;
  }, 100);
});

const selectionMenuItems = useFileMenuItems(
  ref<any>(null),
  localeMsg,
  isMac,
  t,
  // Selection-menu actions act on the whole selection, never a single index.
  (action: string) => handleItemAction({ action, index: -1 }),
  {
    selectMode: ref(true),
    selectionMediaKind,
    selectionFirstFavorite: computed(() => Boolean(selectedFiles.value[0]?.is_favorite)),
    selectionCount: selectedCount,
    selectionHasUnavailable,
    selectionStorageUnavailable,
    selectionHasCloudOnly,
    selectionInCollection: computed(() => currentQuerySource.value === 'collection'),
  },
);

const moreActionMenuRef = ref<InstanceType<typeof ContextMenu> | null>(null);
const moreActionMenuItems = ref<any[] | (() => Promise<any[]>)>([]);

function handleSelectionContextMenu(index: number, event: MouseEvent) {
  if (!selectMode.value || uiStore.inputStack.length > 0) return;
  const openMenu = () => {
    if (!selectMode.value) return;
    const file = fileList.value[index];
    if (!isRealFileItem(file)) return;
    if (!selectedFileIds.has(Number(file.id))) {
      selectNoneInCurrentList();
      setItemSelected(index, true);
    }
    selectedItemIndex.value = index;
    moreActionMenuItems.value = async () => {
      const libraryId = libConfig._libraryId;
      const selectionVersion = selectedFilesVersion.value;
      const files = await getSelectedItemsForClipboard(false);
      if (!selectMode.value || libraryId !== libConfig._libraryId
        || selectionVersion !== selectedFilesVersion.value) return [];

      const clipboardUnavailable = !files || files.some(isOriginalStorageUnavailable);
      return selectionMenuItems.value.map(item => item.action?.actionName === 'copy'
        ? { ...item, disabled: item.disabled || clipboardUnavailable }
        : item);
    };
    void nextTick(() => moreActionMenuRef.value?.open?.(event.clientX, event.clientY));
  };
  if (index === selectedItemIndex.value) openMenu();
  else checkUnsavedChanges(openMenu);
}
// Opens a More-actions submenu parent's children (e.g. "Open in external
// app...") at the clicked toolbar button, reusing ContextMenu's submenu
// rendering and the same multi-select menu actions.
function handleMoreActionMenu(item: any, event: MouseEvent) {
  const children = item?.children;
  if (!Array.isArray(children) || children.length === 0) return;
  moreActionMenuItems.value = children;
  const rect = (event.currentTarget as HTMLElement | null)?.getBoundingClientRect();
  const x = rect ? rect.left : event.clientX;
  const y = rect ? rect.bottom : event.clientY;
  // Let the bound menuItems prop flush to the child before it measures/opens.
  void nextTick(() => moreActionMenuRef.value?.open?.(x, y));
}

const groupedModeActive = ref(false);
const selectedFolderHasChildren = ref(true);
const gridRows = computed(() => groupedModeActive.value && !isFilmstripView.value ? groupedRows.value : fileList.value);
const groupFileIdsCache = new Map<string, number[]>();
const groupedTimelineGroups = ref<any[]>([]);
const folderGroupRoots = ref<Array<{ path: string; name?: string }>>([]);
const groupSelectedCountMap = ref<Record<string, number>>({});
const groupSelectedSizeMap = ref<Record<string, number>>({});
const groupSelectedCounts = computed(() => groupSelectedCountMap.value);
const groupSelectionLoading = ref<Record<string, boolean>>({});
const fileIdToGroupId = new Map<number, string>();
const groupMetaMap = new Map<string, { count: number; size: number }>();

const FILE_OPERATION_CONCURRENCY = 8;

function clearSelectionForFileListUpdate() {
  if (pendingSelectionRestore) {
    clearLoadedSelectionFlags();
    lastSelectedIndex.value = -1;
    keyboardSelectionAnchorIndex.value = -1;
    groupSelectedCountMap.value = {};
    groupSelectedSizeMap.value = {};
    return;
  }
  selectMode.value = false;
  resetSelectionSummary();
  lastSelectedIndex.value = -1;
  keyboardSelectionAnchorIndex.value = -1;
  groupSelectedCountMap.value = {};
  groupSelectedSizeMap.value = {};
}

function captureSelectionForFileListRefresh() {
  if (!selectMode.value) return;

  const selectedSizes = new Map<number, number>();
  for (const file of fileList.value) {
    const fileId = Number(file?.id || 0);
    if (fileId > 0 && selectedFileIds.has(fileId)) {
      selectedSizes.set(fileId, getMediaItemSize(file));
    }
  }
  const activeFileId = Number(fileList.value[selectedItemIndex.value]?.id || 0);
  pendingSelectionRestore = {
    selectedIds: new Set(selectedFileIds),
    selectedSizes,
    selectedSize: selectedSize.value,
    viewportFileId: activeFileId,
    fallbackFileId: Number(selectedFileIds.values().next().value || 0),
  };
}

async function restoreSelectionAfterFileListRefresh() {
  const restoreState = pendingSelectionRestore;
  if (!restoreState || isRestoringSelection || !contentReady.value) return;
  if (fileList.value.length === 0) {
    pendingSelectionRestore = null;
    resetSelectionSummary();
    return;
  }

  isRestoringSelection = true;
  const requestId = currentContentRequestId;
  let retryForNewerRefresh = false;
  try {
    const currentIds = await getCurrentQueryFileIds();
    if (requestId !== currentContentRequestId || pendingSelectionRestore !== restoreState) {
      retryForNewerRefresh = true;
      return;
    }

    // A failed ID query must not look like an empty query: doing so clears a
    // valid selection during a transient backend error.
    if (!Array.isArray(currentIds)) return;
    const currentFileIds = currentIds;
    const availableIds = new Set(
      currentFileIds
        .map(Number)
        .filter(id => Number.isFinite(id) && id > 0),
    );
    const nextSelectedIds = new Set(
      Array.from(restoreState.selectedIds).filter(id => availableIds.has(id)),
    );

    const viewportFileId = availableIds.has(restoreState.viewportFileId)
      ? restoreState.viewportFileId
      : (nextSelectedIds.has(restoreState.fallbackFileId)
        ? restoreState.fallbackFileId
        : Number(nextSelectedIds.values().next().value || 0));
    const fallbackIndex = viewportFileId <= 0
      ? -1
      : (groupedModeActive.value
        ? await resolveGroupedFileIndex(viewportFileId)
        : currentFileIds.findIndex(
            (fileId: number) => Number(fileId) === viewportFileId,
          ));
    if (requestId !== currentContentRequestId || pendingSelectionRestore !== restoreState) {
      retryForNewerRefresh = true;
      return;
    }
    if (fallbackIndex === null) return;
    const targetIndex = fallbackIndex >= 0 ? fallbackIndex : 0;
    if (targetIndex >= 0) {
      selectedItemIndex.value = targetIndex;
      await nextTick();
      if (requestId !== currentContentRequestId || pendingSelectionRestore !== restoreState) {
        retryForNewerRefresh = true;
        return;
      }
      if (groupedModeActive.value) {
        await scrollToGroupedFile(targetIndex);
      } else {
        gridViewRef.value?.scrollToItem(targetIndex);
      }
    }
    if (requestId !== currentContentRequestId || pendingSelectionRestore !== restoreState) {
      retryForNewerRefresh = true;
      return;
    }
    pendingFocusedFileId = null;

    selectedFileIds.clear();
    for (const fileId of nextSelectedIds) selectedFileIds.add(fileId);
    for (const file of fileList.value) {
      if (isRealFileItem(file)) file.isSelected = selectedFileIds.has(Number(file.id));
    }
    selectedCount.value = selectedFileIds.size;
    selectedSize.value = nextSelectedIds.size === restoreState.selectedIds.size
      ? restoreState.selectedSize
      : Array.from(selectedFileIds).reduce(
          (total, fileId) => total + Number(restoreState.selectedSizes.get(fileId) || 0),
          0,
        );
    selectMode.value = true;
    syncSelectionVersions();
    pendingSelectionRestore = null;
  } catch (error) {
    console.error('restoreSelectionAfterFileListRefresh error:', error);
  } finally {
    isRestoringSelection = false;
    if (retryForNewerRefresh && pendingSelectionRestore && fileList.value.length > 0) {
      void restoreSelectionAfterFileListRefresh();
    }
  }
}

// Back / Forward: the restored file is scrolled to the middle of the grid instead of the nearest edge.
let centerFocusedFileOnRestore = false;

// File to focus once the list of the next location has loaded (Back / Forward, Library <-> Albums, Show in album).
// `fallback`: the remembered selection of that location, used when the file is not in its list (e.g. hidden by
// a filter); `missingMessage`: told to the user in that case.
type FocusFallback = { fileId: number; restore: { key: string; scrollTop: number; offset?: number } };
let historyFocusRequest: { fileId: number; expires: number; missingMessage?: string; fallback?: FocusFallback } | null = null;

function requestFocusFile(fileId: number, options: { missingMessage?: string } = {}) {
  historyFocusRequest = fileId > 0 ? { fileId, expires: Date.now() + 8000, missingMessage: options.missingMessage } : null;
}

function getFocusedFileId(): number {
  return Number(fileList.value[selectedItemIndex.value]?.id || 0);
}

// The focused file (for Library <-> Albums), null while none is loaded.
function getFocusedFile(): { id: number; album_id: number; folder_id: number; file_path: string } | null {
  const file = fileList.value[selectedItemIndex.value];
  if (!isRealFileItem(file) || !file.file_path) return null;
  return { id: Number(file.id), album_id: Number(file.album_id || 0), folder_id: Number(file.folder_id || 0), file_path: String(file.file_path) };
}

// The view has loaded and its selection is restored (no pending focus of a remembered or requested file).
function isViewSettled(): boolean {
  return contentReady.value && !isLoading.value && !pendingFocusedFileId && !historyFocusRequest
    && !pendingAlbumRestore && !pendingSelectionRestore && fileList.value.length > 0;
}

async function applyHistoryFocusRequest() {
  const request = historyFocusRequest;
  if (!request) return;
  if (Date.now() > request.expires) { historyFocusRequest = null; return; }
  if (fileList.value.length === 0) return;
  const position = await resolveRefreshedFileIndex(request.fileId);
  if (historyFocusRequest !== request) return;
  if (typeof position === 'number' && position < 0) {
    // Not in this list (a filter hides it): the location's own remembered selection instead.
    historyFocusRequest = null;
    if (request.fallback) {
      pendingFocusedFileId = request.fallback.fileId;
      pendingAlbumRestore = request.fallback.restore;
      void restoreFocusedFileAfterListRefresh();
    }
    if (request.missingMessage) toast.warning(request.missingMessage);
    return;
  }
  if (typeof position === 'number' && position >= 0) {
    historyFocusRequest = null;
    pendingFocusedFileId = request.fileId;
    const requestId = currentContentRequestId;
    centerFocusedFileOnRestore = true;
    try {
      await restoreFocusedFileAfterListRefresh();
    } finally {
      centerFocusedFileOnRestore = false;
    }
    // In big albums the grid layout / virtual rows settle after the first scroll,
    // (and the list may be scrolled back to the top meanwhile), so re-apply it a few times.
    for (const delay of [120, 350, 800]) {
      await new Promise<void>(resolve => setTimeout(resolve, delay));
      if (requestId !== currentContentRequestId || pendingScopeSelectionChange) return;
      if (historyFocusRequest) return; // a newer history step took over
      const index = Number(position);
      if (selectedItemIndex.value !== index) return; // user moved the selection
      if (groupedModeActive.value) {
        await scrollToGroupedFile(index);
      } else {
        void fetchDataRange(index, index + 1);
        gridViewRef.value?.scrollToItem(index, true);
      }
    }
  }
}

// Where the focused item sat in the viewport before a filter/sort/group refresh, so the same
// spot can be restored afterwards (scrollToItem alone leaves it at an arbitrary edge).
let presentationAnchorOffset: number | null = null;
function rememberFocusedFileForPresentationRefresh() {
  const fileId = Number(fileList.value[selectedItemIndex.value]?.id || 0);
  pendingFocusedFileId = fileId > 0 ? fileId : null;
  presentationAnchorOffset = null;
  if (fileId > 0 && !groupedModeActive.value) {
    const grid = gridViewRef.value;
    const itemTop = grid?.getItemTop?.(selectedItemIndex.value);
    const scrollTop = Number(grid?.getScrollTop?.() ?? 0) || 0;
    if (typeof itemTop === 'number' && itemTop >= 0) presentationAnchorOffset = itemTop - scrollTop;
  }
}

function resolveRefreshedFileIndex(fileId: number) {
  return groupedModeActive.value ? resolveGroupedFileIndex(fileId) : getCurrentQueryFilePosition(fileId);
}

async function restoreRefreshedFileSelection(
  index: number,
  stillCurrent: () => boolean,
  scrollTop: number | null = null,
) {
  if (!stillCurrent()) return;
  const sameIndex = selectedItemIndex.value === index;
  selectedItemIndex.value = index;
  await nextTick();
  if (!stillCurrent()) return;
  if (sameIndex && selectedItemIndex.value === index) {
    void updateSelectedImage(index);
    if (!suppressImageViewerSync) void syncSelectionToImageViewer(index);
  }
  if (groupedModeActive.value) {
    await scrollToGroupedFile(index);
  } else {
    if (scrollTop !== null) gridViewRef.value?.scrollToPosition(scrollTop);
    gridViewRef.value?.scrollToItem(index, centerFocusedFileOnRestore);
  }
}

async function restoreFocusedFileAfterListRefresh() {
  const fileId = pendingFocusedFileId;
  if (!fileId || isRestoringFocusedFile || fileList.value.length === 0) return;

  isRestoringFocusedFile = true;
  const requestId = currentContentRequestId;
  let retryForNewerRefresh = false;
  try {
    const fileIndex = await resolveRefreshedFileIndex(fileId);
    if (requestId !== currentContentRequestId || pendingFocusedFileId !== fileId) {
      retryForNewerRefresh = true;
      return;
    }
    // `undefined` means the position request failed. Preserve the existing
    // focus and wait for the next list refresh instead of resetting it.
    if (fileIndex === undefined || fileIndex === null) return;
    pendingFocusedFileId = null;
    if (fileIndex < 0) {
      // The refreshed filter no longer contains the focused file. Leave the
      // normal first-item fallback in place rather than retaining a stale index.
      selectedItemIndex.value = totalFileCount.value > 0 ? 0 : -1;
      return;
    }
    const albumRestore = pendingAlbumRestore;
    pendingAlbumRestore = null;
    await restoreRefreshedFileSelection(fileIndex,
      () => requestId === currentContentRequestId && !pendingScopeSelectionChange);
    const presentationOffset = presentationAnchorOffset;
    presentationAnchorOffset = null;
    if (!albumRestore && presentationOffset !== null && !groupedModeActive.value
      && requestId === currentContentRequestId && !pendingScopeSelectionChange) {
      startScrollAnchor(currentAlbumStateKey(), fileIndex, presentationOffset);
      scrollRestoring.value = false; // keep the grid visible, just follow the item until layout settles
    }
    if (albumRestore && albumRestore.key === currentAlbumStateKey() && requestId === currentContentRequestId) {
      if (typeof albumRestore.offset === 'number') {
        startScrollAnchor(albumRestore.key, fileIndex, albumRestore.offset);
      } else {
        for (const delay of [0, 150, 500]) {
          setTimeout(() => {
            if (albumRestore.key === currentAlbumStateKey() && requestId === currentContentRequestId) {
              gridViewRef.value?.scrollToPosition(albumRestore.scrollTop);
            }
          }, delay);
        }
      }
      enableAlbumStateSaveSoon();
    }
  } catch (error) {
    console.error('restoreFocusedFileAfterListRefresh error:', error);
  } finally {
    isRestoringFocusedFile = false;
    if (retryForNewerRefresh && pendingFocusedFileId && fileList.value.length > 0) {
      void restoreFocusedFileAfterListRefresh();
    }
  }
}

async function waitForGroupedGridLayout() {
  await nextTick();
  await new Promise<void>(resolve => requestAnimationFrame(() => resolve()));
  gridViewRef.value?.refreshLayout();
  await nextTick();
}

async function scrollToGroupedFile(fileIndex: number) {
  const requestId = currentContentRequestId;
  const rowIndex = getGroupedRowIndexForFileIndex(fileIndex);
  if (rowIndex < 0) return;

  await waitForGroupedGridLayout();
  if (requestId !== currentContentRequestId || pendingScopeSelectionChange) return;
  gridViewRef.value?.scrollToRowIndex(rowIndex);

  if (isGeometryGridStyle.value) {
    await fetchGroupedRowsRange(
      Math.max(0, rowIndex - selectionChunkSize.value),
      rowIndex + selectionChunkSize.value,
    );
    await waitForGroupedGridLayout();
    if (requestId !== currentContentRequestId || pendingScopeSelectionChange) return;
    gridViewRef.value?.scrollToRowIndex(rowIndex);
  }
}

let tagRemovalRestoreVersion = 0;
let pendingTagRemovalAnchor: {
  library: string;
  tagId: number;
  request: number;
  index: number;
  ids: number[];
  scrollTop: number | null;
} | null = null;

async function restoreTagRemovalAnchor() {
  const anchor = pendingTagRemovalAnchor;
  if (!anchor || anchor.request === currentContentRequestId || !contentCountIsAuthoritative.value) return;
  pendingTagRemovalAnchor = null;
  const version = tagRemovalRestoreVersion;
  const request = currentContentRequestId;
  const stillCurrent = () => request === currentContentRequestId && version === tagRemovalRestoreVersion
    && !contentQueryRefreshPending && anchor.library === libConfig._libraryId && config.main.sidebarIndex === SIDEBAR.TAG
    && Number(libConfig.tag.id) === anchor.tagId && Number(currentQueryParams.value.tagId) === anchor.tagId
    && !pendingScopeSelectionChange;
  if (!stillCurrent() || !fileList.value.length) return;
  let index = Math.min(anchor.index, fileList.value.length - 1);
  for (const id of anchor.ids) {
    const position = await resolveRefreshedFileIndex(id);
    if (!stillCurrent()) return;
    if (typeof position === 'number' && position >= 0 && position < fileList.value.length) {
      index = position;
      break;
    }
  }
  await restoreRefreshedFileSelection(index, stillCurrent, anchor.scrollTop);
  if (stillCurrent() && !groupedModeActive.value) void fetchDataRange(index, index + 1);
}

watch([fileList, contentReady], () => {
  if (!contentReady.value) return;
  void restoreTagRemovalAnchor();
  selectedItemIndex.value = fileList.value.length > 0
    ? Math.min(Math.max(selectedItemIndex.value, 0), fileList.value.length - 1)
    : -1;
  if (fileList.value.length === 0) pendingFocusedFileId = null;
  if (historyFocusRequest) void applyHistoryFocusRequest();
  if (pendingSelectionRestore) {
    void restoreSelectionAfterFileListRefresh();
  } else if (pendingFocusedFileId && fileList.value.length > 0) {
    void restoreFocusedFileAfterListRefresh();
  } else if (!pendingAlbumRestore && !albumStateSaveKey && fileList.value.length > 0) {
    enableAlbumStateSaveSoon();
  }
});

function clearLoadedSelectionFlags() {
  for (const file of fileList.value) {
    if (file) file.isSelected = false;
  }
}

function resetGroupingState() {
  groupedModeActive.value = false;
  groupedRows.value = [];
  totalRowCount.value = 0;
  groupFileIdsCache.clear();
  groupedTimelineGroups.value = [];
  groupSelectedCountMap.value = {};
  groupSelectedSizeMap.value = {};
  groupSelectionLoading.value = {};
  fileIdToGroupId.clear();
  groupMetaMap.clear();
}

function clearContentRows() {
  resetGroupingState();
  fileList.value = [];
}

function createViewBackup() {
  return {
    fileList: [...fileList.value],
    groupedModeActive: groupedModeActive.value,
    groupedRows: [...groupedRows.value],
    totalRowCount: totalRowCount.value,
    groupedTimelineGroups: [...groupedTimelineGroups.value],
    folderGroupRoots: [...folderGroupRoots.value],
    groupMetaEntries: Array.from(groupMetaMap.entries()),
    fileIdToGroupIdEntries: Array.from(fileIdToGroupId.entries()),
    totalFileCount: totalFileCount.value,
    totalFileSize: totalFileSize.value,
    contentTitle: contentTitle.value,
    selectedItemIndex: selectedItemIndex.value,
    scrollPosition: scrollPosition.value,
    timelineData: [...timelineData.value],
    currentQueryParams: { ...currentQueryParams.value },
    currentQuerySource: currentQuerySource.value,
    currentSmartQueryParams: currentSmartQueryParams.value ? { ...currentSmartQueryParams.value } : null,
    currentCollectionId: currentCollectionId.value,
    currentSearchFileIds: [...currentSearchFileIds.value],
    scrollTop: gridViewRef.value ? gridViewRef.value.getScrollTop() : 0,
  };
}

function getActiveCustomSmartAlbum() {
  if (libConfig.smartAlbum.type !== 'custom' || !libConfig.smartAlbum.id) return null;
  return (libConfig.smartAlbums || []).find(
    (item: any) => item.id === libConfig.smartAlbum.id
  ) || null;
}

const isCollectionPane = computed(() => libConfig.activePane === 'collection');

const RANDOM_SORT = 7;
const NAME_SORT = 3;
const DURATION_SORT = 6;
const RANDOM_SEED_MODULUS = 2_147_483_647;

function createRandomSeed() {
  const values = new Uint32Array(1);
  crypto.getRandomValues(values);
  return values[0] % RANDOM_SEED_MODULUS;
}

const activeSmartAlbum = computed(() =>
  !isCollectionPane.value && config.main.sidebarIndex === SIDEBAR.SMART_ALBUM
    ? getActiveCustomSmartAlbum()
    : null,
);

// Manual order inside a folder (sort menu entry "Custom order"); it uses the sort type below
// while the menu lists it as the entry after the built-in ones.
const CUSTOM_SORT = 10;
const CUSTOM_SORT_MENU_INDEX = 9;
const isCustomSort = computed(() =>
  !isSmartAlbumView.value && Number(config.search.sortType) === CUSTOM_SORT
);
// Library > Ratings keeps one manual order per rating item (list id 1000 + item, "Rated" = 998).
const libraryOrderListId = computed(() => {
  if (config.main.sidebarIndex !== SIDEBAR.LIBRARY || libConfig.library.item !== LIB_ITEM.RATINGS) return 0;
  const item = Number(libConfig.rating.item);
  return item === RATE.ALL || item === RATE.UNRATED || item > 0 ? 1000 + item : 0;
});

// Random and manual order have no direction. They also have no grouping, except the manual
// order of a Library list, which is applied inside each group.
const isFixedOrderSort = computed(() => isRandomSort.value || isCustomSort.value);
const isGroupingBlockedBySort = computed(() =>
  isRandomSort.value || (isCustomSort.value && libraryOrderListId.value === 0)
);

const isRandomSort = computed(() => {
  const sortType = activeSmartAlbum.value
    ? activeSmartAlbum.value.sort?.type ?? config.search.sortType
    : config.search.sortType;
  return Number(sortType) === RANDOM_SORT;
});

const effectiveGroupBy = computed(() => {
  if (isGroupingBlockedBySort.value) return GROUP.NONE;
  // Grouping by album only makes sense in the Library, which mixes files from several albums.
  if (Number(config.search.groupBy) === GROUP.ALBUM && config.main.sidebarIndex !== SIDEBAR.LIBRARY) return GROUP.NONE;
  const smartAlbum = getActiveCustomSmartAlbum();
  return Number(
    !isCollectionPane.value && config.main.sidebarIndex === SIDEBAR.SMART_ALBUM && smartAlbum
      ? smartAlbum.group?.type ?? config.search.groupBy ?? GROUP.NONE
      : config.search.groupBy ?? GROUP.NONE
  );
});

const isSearchGroupingView = computed(() =>
  config.main.sidebarIndex === SIDEBAR.SEARCH
);

const isSubjectGroupingView = computed(() =>
  config.main.sidebarIndex === SIDEBAR.LIBRARY &&
  libConfig.library.item === LIB_ITEM.SUBJECTS
);

const isGroupingControlAvailable = computed(() =>
  !isFilmstripView.value &&
  !isScanStreamingMode.value &&
  tempViewMode.value === 'none' &&
  (libConfig.activePane === 'collection' || (
    !isSearchGroupingView.value &&
    !isSubjectGroupingView.value
  ))
);

function isGroupingSupportedForCurrentView() {
  return (
    effectiveGroupBy.value > 0 &&
    !isFilmstripView.value &&
    !isScanStreamingMode.value &&
    tempViewMode.value === 'none' &&
    currentQuerySource.value !== 'search'
  );
}

function formatFolderGroupLabel(label: string) {
  const folderPath = String(label || '').trim();
  if (!folderPath || folderPath === 'Unknown folder') return folderPath;

  const root = [...folderGroupRoots.value]
    .filter(root => root.path && isWithinRootPath(folderPath, root.path))
    .sort((a, b) => b.path.length - a.path.length)[0];
  if (!root) return folderPath;

  return formatFolderBreadcrumb(folderPath, root.path, root.name || '');
}

function formatDateGroupLabel(groupBy: number, label: string) {
  const rawLabel = String(label || '').trim();

  const timestamp = Number(rawLabel);
  // Local day buckets around the Unix epoch can be negative (for example,
  // 1970-01-01 in a positive-offset timezone), but are still valid dates.
  if (!Number.isFinite(timestamp)) return rawLabel;

  const value = new Date(timestamp * 1000);
  const year = value.getFullYear();
  const month = value.getMonth() + 1;
  const date = value.getDate();
  if (!year || !month || !date) return rawLabel;

  switch (groupBy) {
    case GROUP.DAY:
      return formatDate(year, month, date, 'date_long');
    case GROUP.MONTH:
      return formatDate(year, month, 1, 'month');
    case GROUP.YEAR: {
      if (config.main.sidebarIndex === SIDEBAR.LIBRARY && libConfig.library.item === LIB_ITEM.TODAY) {
        const today = new Date();
        return formatDate(year, today.getMonth() + 1, today.getDate(), 'date_long');
      }
      return formatDate(year, 1, 1, 'year');
    }
    default:
      return rawLabel;
  }
}

function ratingLabelKey(rating: number) {
  const keyMap: Record<number, string> = {
    5: 'five_stars',
    4: 'four_stars',
    3: 'three_stars',
    2: 'two_stars',
    1: 'one_star',
  };
  return keyMap[rating] || '';
}

function formatRatingGroupLabel(label: string) {
  const rating = Number(label || 0);
  if (rating === RATE.UNRATED) return localeMsg.value.rating.unrated;
  const key = ratingLabelKey(rating);
  return key ? localeMsg.value.rating[key] : label || '';
}

function formatCullingGroupLabel(label: string) {
  switch (Number(label || 0)) {
    case 1:
      return localeMsg.value.culling.picks;
    case 2:
      return localeMsg.value.culling.rejected;
    default:
      return localeMsg.value.culling.unreviewed;
  }
}

function formatGroupLabel(label: string) {
  const unknownGroupLabels: Record<string, string> = {
    'unknown-location': localeMsg.value.search?.unknown_location || 'Unknown location',
    'unknown-camera': localeMsg.value.search?.unknown_camera || 'Unknown camera',
    'unknown-lens': localeMsg.value.search?.unknown_lens || 'Unknown lens',
    'unknown-album': localeMsg.value.toolbar.filter?.group_type_options?.[GROUP.ALBUM] || 'Album',
  };
  if (unknownGroupLabels[label]) return unknownGroupLabels[label];

  const groupBy = Number(effectiveGroupBy.value || 0);
  if (groupBy === GROUP.DAY || groupBy === GROUP.MONTH || groupBy === GROUP.YEAR) return formatDateGroupLabel(groupBy, label);
  if (groupBy === GROUP.FOLDER) return formatFolderGroupLabel(label);
  if (groupBy === GROUP.RATING) return formatRatingGroupLabel(label);
  if (groupBy === GROUP.CULLING) return formatCullingGroupLabel(label);
  if (groupBy === GROUP.UPSCALED) return t(label === '1' ? 'toolbar.filter.group_upscaled_yes' : 'toolbar.filter.group_upscaled_no');
  if (groupBy === GROUP.FILE_TYPE) {
    // Groups are graphic file formats (JPEG, PNG, PSD, ...); the label is the format itself.
    if (label === 'unknown-format') return localeMsg.value.toolbar.filter?.file_type_other || 'Other';
    return label || '';
  }
  return label || '';
}

// Resolve which per-view category sort applies to a given content grouping.
// Only location/camera/lens grouping uses category_sort on the backend; the
// lens list shares the Camera view's sort. Tag/person sorts drive their own
// sidebars and never reach the content query.
function categorySortForGroup(groupBy: number) {
  switch (Number(groupBy)) {
    case GROUP.LOCATION: return Number(config.settings.locationSort || 0);
    case GROUP.CAMERA:
    case GROUP.LENS: return Number(config.settings.cameraSort || 0);
    default: return 0;
  }
}

function getGroupingQueryParams() {
  const baseParams = currentQuerySource.value === 'smart' && currentSmartQueryParams.value
    ? currentSmartQueryParams.value
    : currentQueryParams.value;
  const calendarSort = config.main.sidebarIndex === SIDEBAR.LIBRARY && libConfig.library.item === LIB_ITEM.TODAY
    ? DATE_SORT.TAKEN_DESC
    : Number(config.settings.calendarSort || 0);
  return {
    ...baseParams,
    groupBy: effectiveGroupBy.value,
    folderSort: Number(config.settings.folderSort || 0),
    calendarSort,
    categorySort: categorySortForGroup(effectiveGroupBy.value),
  };
}

async function ensureFolderGroupRoots() {
  if (folderGroupRoots.value.length > 0) return;
  try {
    const albums = await getAllAlbums();
    folderGroupRoots.value = Array.isArray(albums)
      ? albums
          .map((album: any) => ({
            path: String(album?.path || ''),
            name: String(album?.name || ''),
          }))
          .filter(album => album.path)
      : [];
  } catch (error) {
    console.error('ensureFolderGroupRoots error:', error);
    folderGroupRoots.value = [];
  }
}

function updateGroupSelectedCount(groupId: string, count: number) {
  groupSelectedCountMap.value = {
    ...groupSelectedCountMap.value,
    [groupId]: Math.max(0, count),
  };
}

function updateGroupSelectedSize(groupId: string, size: number) {
  groupSelectedSizeMap.value = {
    ...groupSelectedSizeMap.value,
    [groupId]: Math.max(0, size),
  };
}

function syncSelectionVersions() {
  selectionVersion.value++;
  selectedFilesVersion.value++;
}

function applySelectionDelta(file: any, delta: number) {
  if (!isRealFileItem(file) || delta === 0) return;
  selectedCount.value = Math.max(0, selectedCount.value + delta);
  selectedSize.value = Math.max(0, selectedSize.value + delta * getMediaItemSize(file));
  updateGroupSelectedCountForFile(file, delta);
  syncSelectionVersions();
}

function updateGroupSelectedCountForFile(file: any, delta: number) {
  const fileId = Number(file?.id || 0);
  if (!fileId) return;
  const groupId = fileIdToGroupId.get(fileId);
  if (!groupId) return;
  const meta = groupMetaMap.get(groupId);
  const current = Number(groupSelectedCountMap.value[groupId] || 0);
  const maxCount = Number(meta?.count || Number.MAX_SAFE_INTEGER);
  updateGroupSelectedCount(groupId, Math.min(maxCount, Math.max(0, current + delta)));

  const currentSize = Number(groupSelectedSizeMap.value[groupId] || 0);
  const fileSize = getMediaItemSize(file);
  const maxSize = Number(meta?.size || Number.MAX_SAFE_INTEGER);
  updateGroupSelectedSize(groupId, Math.min(maxSize, Math.max(0, currentSize + delta * fileSize)));
}

function resetSelectionSummary() {
  selectedCount.value = 0;
  selectedSize.value = 0;
  selectedFileIds.clear();
  syncSelectionVersions();
}

function recomputeLoadedGroupSelectedCounts() {
  const next: Record<string, number> = {};
  const nextSize: Record<string, number> = {};
  for (const groupId of groupMetaMap.keys()) {
    next[groupId] = 0;
    nextSize[groupId] = 0;
  }

  for (const file of fileList.value) {
    if (!isRealFileItem(file)) continue;
    const fileId = Number(file.id || 0);
    const groupId = fileIdToGroupId.get(fileId);
    if (!groupId) continue;
    if (file.isSelected || selectedFileIds.has(fileId)) {
      const maxCount = Number(groupMetaMap.get(groupId)?.count || Number.MAX_SAFE_INTEGER);
      next[groupId] = Math.min(maxCount, Number(next[groupId] || 0) + 1);
      const maxSize = Number(groupMetaMap.get(groupId)?.size || Number.MAX_SAFE_INTEGER);
      nextSize[groupId] = Math.min(maxSize, Number(nextSize[groupId] || 0) + getMediaItemSize(file));
    }
  }

  groupSelectedCountMap.value = next;
  groupSelectedSizeMap.value = nextSize;
}

function normalizeGroupedRowsResult(result: any) {
  const rows = Array.isArray(result) ? result : (Array.isArray(result?.rows) ? result.rows : []);
  const groups = Array.isArray(result?.groups)
    ? result.groups.map((group: any) => ({
        groupId: String(group.group_id ?? group.groupId ?? ''),
        label: formatGroupLabel(group.label ?? ''),
        count: Number(group.count || 0),
        size: Number(group.size || 0),
        rowIndex: Number(group.row_index ?? group.rowIndex ?? 0),
      }))
    : [];
  return {
    rows,
    groups,
    totalItemCount: Number(result?.totalItemCount ?? result?.total_item_count ?? result?.totalFileCount ?? result?.total_count ?? totalFileCount.value ?? 0),
    totalRowCount: Number(result?.total_row_count ?? result?.totalRowCount ?? rows.length),
    totalSize: Number(result?.total_size ?? result?.totalSize ?? totalFileSize.value ?? 0),
  };
}

function ensureGroupedFileAtIndex(index: number) {
  if (!groupedModeActive.value || isRealFileItem(fileList.value[index])) return true;
  const row = groupedRows.value.find((item: any) =>
    isItemRow(item) && Number(item.file_index) === Number(index)
  );
  const file = row?.file;
  if (!file) return false;

  const fileId = Number(file?.id || 0);
  const existingItem = fileList.value[index];
  fileList.value[index] = {
    ...file,
    isSelected: Boolean(existingItem?.isSelected) || (fileId > 0 && selectedFileIds.has(fileId)),
    rotate: existingItem?.rotate || file.rotate || 0,
    thumbnail: existingItem?.thumbnail || file.thumbnail,
  };
  const groupId = String(row.group_id || '');
  if (groupId && fileId) fileIdToGroupId.set(fileId, groupId);
  if (fileList.value[index]?.isSelected && fileId > 0 && !selectedFileIds.has(fileId)) {
    selectedFileIds.add(fileId);
    applySelectionDelta(fileList.value[index], 1);
  }
  return true;
}

function createGroupHeaderRow(group: any) {
  const groupId = String(group.groupId || '');
  return {
    type: 'group',
    id: `group-row-${groupId}`,
    group_id: groupId,
    label: formatGroupLabel(group.label || ''),
    count: Number(group.count || 0),
    size: Number(group.size || 0),
  };
}

function getGroupedRowIndexForFileIndex(fileIndex: number) {
  if (!groupedModeActive.value || fileIndex < 0) return fileIndex;
  let fileCursor = 0;
  for (const group of groupedTimelineGroups.value) {
    const count = Number(group.count || 0);
    if (fileIndex < fileCursor + count) {
      return Number(group.rowIndex || 0) + 1 + (fileIndex - fileCursor);
    }
    fileCursor += count;
  }
  const row = groupedRows.value.findIndex((item: any) =>
    isItemRow(item) && Number(item.file_index) === Number(fileIndex)
  );
  return row >= 0 ? row : -1;
}

function getGroupedFileIndexForRowIndex(rowIndex: number) {
  if (!groupedModeActive.value || rowIndex < 0) return rowIndex;
  let fileCursor = 0;
  for (const group of groupedTimelineGroups.value) {
    const count = Number(group.count || 0);
    const groupRowIndex = Number(group.rowIndex || 0);
    const firstItemRowIndex = groupRowIndex + 1;
    const nextGroupRowIndex = firstItemRowIndex + count;
    if (rowIndex >= groupRowIndex && rowIndex < nextGroupRowIndex) {
      return count > 0
        ? fileCursor + Math.max(0, rowIndex - firstItemRowIndex)
        : -1;
    }
    fileCursor += count;
  }

  const row = groupedRows.value[rowIndex];
  if (isItemRow(row)) return Number(row.file_index);
  if (isGroupRow(row)) {
    const nextRow = groupedRows.value[rowIndex + 1];
    return isItemRow(nextRow) ? Number(nextRow.file_index) : -1;
  }
  return -1;
}

class CopyIndexError extends Error {}

async function confirmLargeBatch(count: number) {
  if (count <= LARGE_BATCH_CONFIRM_THRESHOLD) return true;
  return ask(
    t('info_panel.large_batch.content', { count: count.toLocaleString() }),
    {
      title: t('info_panel.large_batch.title'),
      kind: 'warning',
      okLabel: t('info_panel.large_batch.ok'),
      cancelLabel: t('msgbox.cancel'),
    },
  );
}

async function runWithConcurrency<T, R>(
  items: T[],
  worker: (item: T) => Promise<R>,
  concurrency = FILE_OPERATION_CONCURRENCY,
): Promise<PromiseSettledResult<R>[]> {
  const results: PromiseSettledResult<R>[] = new Array(items.length);
  let nextIndex = 0;
  const workerCount = Math.min(Math.max(1, concurrency), items.length);

  await Promise.all(Array.from({ length: workerCount }, async () => {
    while (nextIndex < items.length) {
      const index = nextIndex++;
      try {
        results[index] = { status: 'fulfilled', value: await worker(items[index]) };
      } catch (reason) {
        results[index] = { status: 'rejected', reason };
      }
    }
  }));
  return results;
}

async function runWithKeyedConcurrency<T, R>(
  items: T[],
  getKey: (item: T) => string,
  worker: (item: T) => Promise<R>,
  concurrency = FILE_OPERATION_CONCURRENCY,
): Promise<PromiseSettledResult<R>[]> {
  const groups = new Map<string, Array<{ item: T; index: number }>>();
  items.forEach((item, index) => {
    const key = getKey(item);
    const group = groups.get(key);
    if (group) {
      group.push({ item, index });
    } else {
      groups.set(key, [{ item, index }]);
    }
  });

  const results: PromiseSettledResult<R>[] = new Array(items.length);
  await runWithConcurrency(Array.from(groups.values()), async group => {
    for (const { item, index } of group) {
      try {
        results[index] = { status: 'fulfilled', value: await worker(item) };
      } catch (reason) {
        results[index] = { status: 'rejected', reason };
      }
    }
  }, concurrency);
  return results;
}

// quick view
const showQuickView = ref(false);
const quickViewMediaRef = ref<any>(null);
const previewViewports = ref<{ quick: any; filmstrip: any }>({ quick: null, filmstrip: null });
const infoNavigatorVisible = ref(false);
const infoNavigatorViewport = computed(() => {
  const viewport = showQuickView.value ? previewViewports.value.quick
    : showFilmstripLayout.value ? previewViewports.value.filmstrip : null;
  return viewport && viewport.fileId === fileList.value[selectedItemIndex.value]?.id
    && viewport.sourceWidth > 0 && viewport.sourceHeight > 0 ? viewport : null;
});
function navigateInfoPreview(point: { normX: number; normY: number }) {
  getActivePreviewMediaRef()?.navigateImage?.(point);
}

const quickViewZoomFit = ref(true);
const quickViewHoverLeft = ref(false);
const quickViewHoverRight = ref(false);

function handleQuickViewMouseMove(event: MouseEvent) {
  const target = event.currentTarget as HTMLElement | null;
  if (!target) return;
  const rect = target.getBoundingClientRect();
  if (rect.width <= 0 || rect.height <= 0) return;
  const x = event.clientX - rect.left;
  quickViewHoverLeft.value = x >= 0 && x < rect.width * 0.1;
  quickViewHoverRight.value = x <= rect.width && x > rect.width * 0.9;
}

function handleQuickViewMouseLeave() {
  quickViewHoverLeft.value = false;
  quickViewHoverRight.value = false;
}

function getActivePreviewMode(): 'quick-view' | 'filmstrip' | 'none' {
  if (showQuickView.value) return 'quick-view';
  if (isFilmstripView.value) return 'filmstrip';
  return 'none';
}

function getActivePreviewMediaRef() {
  if (showQuickView.value) return quickViewMediaRef.value;
  if (isFilmstripView.value) return filmStripMediaRef.value;
  return null;
}

function getCurrentPreviewImageSrc() {
  const viewer = getActivePreviewMediaRef();
  return viewer?.getCurrentImageSrc?.() || '';
}

function clearPreviewPreloadCache(filePath?: string) {
  const viewer = getActivePreviewMediaRef();
  viewer?.clearPreloadCache?.(filePath);
}

// film strip view
const filmStripMediaRef = ref<any>(null);
const filmStripZoomFit = ref(true);

function closeQuickPreview() {
  showQuickView.value = false;
  stopSlideShow();
}

function closeFilmstripFullScreen() {
  stopSlideShow();
  void filmStripMediaRef.value?.exitPreviewFullScreen();
}

function setPreviewViewBackground(value: number) {
  config.setViewBackground(value);
  void tauriEmit('settings-viewBackground-changed', config.settings.viewBackground);
}

// toolbar state for MediaViewer
const imageScale = ref(1);
const imageMinScale = ref(0);
const imageMaxScale = ref(10);
const isSlideShow = ref(false);

// Nearby image paths for preloading, in priority order: alternating next and previous images.
const PRELOAD_AHEAD = 5;
const PRELOAD_BEHIND = 5;
function getNeighborImagePaths(index: number, files: any[] = fileList.value): Array<{ path: string; id: number; version: number; width: number; height: number; album_id: number; keep: boolean }> {
  const paths: Array<{ path: string; id: number; version: number; width: number; height: number; album_id: number; keep: boolean }> = [];
  const add = (target: any) => {
    if (target && !target.isPlaceholder && target.file_type === 1 && target.file_path) {
      paths.push({ path: target.file_path, id: target.id, version: target.modified_at || 0, width: target.width || 0, height: target.height || 0, album_id: target.album_id || 0, keep: !!target.is_favorite || Number(target.rating || 0) > 0 });
    }
  };
  // Alternate next / previous so both directions get prepared (4 -> 5, 3, 6, 2, 7, 1 ...) and a
  // size budget spent on the following photos does not starve the preceding ones.
  for (let i = 1; i <= Math.max(PRELOAD_AHEAD, PRELOAD_BEHIND); i++) {
    if (i <= PRELOAD_AHEAD) add(files[index + i]);
    if (i <= PRELOAD_BEHIND) add(files[index - i]);
  }
  return paths;
}

function getNextImagePath(index: number): string {
  const target = fileList.value[index + 1];
  return target && !target.isPlaceholder && target.file_type === 1 ? target.file_path : '';
}

// Request ID tracking to prevent race conditions during async content updates
let currentContentRequestId = 0;

const onScale = (event: any) => {
  imageScale.value = event.scale;
  imageMinScale.value = event.minScale;
  imageMaxScale.value = event.maxScale;
};

// Native window title for external tools (e.g. AutoHotkey WinGetTitle).
//   list only : "Lap Photo Studio | List"
//   preview   : "Lap Photo Studio | Viewer | <zoom %> | <width>x<height> | <size MB> | <file name>"
function buildWindowTitle(): string {
  if (getActivePreviewMode() === 'none') return 'Lap Photo Studio | List';
  const file: any = fileList.value[selectedItemIndex.value];
  if (!file) return 'Lap Photo Studio | Viewer';
  const zoom = Math.round(imageScale.value * (window.devicePixelRatio || 1) * 100);
  const resolution = file.width && file.height ? `${file.width}x${file.height}` : '-';
  const sizeMb = file.size > 0 ? (file.size / (1024 * 1024)).toFixed(2) : '-';
  return `Lap Photo Studio | Viewer | ${zoom}% | ${resolution} | ${sizeMb} MB | ${file.name ?? ''}`;
}
function updateWindowTitle() {
  const title = buildWindowTitle();
  if (document.title === title) return;
  document.title = title;
  void getCurrentWebviewWindow().setTitle(title).catch(() => {});
}
watch(
  () => [getActivePreviewMode(), selectedItemIndex.value, imageScale.value, fileList.value[selectedItemIndex.value]?.id],
  updateWindowTitle,
);
onMounted(updateWindowTitle);

const videoRef = ref<HTMLVideoElement | null>(null);             // preview video reference

// info panel splitter
const isDraggingInfoPanel = ref(false);
const rightPanelDragStartX = ref(0);
const rightPanelDragStartWidth = ref(0);

// message box
const showRenameMsgbox = ref(false);  // show rename message box
const renamingFileName = ref<{name?: string, ext?: string}>({}); // extract the file name to {name, ext}

const showMoveTo = ref(false);
type FileConflictPolicy = 'skip' | 'keep_both' | 'replace';
const fileConflictDialog = ref({
  show: false,
  name: '',
  destination: '',
  showApplyAll: false,
  allowReplace: true,
});
let fileConflictResolver: ((result: { policy: FileConflictPolicy; applyAll: boolean }) => void) | null = null;
const showTrashMsgbox = ref(false);
type RawPairDeleteScope = 'both' | 'raw' | 'companion';
const rawPairDeleteScope = ref<RawPairDeleteScope>('both');
type FileDeleteItem = {
  id: number;
  name: string;
  file_path: string;
  album_id?: number;
  thumbnail?: string;
  rawPair: boolean;
  companion?: { id: number; file_path: string };
};
const fileDeletePlan = shallowRef<{
  libraryId: string;
  requestId: number;
  files: FileDeleteItem[];
  trashUnavailable?: boolean;
} | null>(null);
const fileDeleteThumbnails = ref<Record<number, string>>({});
const fileDeletePreviewLimit = 5;
const rawPairDeleteCount = computed(() => fileDeletePlan.value?.files.filter(file => file.rawPair).length ?? 0);
const singleDeleteCount = computed(() => (fileDeletePlan.value?.files.length ?? 0) - rawPairDeleteCount.value);
const fileDeleteCount = computed(() => (fileDeletePlan.value?.files ?? []).reduce((count, file) =>
  count + (file.companion && (!file.rawPair || rawPairDeleteScope.value === 'both') ? 2 : 1), 0));
const fileDeleteSubtitle = computed(() => t(deletePermanently.value
  ? 'msgbox.file_delete.permanent_summary' : 'msgbox.file_delete.trash_summary', fileDeleteCount.value));
const rawPairCompanionFormat = computed(() => {
  const formats = new Set(fileDeletePlan.value?.files.filter(file => file.rawPair).map(file =>
    /\.jpe?g$/i.test(file.companion?.file_path || '') ? 'JPEG'
      : /\.(heic|heif|hif)$/i.test(file.companion?.file_path || '') ? 'HEIC' : ''));
  return formats.size === 1 ? [...formats][0] : '';
});
const rawPairDeleteChoices = computed(() => {
  const format = rawPairCompanionFormat.value;
  return [
    { value: 'both', label: t('msgbox.raw_pair_delete.both') },
    { value: 'raw', label: t('msgbox.raw_pair_delete.raw') },
    { value: 'companion', label: format
      ? t('msgbox.raw_pair_delete.format', { format })
      : t('msgbox.raw_pair_delete.companion') },
  ];
});
const isTrashDeleting = ref(false);
const showTrashFailedMsgbox = ref(false);
const showExternalOpenWarningMsgbox = ref(false);
const showExternalAppsDialog = ref(false);
const pendingExternalOpen = ref<{ paths: string[]; appPath: string } | null>(null);
const deletePermanently = ref(false);
const pendingTrashFailedItems = ref<any[]>([]);
const pendingTrashFailedDedupGroupKey = ref('');
const pendingTrashFailedOtherFailureCount = ref(0);
const dedupTrashGroupKey = ref('');
const dedupDeleteFileIds = ref<number[]>([]);
const dedupBulkFileCount = ref(0);
type DedupDeletePreview = { token: string; itemCount: number; fileCount: number; previewFileIds: number[]; bytes: number };
const dedupDeleteSamples = shallowRef<FileDeleteItem[]>([]);
const dedupDeletePreview = ref<DedupDeletePreview | null>(null);
const pendingDedupRetryPreview = ref<DedupDeletePreview | null>(null);
const deleteConfirmationCount = computed(() => fileDeletePlan.value
  ? fileDeleteCount.value : dedupDeletePreview.value?.fileCount ?? 0);
const deletePreviewFiles = computed(() => fileDeletePlan.value
  ? fileDeletePlan.value.files.slice(0, fileDeletePreviewLimit) : dedupDeleteSamples.value);
const deletePreviewItemCount = computed(() => fileDeletePlan.value?.files.length ?? dedupDeletePreview.value?.itemCount ?? 0);

let dedupDeletePreviewContext: { libraryId: string; scanKey: string } | null = null;
let dedupDeletePreviewRequest = 0;
const dedupPaneRef = ref<InstanceType<typeof DedupPane> | null>(null);
const dedupStatuses = ref<Record<number, 'keep' | 'dup'>>({});
const showCommentMsgbox = ref(false);
const metadataFiles = ref<any[]>([]);
const metadataFocus = ref('comments');
const errorMessage = ref('');

// Unsaved changes confirmation
const showUnsavedChangesMsgbox = ref(false);
const pendingAction = ref<(() => void) | null>(null);
const fileInfoRef = ref<any>(null);
const isDedupPanelOpen = computed(() => !selectionPanelOpen.value && config.rightPanel.show && config.rightPanel.mode === 'dedup');
const isInfoPanelOpen = computed(() => !selectionPanelOpen.value && config.rightPanel.show && config.rightPanel.mode === 'info');
const rightPanelContent = computed<'selection' | 'dedup' | 'info' | null>(() => {
  if (selectMode.value && selectionPanelOpen.value) return 'selection';
  if (!config.rightPanel.show) return null;
  return config.rightPanel.mode === 'dedup' ? 'dedup' : 'info';
});
const renderedRightPanelContent = ref(rightPanelContent.value);
watch(rightPanelContent, (content) => {
  if (content) renderedRightPanelContent.value = content;
});

const activeRightPanelWidth = computed(() => Number(config.rightPanel.width || 360));
const shouldShowRightPanel = computed(() => config.rightPanel.show || (selectMode.value && selectionPanelOpen.value));
const rightPanelMounted = ref(shouldShowRightPanel.value);
const rightPanelVisualVisible = ref(shouldShowRightPanel.value);
const rightPanelLayoutVisible = ref(shouldShowRightPanel.value);
let rightPanelAnimationTimer: ReturnType<typeof setTimeout> | null = null;
let rightPanelAnimationVersion = 0;

async function refreshGridLayoutPreservingScroll() {
  const scrollTop = gridViewRef.value?.getScrollTop();
  gridViewRef.value?.refreshLayout?.();
  await nextTick();
  if (scrollTop !== undefined) gridViewRef.value?.scrollToPosition?.(scrollTop);
}

async function commitRightPanelLayout(visible: boolean) {
  rightPanelLayoutVisible.value = visible;
  await nextTick();
  await refreshGridLayoutPreservingScroll();
}

function clearRightPanelAnimationTimer() {
  if (rightPanelAnimationTimer) {
    clearTimeout(rightPanelAnimationTimer);
    rightPanelAnimationTimer = null;
  }
}

watch(shouldShowRightPanel, async (visible) => {
  clearRightPanelAnimationTimer();
  const animationVersion = ++rightPanelAnimationVersion;

  if (visible) {
    rightPanelMounted.value = true;
    rightPanelLayoutVisible.value = true;
    await nextTick();
    if (animationVersion !== rightPanelAnimationVersion) return;
    rightPanelVisualVisible.value = true;
    requestAnimationFrame(() => {
      requestAnimationFrame(() => {
        if (animationVersion === rightPanelAnimationVersion) {
          void refreshGridLayoutPreservingScroll();
        }
      });
    });
    return;
  }

  rightPanelVisualVisible.value = false;
  rightPanelAnimationTimer = setTimeout(() => {
    if (animationVersion !== rightPanelAnimationVersion) return;
    rightPanelAnimationTimer = null;
    void commitRightPanelLayout(false).then(() => {
      if (animationVersion !== rightPanelAnimationVersion) return;
      rightPanelMounted.value = false;
    });
  }, PANEL_ANIMATION_MS);
});

function getRightPanelMaxWidth() {
  const mainWindowWidth = window.innerWidth;
  return Math.max(RIGHT_PANEL_MIN_WIDTH, Math.floor(mainWindowWidth / 3));
}

function clampRightPanelWidth(width: number) {
  return Math.round(Math.min(Math.max(width, RIGHT_PANEL_MIN_WIDTH), getRightPanelMaxWidth()));
}

function migrateRightPanelWidthToPixels() {
  if (!contentViewDiv.value) return;
  const layoutWidth = contentViewDiv.value.clientWidth;
  if (layoutWidth <= 0) return;

  const rawWidth = Number(config.rightPanel.width || 0);
  if (rawWidth <= 0) {
    config.rightPanel.width = clampRightPanelWidth(layoutWidth * 0.3);
    return;
  }

  // Backward compatibility: old config persisted width in percent (20-80).
  if (rawWidth <= 100) {
    config.rightPanel.width = clampRightPanelWidth((rawWidth / 100) * layoutWidth);
    return;
  }

  config.rightPanel.width = clampRightPanelWidth(rawWidth);
}

function handleWindowResize() {
  config.rightPanel.width = clampRightPanelWidth(Number(config.rightPanel.width || 360));
}

const confirmSave = async () => {
  showUnsavedChangesMsgbox.value = false;
  if (fileInfoRef.value) {
    const success = await fileInfoRef.value.quickSave();
    if (success && pendingAction.value) {
      pendingAction.value();
      pendingAction.value = null;
    }
  }
};

const confirmDiscard = () => {
  showUnsavedChangesMsgbox.value = false;
  // Clear active adjustments in store to "discard" the changes
  uiStore.clearActiveAdjustments();
  if (pendingAction.value) {
    pendingAction.value();
    pendingAction.value = null;
  }
};

const cancelDiscard = () => {
  showUnsavedChangesMsgbox.value = false;
  pendingAction.value = null;
};

// Check if current file has unsaved changes
const hasUnsavedChanges = computed(() => {
  if (!isInfoPanelOpen.value) return false;
  const currentFile = fileList.value[selectedItemIndex.value];
  return uiStore.hasActiveChanges(currentFile);
});

const checkUnsavedChanges = (action: () => void) => {
  if (hasUnsavedChanges.value) {
    pendingAction.value = action;
    showUnsavedChangesMsgbox.value = true;
  } else {
    action();
  }
};

// Open a temporary view filtered by the clicked metadata (camera/lens/location).
// Like "find related photos", the back button returns to the previous view.
function enterMetadataTempView(
  mode: 'camera' | 'lens' | 'location',
  title: string,
  params: Record<string, any>,
) {
  if (tempViewMode.value === 'none') {
    backupState.value = createViewBackup();
  }
  invalidateThumbnailRequests();
  tempViewMode.value = mode;
  showQuickView.value = false;
  contentTitle.value = title;
  const requestId = ++currentContentRequestId;
  showLoadingContent(requestId);
  scrollPosition.value = 0;
  selectedItemIndex.value = 0;
  if (gridViewRef.value) {
    gridViewRef.value.scrollToPosition(0);
  }
  getFileList(params, requestId);
}

function handleNavigateMetadata(payload: { type: string; [key: string]: any }) {
  switch (payload?.type) {
    case 'camera': {
      const make = payload.make || '';
      const model = payload.model || '';
      enterMetadataTempView('camera', [make, model].filter(Boolean).join(' '), {
        make, model, searchFileType: 0,
      });
      break;
    }
    case 'lens': {
      enterMetadataTempView('lens', payload.lensModel || payload.lensMake || '', {
        lensMake: payload.lensMake || '', lensModel: payload.lensModel || '', searchFileType: 0,
      });
      break;
    }
    case 'location': {
      const title = [payload.name, payload.admin1, payload.cc].filter(Boolean).join(', ');
      enterMetadataTempView('location', title, {
        locationCc: payload.cc ?? null, locationAdmin1: payload.admin1 || '', locationName: payload.name || '', searchFileType: 0,
      });
      break;
    }
  }
}

async function removeFileFromCurrentCollection(index: number) {
  const file = fileList.value[index];
  if (!file || !currentCollectionId.value) return;
  await removeFilesFromCollection(currentCollectionId.value, [file.id]);
  if (groupedModeActive.value) {
    await updateContent(true);
  } else {
    fileList.value.splice(index, 1);
    totalFileCount.value = fileList.value.length;
    totalFileSize.value -= getMediaItemSize(file);
    if (selectedItemIndex.value >= fileList.value.length) {
      selectedItemIndex.value = fileList.value.length - 1;
    }
  }
  void tauriEmit('collection-files-dropped', { collectionId: currentCollectionId.value });
  toast.success(t('collection.removed_toast', { count: 1 }));
}

async function removeSelectedFromCollection() {
  if (!selectMode.value || selectedCount.value === 0 || !currentCollectionId.value) return;
  const selectedItems = getActionableSelectedItems();
  const fileIds = selectedItems.map((item: any) => Number(item.id)).filter((id: number) => id > 0);
  if (fileIds.length === 0) return;
  await removeFilesFromCollection(currentCollectionId.value, fileIds);
  if (groupedModeActive.value) {
    await updateContent(true);
  } else {
    const removedIdSet = new Set(fileIds);
    fileList.value = fileList.value.filter(f => !removedIdSet.has(Number(f?.id)));
    totalFileCount.value = fileList.value.length;
    totalFileSize.value = fileList.value.reduce((total, file) => total + getMediaItemSize(file), 0);
    selectedItemIndex.value = fileList.value.length > 0 ? Math.min(selectedItemIndex.value, fileList.value.length - 1) : -1;
    selectedCount.value = Math.max(0, selectedCount.value - fileIds.length);
    selectedSize.value = Math.max(0, selectedSize.value - selectedItems.reduce((total, item) => total + getMediaItemSize(item), 0));
  }
  void tauriEmit('collection-files-dropped', { collectionId: currentCollectionId.value });
  toast.success(t('collection.removed_toast', { count: fileIds.length }));
}

const openFileDeletion = async (action: 'preference' | 'trash' | 'permanent' = 'preference', opts: { file?: any; confirmed?: boolean } = {}) => {
  if (showTrashMsgbox.value || showTrashFailedMsgbox.value || isTrashDeleting.value || currentOriginalsUnavailable()) return;
  const preview = ++dedupDeletePreviewRequest;
  const libraryId = libConfig._libraryId;
  const requestId = currentContentRequestId;
  const multiple = !opts.file && selectMode.value;
  const files = opts.file
    ? [opts.file].filter(isRealFileItem)
    : multiple
    ? await getActionableSelectedItemsForAction()
    : [fileList.value[selectedItemIndex.value]].filter(isRealFileItem);
  if (!files?.length || preview !== dedupDeletePreviewRequest || libraryId !== libConfig._libraryId
    || requestId !== currentContentRequestId || pendingScopeSelectionChange || contentQueryRefreshPending
    || (!opts.file && multiple !== selectMode.value) || (multiple && selectedFileIds.size > 0
      && (files.length !== selectedFileIds.size || files.some(file => !selectedFileIds.has(Number(file.id)))))) {
    if (preview === dedupDeletePreviewRequest && libraryId === libConfig._libraryId) {
      toast.warning(t('info_panel.selection_load_failed'));
    }
    return;
  }
  const plan = {
    libraryId,
    requestId,
    files: files.map((file): FileDeleteItem => {
      const rawPair = Boolean(config.settings.groupRawJpegPairs && file.media_subtype === 'raw_jpeg_pair'
        && file.live_photo_video_id && file.live_photo_video_path);
      return {
        id: file.id, name: file.name, file_path: file.file_path, album_id: file.album_id, thumbnail: file.thumbnail, rawPair,
        companion: (rawPair || file.media_subtype === 'live_photo') && file.live_photo_video_id && file.live_photo_video_path
          ? { id: file.live_photo_video_id, file_path: file.live_photo_video_path } : undefined,
      };
    }),
  };
  rawPairDeleteScope.value = 'both';
  deletePermanently.value = action === 'permanent' || (action === 'preference' && config.settings.fileDeleteBehavior === 'permanent');
  const proceed = () => {
    const needsDialog = plan.files.some(file => file.companion)
      || (!opts.confirmed && (deletePermanently.value || plan.files.length > 1 || config.settings.confirmFileDelete !== false));
    if (needsDialog) {
      showFileDeleteConfirmation(plan);
      return;
    }
    isTrashDeleting.value = true;
    void executeFileDeletion(plan).finally(() => { isTrashDeleting.value = false; });
  };
  if (hasUnsavedChanges.value) {
    pendingAction.value = proceed;
    showUnsavedChangesMsgbox.value = true;
    return;
  }
  proceed();
};

function showFileDeleteConfirmation(plan: NonNullable<typeof fileDeletePlan.value>) {
  fileDeletePlan.value = plan;
  fileDeleteThumbnails.value = {};
  showTrashMsgbox.value = true;
  loadDeleteThumbnails(plan.files.slice(0, fileDeletePreviewLimit),
    () => fileDeletePlan.value === plan && plan.libraryId === libConfig._libraryId);
}

function loadDeleteThumbnails(files: FileDeleteItem[], isCurrent: () => boolean) {
  for (const file of files) {
    if (file.thumbnail && file.thumbnail !== thumbnailPlaceholder) continue;
    void getFileThumbById(file.id, config.settings.thumbnailSize).then(thumb => {
      if (!isCurrent() || !thumb) return;
      const thumbnail = getThumbnailDataUrl(thumb, thumbnailPlaceholder, false, config.settings.thumbnailSize);
      fileDeleteThumbnails.value[file.id] = thumbnail;
    });
  }
}

const openDedupTrashMsgbox = async (groupKey: string, fileIds: number[] = []) => {
  if (showTrashMsgbox.value || isTrashDeleting.value) return;
  const requestId = ++dedupDeletePreviewRequest;
  const libraryId = libConfig._libraryId;
  const scanKey = similarScanKey.value;
  const deleteAll = groupKey === 'all';
  const similarGroupId = groupKey.startsWith('similar:') ? Number(groupKey.slice('similar:'.length)) : null;
  const isCurrent = () => requestId === dedupDeletePreviewRequest
    && libraryId === libConfig._libraryId
    && scanKey === similarScanKey.value
    && isDedupPanelOpen.value;
  try {
    const result = await dedupDelete({
      fileIds: deleteAll ? null : fileIds, deleteAll, similarGroupId, preview: true,
    });
    if (!isCurrent()) return;
    const preview = result?.preview;
    if (!preview?.itemCount) {
      toast.warning(localeMsg.value.info_panel.dedup.no_removable_files);
      return;
    }
    dedupDeletePreviewContext = { libraryId, scanKey };
    dedupDeletePreview.value = preview;
    dedupBulkFileCount.value = deleteAll ? preview.itemCount : 0;
    dedupTrashGroupKey.value = groupKey;
    dedupDeleteFileIds.value = fileIds;
    deletePermanently.value = config.settings.fileDeleteBehavior === 'permanent';
    if (!deletePermanently.value && !deleteAll && preview.fileCount === 1) {
      await handleTrashMsgboxOk();
      return;
    }
    showTrashMsgbox.value = true;
    fileDeleteThumbnails.value = {};
    const samples = await getFilesByIds(preview.previewFileIds);
    if (!isCurrent() || !showTrashMsgbox.value || !Array.isArray(samples)) return;
    const byId = new Map(samples.map(file => [Number(file.id), file]));
    dedupDeleteSamples.value = preview.previewFileIds.flatMap((id: number) => {
      const file = byId.get(id);
      if (!file) return [];
      return [{ id, name: file.name, file_path: file.file_path, thumbnail: file.thumbnail,
        rawPair: Boolean(config.settings.groupRawJpegPairs && file.media_subtype === 'raw_jpeg_pair') }];
    });
    loadDeleteThumbnails(dedupDeleteSamples.value, () => isCurrent() && showTrashMsgbox.value);
  } catch (error) {
    if (!isCurrent()) return;
    console.error('Failed to preview dedup deletion:', error);
    toast.error(getDeleteFilesErrorMessage(false));
  }
};

const closeTrashMsgbox = () => {
  dedupDeletePreviewRequest++;
  dedupDeletePreviewContext = null;
  dedupDeletePreview.value = null;
  dedupDeleteSamples.value = [];
  showTrashMsgbox.value = false;
  fileDeletePlan.value = null;
  dedupTrashGroupKey.value = '';
  dedupDeleteFileIds.value = [];
  dedupBulkFileCount.value = 0;
};

const isDedupBulkTrash = computed(() => dedupBulkFileCount.value > 0);
const isDedupTrash = computed(() => dedupDeleteFileIds.value.length > 0 || isDedupBulkTrash.value);

const trashMsgboxMessage = computed(() => {
  const preview = dedupDeletePreview.value;
  if (!preview) return '';
  const action = deletePermanently.value ? 'permanent_delete' : 'move_to_trash';
  const message = t(`msgbox.${action}.${isDedupBulkTrash.value ? 'removable_files_content' : 'files_content'}`,
    { count: preview.fileCount.toLocaleString() });
  return preview.bytes > 0
    ? `${message}\n${t('info_panel.dedup.reclaimable_size')}: ${formatFileSize(preview.bytes)}`
    : message;
});

const trashFailedMsgboxMessage = computed(() => {
  const deleteCount = pendingTrashFailedItems.value.length > 0
    ? pendingTrashFailedItems.value.length
    : (isDedupTrash.value ? dedupDeleteFileIds.value.length : selectedCount.value);
  if (deleteCount > 1 || isDedupTrash.value || selectMode.value) {
    return localeMsg.value.msgbox.trash_failed.files_content.replace('{count}', deleteCount.toLocaleString());
  }
  return localeMsg.value.msgbox.trash_failed.file_content.replace(
    '{file}',
    pendingTrashFailedItems.value[0]?.name || fileList.value[selectedItemIndex.value]?.name || '',
  );
});

const confirmTrashFailedPermanentDelete = async () => {
  const previousDeletePermanently = deletePermanently.value;
  const retryItems = [...pendingTrashFailedItems.value];
  const retryDedupGroupKey = pendingTrashFailedDedupGroupKey.value;
  const retryToken = pendingDedupRetryPreview.value?.token;
  showTrashFailedMsgbox.value = false;
  deletePermanently.value = true;
  try {
    if (retryItems.length > 0 && retryDedupGroupKey) {
      dedupTrashGroupKey.value = retryDedupGroupKey;
      dedupDeleteFileIds.value = retryItems.map(item => Number(item.id)).filter(id => id > 0);
    }
    if (retryItems.length && retryDedupGroupKey) await onTrashDedupFiles(retryToken);
  } finally {
    pendingTrashFailedItems.value = [];
    pendingTrashFailedDedupGroupKey.value = '';
    pendingDedupRetryPreview.value = null;
    pendingTrashFailedOtherFailureCount.value = 0;
    deletePermanently.value = previousDeletePermanently;
  }
};

const getFileItemsByIds = (ids: number[]) => {
  const targetIdSet = new Set(ids.map(id => Number(id)).filter(id => id > 0));
  return fileList.value.filter(file => targetIdSet.has(Number(file?.id)));
};

const cancelTrashFailedMsgbox = () => {
  showTrashFailedMsgbox.value = false;
  pendingTrashFailedItems.value = [];
  pendingTrashFailedDedupGroupKey.value = '';
  pendingDedupRetryPreview.value = null;
  pendingTrashFailedOtherFailureCount.value = 0;
  closeTrashMsgbox();
};

// tagging dialog
const showTaggingDialog = ref(false);
const fileIdsToTag = ref<number[]>([]);
const showAddToCollectionDialog = ref(false);
const fileIdsToAddToCollection = ref<number[]>([]);

// grid view
const gridScrollContainerRef = ref<HTMLElement | null>(null);
const gridViewRef = ref<any>(null);

const scrollPosition = ref(0);    // scrollbar position (item index)

const containerHeight = ref(0);   // container height
const containerWidth = ref(0);    // container width
const layoutContentHeight = ref(0); // reported content height from GridView
const layoutVersion = ref(0);     // version to force layout update
let layoutRefreshTimer: ReturnType<typeof setTimeout> | null = null;
const isGeometryGridStyle = computed(() => config.settings.grid.style === 2 || config.settings.grid.style === 3);
const usesGeometryNavigation = computed(() =>
  (groupedModeActive.value && !isFilmstripView.value) ||
  config.settings.grid.style === 2 ||
  (!isFilmstripView.value && config.settings.grid.style === 3)
);

function refreshFileGeometryLayout() {
  if (isGeometryGridStyle.value) layoutVersion.value++;
}
function scheduleLayoutRefresh() {
  if (!isGeometryGridStyle.value) return;
  if (layoutRefreshTimer) return;
  layoutRefreshTimer = setTimeout(() => {
    layoutVersion.value++;
    layoutRefreshTimer = null;
  }, 120);
}
const gap = 8;                    // Gap between items (must match GridView)
const gridSizeProfile = computed(() => thumbnailProfile(config.settings.thumbnailSize));
// The thumbnail size is remembered separately for every grid style (card / tile / justified / masonry).
// The "default" size of a style applies to every folder. With "sizePerFolder" on, a folder of an Album or a
// Library item that was resized to something else than the default is remembered (grid.folderSizes); a folder that
// goes back to the default is forgotten again. In the Disk tab a resize is not remembered at all (the next folder
// shows the default), and in the other views (search, tags, calendar, ...) it changes the default itself.
const FOLDER_SIZES_MAX = 400;
const sizeContext = computed<'folder' | 'disk' | 'default'>(() => {
  if (config.settings.grid.sizePerFolder === false) return 'default';
  if (config.main.sidebarIndex === SIDEBAR.DISK || (config.main.sidebarIndex === SIDEBAR.ALBUM && config.main.diskTreeActive)) return 'disk';
  return currentAlbumStateKey() ? 'folder' : 'default';
});
const sizeFolderKey = computed(() => sizeContext.value === 'folder' ? currentAlbumStateKey() : null);
// Resize in the Disk tab: kept only while that folder stays open.
const diskTempSize = ref<{ style: number; value: number } | null>(null);
watch(() => [sizeContext.value, libConfig.album.id, libConfig.album.folderPath, libConfig.album.selected], () => { diskTempSize.value = null; });
function defaultSizePosition(style: number): number {
  const own = config.settings.grid.sizePositions?.[style];
  return typeof own === 'number' ? own : config.settings.grid.sizePosition;
}
const activeSizePosition = computed({
  get: () => {
    const style = config.settings.grid.style;
    if (sizeContext.value === 'disk') {
      return diskTempSize.value && diskTempSize.value.style === style ? diskTempSize.value.value : defaultSizePosition(style);
    }
    const key = sizeFolderKey.value;
    const folderOwn = key ? config.settings.grid.folderSizes?.[key]?.[style] : undefined;
    return typeof folderOwn === 'number' ? folderOwn : defaultSizePosition(style);
  },
  set: (value: number) => {
    const style = config.settings.grid.style;
    if (sizeContext.value === 'disk') {
      diskTempSize.value = { style, value };
      return;
    }
    const key = sizeFolderKey.value;
    if (key) {
      const all: Record<string, Array<number | null>> = { ...(config.settings.grid.folderSizes || {}) };
      const list = Array.isArray(all[key]) ? [...all[key]] : [];
      for (let i = 0; i < 4; i++) if (typeof list[i] !== 'number') list[i] = null;
      // Back to the default (same slider position): the folder is not remembered for this style any more.
      list[style] = Math.round(value * 100) === Math.round(defaultSizePosition(style) * 100) ? null : value;
      delete all[key]; // re-inserted last = most recently used
      if (list.some((item) => typeof item === 'number')) all[key] = list;
      const keys = Object.keys(all);
      for (const old of keys.slice(0, Math.max(0, keys.length - FOLDER_SIZES_MAX))) delete all[old];
      config.settings.grid.folderSizes = all;
      return;
    }
    const list = Array.isArray(config.settings.grid.sizePositions) ? [...config.settings.grid.sizePositions] : [];
    for (let i = 0; i < 4; i++) if (typeof list[i] !== 'number') list[i] = config.settings.grid.sizePosition;
    list[style] = value;
    config.settings.grid.sizePositions = list;
  },
});
const gridSize = computed(() =>
  gridSizeFromPosition(activeSizePosition.value, config.settings.thumbnailSize),
);
const gridSizePosition = computed({
  get: () => Math.round(normalizeGridSizePosition(activeSizePosition.value) * 100),
  set: (value) => {
    activeSizePosition.value = normalizeGridSizePosition(Number(value) / 100);
  },
});

function setGridSize(value: unknown) {
  const profile = gridSizeProfile.value;
  const size = Math.min(profile.maxGridSize, Math.max(profile.minGridSize, Number(value) || profile.minGridSize));
  activeSizePosition.value = gridSizePositionFromGridSize(size, config.settings.thumbnailSize);
}

const itemWidth = computed(() => {
  if (config.settings.grid.style === 0) {
    return gridSize.value + 8; // size + padding/border(8), no gap
  } else if (config.settings.grid.style === 1) {
    return gridSize.value;
  } else if (isGeometryGridStyle.value) {
    return gridSize.value; // Approximation for geometry layouts
  }
  return 0;
});

const itemSize = computed(() => {
  if (config.settings.grid.style === 0) {
    let labelHeight = 0
    if (config.settings.grid.labelPrimary > 0 ) labelHeight += 18 * Math.min(3, Math.max(1, Number(config.settings.grid.labelLines) || 1));      // text-sm, wrapped lines
    if (config.settings.grid.labelSecondary > 0 ) labelHeight += 16;    // height of text-xs
    const aspect = Math.max(0.3, Number(config.settings.grid.cardAspect) || 1);
    return gridSize.value / aspect + 8 + labelHeight; // size + padding/border/gap(20) + labels
  } else if (config.settings.grid.style === 1) {
    return itemWidth.value + gap / 2;
  } else if (isGeometryGridStyle.value) {
    return gridSize.value;
  }
  return 0;
});

const columnCount = computed(() => {
  if (containerWidth.value <= 0 || itemWidth.value <= 0) return 4;
  return Math.max(1, Math.floor(containerWidth.value / itemWidth.value));
});

const visibleItemCount = computed(() => {
  if (containerHeight.value <= 0 || itemSize.value <= 0) return 20;
  const rows = Math.floor(containerHeight.value / itemSize.value);
  return rows * columnCount.value;
});

const timelineData = ref<any[]>([]);  // timeline markers for scrollbar
const groupTimelineData = computed(() => {
  if (!groupedModeActive.value) return [];
  if (groupedTimelineGroups.value.length > 0) {
    return groupedTimelineGroups.value.map((group: any) => ({
      label: group.label || '',
      position: Number(group.rowIndex || 0),
    }));
  }
  return groupedRows.value
    .map((row: any, index: number) => isGroupRow(row) && !row.isPlaceholder
      ? {
          label: row.label || '',
          position: index,
        }
      : null)
    .filter(Boolean);
});
const scrollbarTotal = computed(() => groupedModeActive.value ? totalRowCount.value : totalFileCount.value);
const scrollbarPageSize = computed(() => Math.max(1, Math.min(visibleItemCount.value, scrollbarTotal.value || visibleItemCount.value)));
const scrollbarMarkers = computed(() => {
  // Grouped views show no marker strip beside the scrollbar, so the thumbnails reach the scrollbar.
  if (groupedModeActive.value) return [];
  if (isSearchLikeView.value) return [];
  return timelineData.value;
});
const scrollbarSelectedIndex = computed(() => (
  groupedModeActive.value
    ? getGroupedRowIndexForFileIndex(selectedItemIndex.value)
    : selectedItemIndex.value
));

const toast = useToast();
const shortcutPlatform: ShortcutPlatform = isMac ? 'mac' : (isLinux ? 'linux' : 'windows');
const pendingFolderSyncs = new Map<number, Promise<any>>();
let lastSyncedAlbumFolder = '';
const shortcut = (actionId: ShortcutActionId) => getShortcutLabel(actionId, shortcutPlatform);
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

// Drag-drop file import
const isDragOver = ref(false);
const dragOverCount = ref(0);
const showDropWarning = ref(false);
const isContentInternalDrag = ref(false);
const draggedFileIds = ref(new Set<number>());
const isPastingClipboard = ref(false);
const acceptDrops = computed(() =>
  tempViewMode.value === 'none'
  && config.main.sidebarIndex === SIDEBAR.ALBUM
  && libConfig.album.id > 0
);

// DOM drop handler references (Windows/Linux — for cleanup in onBeforeUnmount)
let domDragEnter: ((e: DragEvent) => void) | null = null;
let domDragLeave: ((e: DragEvent) => void) | null = null;
let domDragOver: ((e: DragEvent) => void) | null = null;
let domDragEnd: ((e: DragEvent) => void) | null = null;
let domDrop: ((e: DragEvent) => void) | null = null;
let dragGhost: HTMLElement | null = null;
let dragGhostAction: HTMLElement | null = null;
let pointerDropTarget: HTMLElement | null = null;
let nativeDragFiles: Promise<any[] | null> | null = null;
let nativeDragPreview: number[] = [];
let pointerDragUsesSelection = false;
let pointerDragFiles: Array<{
  id: number;
  file_path: string;
  folder_id: number;
  album_id: number;
  size?: number;
}> | null = null;
let dragGhostHotspotX = 0;
let dragGhostHotspotY = 0;

function hasExternalDomDrop(event: DragEvent) {
  if (isNativeFileDragActive()) return false;
  return hasExternalDragIntent(event)
    || getExternalDropUris(event.dataTransfer).some(uri => fileUrlToPath(uri) || /^https?:\/\//.test(uri));
}

function hasExternalDragIntent(event: DragEvent) {
  if (isContentInternalDrag.value || isNativeFileDragActive()) return false;
  return hasExternalDropIntent(event.dataTransfer);
}

watch(externalDragKind, kind => {
  if (kind !== 'files') clearDropOverlay();
});

function clearDropOverlay() {
  dragOverCount.value = 0;
  isDragOver.value = false;
}

function isInternalReorderActive() {
  return uiStore.isInputActive('ManageLibraries')
    || uiStore.isInputActive('AlbumListDrag')
    || uiStore.isInputActive('CollectionTrayDrag');
}

async function resolveAlbumImportDestination(albumId: number, folderPath?: string) {
  if (albumId <= 0) return null;
  const album = await getAlbum(albumId);
  const destinationPath = folderPath || album?.path;
  if (!destinationPath) return null;

  const folder = await selectFolder(albumId, destinationPath);
  return folder?.id
    ? { albumId, folderId: Number(folder.id), folderPath: String(folder.path) }
    : null;
}

async function resolveCurrentAlbumImportDestination() {
  const albumId = Number(libConfig.album.id || 0);
  if (config.main.sidebarIndex !== SIDEBAR.ALBUM || albumId <= 0) return null;

  const folderPath = !libConfig.album.selected && libConfig.album.folderPath
    ? libConfig.album.folderPath
    : undefined;
  return resolveAlbumImportDestination(albumId, folderPath);
}

async function importDroppedFiles(filePaths: string[], folderId: number, folderPath: string) {
  const paths = [...new Set(filePaths)];
  if (!paths.length) return 0;
  try {
    const errors = await importFiles(paths, folderId, folderPath, libConfig._libraryId);
    return Math.max(0, paths.length - errors.length);
  } catch (error) {
    console.error('Failed to import dropped files:', error);
    return 0;
  }
}

async function refreshImportedFiles(albumId: number, folderPath: string) {
  await refreshFolderSidebarCounts([folderPath]);
  await refreshAffectedAlbums([albumId]);
  await refreshLibraryTotalCount();
  await updateContent();
}

let fileImportDisposed = false;
const isImportingFiles = ref(false);
const fileImportVisible = ref(false);
const fileImportTarget = ref('');
const fileImportProcessed = ref(0);
const fileImportTotal = ref(0);
const fileImportSuccess = ref(0);
const fileImportErrors = ref<string[]>([]);

async function importFilesToFolder(target: { albumId: number; folderPath: string }) {
  if (isImportingFiles.value) return;
  const libraryId = libConfig._libraryId;
  const isCurrent = () => !fileImportDisposed && libConfig._libraryId === libraryId;
  isImportingFiles.value = true;
  let progressTimer: ReturnType<typeof setTimeout> | undefined;
  try {
    const formats = await getSupportedFormatExtensions();
    const extensions = [...formats.image, ...formats.raw, ...formats.video];
    if (!extensions.length) throw new Error(t('import_files.formats_failed'));
    const selected = await openDialog({
      title: t('import_files.title'),
      multiple: true,
      directory: false,
      filters: [{ name: t('import_files.media'), extensions }],
    });
    if (!isCurrent() || !selected || (Array.isArray(selected) && !selected.length)) return;
    const paths = [...new Set(Array.isArray(selected) ? selected : [selected])];
    if (!await isDirectoryAccessible(target.folderPath)) throw new Error(t('import_files.destination_unavailable'));
    const destination = await resolveAlbumImportDestination(target.albumId, target.folderPath);
    if (!isCurrent()) return;
    if (!destination) throw new Error(t('import_files.destination_unavailable'));
    fileImportTarget.value = destination.folderPath;
    fileImportProcessed.value = 0;
    fileImportTotal.value = paths.length;
    fileImportSuccess.value = 0;
    fileImportErrors.value = [];
    fileImportVisible.value = false;
    progressTimer = setTimeout(() => { fileImportVisible.value = true; }, 700);
    const errors = await importFiles(paths, destination.folderId, destination.folderPath, libraryId, (processed: number) => {
      if (isCurrent()) fileImportProcessed.value = processed;
    });
    clearTimeout(progressTimer);
    if (!isCurrent()) return;
    fileImportProcessed.value = paths.length;
    fileImportErrors.value = errors.map(([path, error]: [string, string]) => `${path}\n${error}`);
    fileImportSuccess.value = paths.length - errors.length;
    if (fileImportSuccess.value > 0) {
      await refreshFolderSidebarCounts([destination.folderPath]);
      if (!isCurrent()) return;
      await refreshAffectedAlbums([destination.albumId], true);
      if (!isCurrent()) return;
      await refreshLibraryTotalCount();
      if (!isCurrent()) return;
      await refreshImportedAlbumContent(destination.albumId);
    }
    if (!isCurrent()) return;
    fileImportVisible.value = fileImportErrors.value.length > 0;
    if (fileImportErrors.value.length) {
      toast.warning(t('import_files.summary', { imported: fileImportSuccess.value, failed: fileImportErrors.value.length }));
    } else {
      toast.success(t('msgbox.drop_import.success', { count: fileImportSuccess.value }));
    }
  } catch (error) {
    if (isCurrent()) {
      fileImportVisible.value = false;
      toast.error(String(error));
    }
  } finally {
    clearTimeout(progressTimer);
    isImportingFiles.value = false;
  }
}

async function pasteClipboardImage(target?: { albumId: number; folderPath?: string }) {
  if (isPastingClipboard.value) return;
  if (!target && !acceptDrops.value) {
    showDropWarning.value = true;
    return;
  }

  isPastingClipboard.value = true;
  let destination: Awaited<ReturnType<typeof resolveAlbumImportDestination>> = null;
  try {
    destination = target
      ? await resolveAlbumImportDestination(Number(target.albumId || 0), target.folderPath)
      : await resolveCurrentAlbumImportDestination();
    if (!destination || !await isDirectoryAccessible(destination.folderPath)) {
      toast.warning(t('import_files.destination_unavailable'));
      return;
    }

    const files = await importClipboard(destination.folderId, destination.folderPath);
    if (files.length === 0) {
      toast.warning(t('msgbox.drop_import.no_clipboard_image'));
      return;
    }
    await refreshImportedFiles(destination.albumId, destination.folderPath);
    toast.success(t('msgbox.drop_import.success', { count: files.length }));
  } catch (error) {
    console.error('Failed to import clipboard image:', error);
    if (!destination || !await isDirectoryAccessible(destination.folderPath)) {
      toast.warning(t('import_files.destination_unavailable'));
    } else {
      if (String(error).startsWith('clipboard_pair_failed:')) {
        await refreshImportedFiles(destination.albumId, destination.folderPath)
          .catch(refreshError => console.error('Failed to refresh pasted files:', refreshError));
      }
      toast.error(t('import_files.copy_failed'));
    }
  } finally {
    isPastingClipboard.value = false;
  }
}

function removeDragGhost() {
  if (dragGhostAction?.firstElementChild) {
    render(null, dragGhostAction.firstElementChild as HTMLElement);
  }
  dragGhost?.remove();
  dragGhost = null;
  dragGhostAction = null;
  setPointerDropTarget(null);
  document.removeEventListener('pointermove', updateContentDragPosition);
  document.documentElement.removeEventListener('mouseleave', onContentWindowLeave);
  window.removeEventListener('blur', onContentWindowBlur);
  document.removeEventListener('keydown', onContentDragAltKey);
  document.removeEventListener('keydown', updateDragGhostModifier);
  document.removeEventListener('keyup', updateDragGhostModifier);
}

function setPointerDropTarget(target: HTMLElement | null) {
  if (pointerDropTarget === target) return;
  pointerDropTarget?.classList.remove('!bg-primary/10', '!border-primary/60');
  pointerDropTarget = target;
  pointerDropTarget?.classList.add('!bg-primary/10', '!border-primary/60');
}

function isCopyDragModifier(event: Pick<MouseEvent, 'altKey' | 'ctrlKey'>) {
  return isMac ? event.altKey : event.ctrlKey;
}

function updateDragGhostAction(event: Pick<MouseEvent, 'altKey' | 'ctrlKey'>) {
  if (!dragGhostAction) return;
  const copy = isCopyDragModifier(event);
  const showLabel = !!pointerDropTarget;
  const isCollectionDropTarget = !!pointerDropTarget?.dataset.collectionDropId || pointerDropTarget?.dataset.collectionDropNew === 'true';
  const icon = dragGhostAction.firstElementChild as HTMLElement | null;
  const label = dragGhostAction.lastElementChild as HTMLElement | null;
  if (icon) {
    render(createVNode(isCollectionDropTarget || (showLabel && copy) ? IconAdd : IconPrev, {
      class: 'w-4 h-4',
    }), icon);
  }
  if (label) {
    label.textContent = showLabel
      ? (isCollectionDropTarget
        ? t('collection.drop_action')
        : copy
        ? t('info_panel.drag_action.copy')
        : t('info_panel.drag_action.move'))
      : '';
    label.style.display = showLabel ? 'inline' : 'none';
  }
  dragGhostAction.style.padding = showLabel ? '0 9px 0 6px' : '0 5px';
  dragGhostAction.style.gap = showLabel ? '5px' : '0';
  dragGhostAction.style.background = showLabel && (copy || isCollectionDropTarget)
    ? 'var(--color-success)'
    : 'color-mix(in oklab, var(--color-base-300) 94%, transparent)';
  dragGhostAction.style.color = showLabel && (copy || isCollectionDropTarget)
    ? 'var(--color-success-content)'
    : 'var(--color-base-content)';
}

function updateDragGhostModifier(event: KeyboardEvent) {
  updateDragGhostAction(event);
}

function sanitizeDragGhostClone(element: HTMLElement) {
  const clone = element.cloneNode(true) as HTMLElement;
  clone.removeAttribute('id');
  clone.querySelectorAll('[id]').forEach(child => child.removeAttribute('id'));
  clone.querySelectorAll('button, input, [role="button"]').forEach(child => child.remove());
  clone.querySelectorAll('video').forEach(video => {
    video.muted = true;
    video.defaultMuted = true;
    video.volume = 0;
    video.pause();
    video.removeAttribute('autoplay');
  });
  clone.style.pointerEvents = 'none';
  clone.style.margin = '0';
  clone.style.width = `${element.getBoundingClientRect().width}px`;
  clone.style.height = `${element.getBoundingClientRect().height}px`;
  return clone;
}

function createDragGhost(
  draggedElement: HTMLElement,
  draggedFile: any,
  files: any[],
  fileCount = files.length,
  hotspot = { xRatio: 0.5, yRatio: 0.5 },
) {
  removeDragGhost();

  const firstFile = files[0] || draggedFile;
  const firstIndex = fileList.value.findIndex(file => Number(file?.id) === Number(firstFile?.id));
  const renderedFirst = firstIndex >= 0
    ? document.getElementById(`item-${firstIndex}`)
    : null;
  const sourceElement = renderedFirst || draggedElement;
  const front = sanitizeDragGhostClone(sourceElement);

  if (!renderedFirst && firstFile?.thumbnail) {
    const image = front.querySelector('img');
    if (image) image.src = firstFile.thumbnail;
  }

  const sourceRect = sourceElement.getBoundingClientRect();
  const scale = Math.min(1, 200 / Math.max(sourceRect.width, sourceRect.height, 1));
  const width = Math.max(1, Math.round(sourceRect.width * scale));
  const height = Math.max(1, Math.round(sourceRect.height * scale));
  dragGhostHotspotX = width * hotspot.xRatio;
  dragGhostHotspotY = height * hotspot.yRatio;
  const thumbnailElement = sourceElement.querySelector('[data-thumbnail-container]') as HTMLElement | null;
  const computedRadius = Number.parseFloat(
    getComputedStyle(thumbnailElement || sourceElement).borderTopLeftRadius,
  );
  const radius = Math.round((Number.isFinite(computedRadius) ? computedRadius : 8) * scale);
  const clipPath = `inset(0 round ${radius}px)`;
  front.style.width = `${sourceRect.width}px`;
  front.style.height = `${sourceRect.height}px`;
  front.style.transform = `scale(${scale})`;
  front.style.transformOrigin = 'top left';
  front.style.borderRadius = `${radius / scale}px`;
  front.style.overflow = 'hidden';
  front.querySelectorAll('img, video').forEach(media => {
    (media as HTMLElement).style.borderRadius = `${radius / scale}px`;
  });

  const ghost = document.createElement('div');
  ghost.style.position = 'fixed';
  ghost.style.left = '0';
  ghost.style.top = '0';
  ghost.style.width = `${width + (fileCount > 1 ? 12 : 0)}px`;
  ghost.style.height = `${height + (fileCount > 1 ? 12 : 0)}px`;
  ghost.style.pointerEvents = 'none';
  ghost.style.opacity = '0.5';
  ghost.style.zIndex = '2147483647';
  ghost.style.willChange = 'transform';

  if (fileCount > 1) {
    for (const offset of [12, 6]) {
      const layer = document.createElement('div');
      layer.style.position = 'absolute';
      layer.style.inset = `${offset}px 0 0 ${offset}px`;
      layer.style.width = `${width}px`;
      layer.style.height = `${height}px`;
      layer.style.borderRadius = `${radius}px`;
      layer.style.clipPath = clipPath;
      layer.style.background = 'color-mix(in oklab, var(--color-base-200) 92%, transparent)';
      layer.style.border = '1px solid color-mix(in oklab, var(--color-base-content) 25%, transparent)';
      layer.style.boxShadow = '0 4px 12px rgb(0 0 0 / 0.2)';
      ghost.appendChild(layer);
    }
  }

  const frontWrapper = document.createElement('div');
  frontWrapper.style.position = 'absolute';
  frontWrapper.style.left = '0';
  frontWrapper.style.top = '0';
  frontWrapper.style.width = `${width}px`;
  frontWrapper.style.height = `${height}px`;
  frontWrapper.style.overflow = 'hidden';
  frontWrapper.style.borderRadius = `${radius}px`;
  frontWrapper.style.clipPath = clipPath;
  frontWrapper.style.boxShadow = '0 8px 20px rgb(0 0 0 / 0.3)';
  frontWrapper.appendChild(front);
  ghost.appendChild(frontWrapper);

  if (fileCount > 1) {
    const badge = document.createElement('div');
    badge.textContent = fileCount.toLocaleString();
    badge.style.position = 'absolute';
    badge.style.right = '0';
    badge.style.bottom = '0';
    badge.style.minWidth = '24px';
    badge.style.height = '24px';
    badge.style.padding = '0 7px';
    badge.style.display = 'flex';
    badge.style.alignItems = 'center';
    badge.style.justifyContent = 'center';
    badge.style.borderRadius = '9999px';
    badge.style.background = 'var(--color-primary)';
    badge.style.color = 'var(--color-primary-content)';
    badge.style.border = '2px solid var(--color-base-100)';
    badge.style.fontSize = '12px';
    badge.style.fontWeight = '700';
    badge.style.lineHeight = '1';
    badge.style.boxShadow = '0 3px 10px rgb(0 0 0 / 0.35)';
    ghost.appendChild(badge);
  }

  const action = document.createElement('div');
  action.style.position = 'absolute';
  action.style.left = `${width / 2}px`;
  action.style.top = `${height / 2}px`;
  action.style.transform = 'translate(-50%, -50%)';
  action.style.height = '24px';
  action.style.padding = '0 9px 0 6px';
  action.style.display = 'inline-flex';
  action.style.alignItems = 'center';
  action.style.gap = '5px';
  action.style.borderRadius = '9999px';
  action.style.border = '1px solid color-mix(in oklab, var(--color-base-content) 18%, transparent)';
  action.style.fontSize = '12px';
  action.style.fontWeight = '650';
  action.style.lineHeight = '1';
  action.style.whiteSpace = 'nowrap';
  action.style.boxShadow = '0 3px 12px rgb(0 0 0 / 0.3)';
  action.style.backdropFilter = 'blur(8px)';

  const actionIcon = document.createElement('span');
  actionIcon.style.width = '14px';
  actionIcon.style.height = '14px';
  actionIcon.style.display = 'inline-flex';
  actionIcon.style.alignItems = 'center';
  actionIcon.style.justifyContent = 'center';
  actionIcon.style.fontSize = '15px';
  actionIcon.style.fontWeight = '800';

  const actionLabel = document.createElement('span');
  action.append(actionIcon, actionLabel);
  ghost.appendChild(action);

  document.body.appendChild(ghost);
  dragGhost = ghost;
  dragGhostAction = action;
}

function onContentWindowLeave(event: MouseEvent) {
  if (isContentInternalDrag.value && (event.buttons & 1)) void handOffNativeDrag();
}

// The window loses focus while a photo is being dragged (Alt+Tab to another application, a click on the taskbar):
// hand the drag over to the system, so the photo can still be dropped in the other application. The button is
// still held then (a release ends the internal drag first).
function onContentWindowBlur() {
  if (isContentInternalDrag.value) void handOffNativeDrag(true);
}

// Alt is pressed during the drag (the start of Alt+Tab): hand the drag over before the window switcher takes the
// focus. Alt is no drop modifier on Windows and Linux (the copy modifier is Ctrl).
function onContentDragAltKey(event: KeyboardEvent) {
  if (!isMac && event.key === 'Alt' && !event.repeat && isContentInternalDrag.value) void handOffNativeDrag(true);
}

async function handOffNativeDrag(keepOnBlur = false) {
  const exceedsLimit = pointerDragUsesSelection && selectedCount.value > MAX_NATIVE_DRAG_FILES;
  const filesPromise = nativeDragFiles;
  const preview = nativeDragPreview;
  let released = false;
  const onRelease = () => { released = true; };
  window.addEventListener('pointerup', onRelease, true);
  window.addEventListener('pointercancel', onRelease, true);
  gridViewRef.value?.cancelPointerDrag();
  // No PointerEvent means cleanup only: never execute an internal drop.
  await clearContentInternalDrag();
  try {
    if (exceedsLimit) {
      toast.warning(t('tooltip.drag_out.too_many', { count: MAX_NATIVE_DRAG_FILES }));
      return;
    }
    const files = await filesPromise;
    if (released || !files?.length) return;
    if (files.some(isOriginalUnavailable)) {
      toast.warning(t('offline.requires_original'));
      return;
    }
    await startNativeFileDrag(files.map(file => file.file_path), preview, { keepOnBlur });
  } catch (error) {
    console.error('Native file drag failed:', error);
    toast.error(t('tooltip.drag_out.failed'));
  } finally {
    window.removeEventListener('pointerup', onRelease, true);
    window.removeEventListener('pointercancel', onRelease, true);
  }
}

function updateContentDragPosition(event: PointerEvent) {
  if (isContentInternalDrag.value && (event.buttons & 1) && isWindowDragEdge(event)) {
    void handOffNativeDrag();
    return;
  }
  if (!dragGhost || (event.clientX === 0 && event.clientY === 0)) return;
  dragGhost.style.transform = `translate3d(${Math.round(event.clientX - dragGhostHotspotX)}px, ${Math.round(event.clientY - dragGhostHotspotY)}px, 0)`;
  const elementAtPointer = document.elementFromPoint(event.clientX, event.clientY);
  if (elementAtPointer?.closest('[data-collection-tray-root]') && !config.collectionTray.expanded) {
    config.collectionTray.expanded = true;
    requestAnimationFrame(() => {
      if (dragGhost) {
        setPointerDropTarget(null);
        updateContentDragPosition(event);
      }
    });
  }
  const target = elementAtPointer
    ?.closest('[data-file-drop-path][data-file-drop-album-id], [data-collection-drop-id], [data-collection-drop-new]') as HTMLElement | null;
  setPointerDropTarget(target);
  updateDragGhostAction(event);
  if (canReorderByDrag.value) updateReorderTarget(event.clientX, event.clientY);
}

// ---- Custom order: reorder files in a folder by dragging them inside the grid ---------------
const reorderIndicator = ref<{ x: number; y: number; height: number } | null>(null);
let reorderTarget: { folderId: number; beforeFileId: number | null; listId?: number } | null = null;
let reorderPointer = { x: 0, y: 0 };
let reorderScrollFrame = 0;

const customOrderFolderId = computed(() => {
  if (!isCustomSort.value || config.main.sidebarIndex !== SIDEBAR.ALBUM || libConfig.album.selected) return 0;
  return Number(libConfig.album.folderId || 0);
});

// Album root selected: the order of all its folders can be reset at once.
const customOrderAlbumId = computed(() => {
  if (!isCustomSort.value || config.main.sidebarIndex !== SIDEBAR.ALBUM || !libConfig.album.selected) return 0;
  return Number(libConfig.album.id || 0);
});

const canReorderByDrag = computed(() =>
  isCustomSort.value
  && (config.main.sidebarIndex === SIDEBAR.ALBUM || libraryOrderListId.value > 0)
  && tempViewMode.value === 'none'
  && !isCollectionPane.value
  && currentQuerySource.value === 'query'
  && !isFilmstripView.value
);

function clearReorderIndicator() {
  reorderIndicator.value = null;
  reorderTarget = null;
}

function stopReorderAutoScroll() {
  if (reorderScrollFrame) cancelAnimationFrame(reorderScrollFrame);
  reorderScrollFrame = 0;
}

function updateReorderTarget(x: number, y: number) {
  reorderPointer = { x, y };
  if (pointerDropTarget) { clearReorderIndicator(); return; }
  const elementAtPointer = document.elementFromPoint(x, y);
  const itemElement = elementAtPointer?.closest('[id^="item-"]') as HTMLElement | null;
  if (!itemElement) return;
  const index = Number(itemElement.id.slice('item-'.length));
  const hovered = fileList.value[index];
  if (!Number.isInteger(index) || !isRealFileItem(hovered)) { clearReorderIndicator(); return; }
  // In a grouped Library list files can only be moved inside their own group.
  const sameSection = (other: any) => libraryOrderListId.value > 0
    ? (!groupedModeActive.value
      || (fileIdToGroupId.get(Number(other.id)) ?? '') === (fileIdToGroupId.get(Number(hovered.id)) ?? ''))
    : Number(other.folder_id) === Number(hovered.folder_id);
  if (groupedModeActive.value && libraryOrderListId.value > 0) {
    const hoveredGroup = fileIdToGroupId.get(Number(hovered.id));
    const dragged = pointerDragFiles || [];
    if (!hoveredGroup || dragged.length === 0
      || dragged.some((file: any) => fileIdToGroupId.get(Number(file.id)) !== hoveredGroup)) {
      clearReorderIndicator();
      return;
    }
  }
  const rect = itemElement.getBoundingClientRect();
  const after = x > rect.left + rect.width / 2;
  let beforeFile: any = null;
  let markX = rect.left;
  if (after) {
    const next = fileList.value[index + 1];
    if (!next) {
      markX = rect.right;                       // after the last file
    } else if (isRealFileItem(next) && sameSection(next)) {
      beforeFile = next;
      markX = rect.right;
    } else if (!isRealFileItem(next)) {
      beforeFile = hovered;                     // neighbour not loaded yet: use the hovered one
    } else {
      markX = rect.right;                       // last file of this folder
    }
  } else {
    beforeFile = hovered;
  }
  reorderTarget = {
    folderId: Number(hovered.folder_id),
    beforeFileId: beforeFile ? Number(beforeFile.id) : null,
    listId: libraryOrderListId.value,
  };
  reorderIndicator.value = { x: markX, y: rect.top + 2, height: Math.max(8, rect.height - 4) };
}

function reorderAutoScrollTick() {
  reorderScrollFrame = 0;
  if (!isContentInternalDrag.value || !canReorderByDrag.value) return;
  const gridElement = (gridViewRef.value as any)?.$el as HTMLElement | undefined;
  if (gridElement) {
    const rect = gridElement.getBoundingClientRect();
    const edge = 56;
    const inside = reorderPointer.x >= rect.left && reorderPointer.x <= rect.right;
    let delta = 0;
    if (inside && reorderPointer.y < rect.top + edge) delta = -Math.ceil((rect.top + edge - reorderPointer.y) / 3);
    else if (inside && reorderPointer.y > rect.bottom - edge) delta = Math.ceil((reorderPointer.y - (rect.bottom - edge)) / 3);
    if (delta !== 0) {
      const top = gridViewRef.value?.getScrollTop() ?? 0;
      gridViewRef.value?.scrollToPosition(Math.max(0, top + delta));
      updateReorderTarget(reorderPointer.x, reorderPointer.y);
    }
  }
  reorderScrollFrame = requestAnimationFrame(reorderAutoScrollTick);
}

// Alt+arrows: moves the focused photo (or the whole selection) inside Custom order.
let keyboardMoveChain: Promise<void> = Promise.resolve();

function queueKeyboardReorder(direction: 'left' | 'right' | 'up' | 'down') {
  keyboardMoveChain = keyboardMoveChain
    .then(() => moveSelectionInCustomOrder(direction))
    .catch(error => console.error('keyboard reorder error:', error));
}

async function moveSelectionInCustomOrder(direction: 'left' | 'right' | 'up' | 'down') {
  if (!canReorderByDrag.value || isLoading.value) return;
  const list = fileList.value;
  const focusIndex = selectedItemIndex.value;
  const focused = list[focusIndex];
  if (!isRealFileItem(focused)) return;

  // Step size: one photo for left/right, one row for up/down.
  let delta = direction === 'left' ? -1 : direction === 'right' ? 1 : 0;
  if (delta === 0) {
    const up = direction === 'up';
    if (usesGeometryNavigation.value) {
      const next = gridViewRef.value?.getNextItemIndex(focusIndex, up ? 'up' : 'down') ?? -1;
      if (next < 0 || next === focusIndex) return;
      delta = next - focusIndex;
    } else {
      const columns = Math.max(1, Number(gridViewRef.value?.getColumnCount?.() || 1));
      delta = up ? -columns : columns;
    }
  }

  // Files to move: the selection when the focused photo belongs to it, else just the focused photo.
  const selected = getActionableSelectedItems();
  if (focused.isSelected && selectedFileIds.size > selected.length) return; // part of the selection isn't loaded
  const files = focused.isSelected && selected.length > 0 ? selected : [focused];
  const movedIds = new Set(files.map((file: any) => Number(file.id)));
  const moved = new Set<number>();
  list.forEach((item, i) => { if (isRealFileItem(item) && movedIds.has(Number(item.id))) moved.add(i); });
  if (moved.size !== movedIds.size) return;
  const movedIdx = Array.from(moved).sort((x, y) => x - y);

  const listId = libraryOrderListId.value;
  const folderId = Number(focused.folder_id);
  const groupOf = (item: any) => fileIdToGroupId.get(Number(item.id)) ?? '';
  const sameSection = (item: any) => {
    if (!isRealFileItem(item)) return false;
    if (listId > 0) return !groupedModeActive.value || groupOf(item) === groupOf(focused);
    return Number(item.folder_id) === folderId;
  };
  // Everything that moves has to live in the same group / folder.
  if (!movedIdx.every(i => sameSection(list[i]))) return;

  const n = list.length;
  let beforeFileId: number | null = null;
  if (delta < 0) {
    const first = movedIdx[0];
    let idx = Math.max(0, first + delta);
    while (idx < first && (moved.has(idx) || !sameSection(list[idx]))) {
      if (!moved.has(idx) && !isRealFileItem(list[idx])) return; // unloaded slot in the way
      idx++;
    }
    if (idx >= first) return;
    beforeFileId = Number(list[idx].id);
  } else {
    const last = movedIdx[movedIdx.length - 1];
    let t = Math.min(n - 1, last + delta);
    while (t > last && (moved.has(t) || !sameSection(list[t]))) {
      if (!moved.has(t) && !isRealFileItem(list[t])) return;
      t--;
    }
    if (t <= last) return;
    let b = t + 1;
    while (b < n && moved.has(b)) b++;
    if (b < n) {
      if (!isRealFileItem(list[b])) return;
      // The next photo belongs to another group/folder: move to the end of this one.
      beforeFileId = sameSection(list[b]) ? Number(list[b].id) : null;
    }
  }

  await applyCustomReorder(
    { folderId, beforeFileId, listId },
    files as Array<{ id: number; folder_id: number }>,
  );
}

async function applyCustomReorder(
  target: { folderId: number; beforeFileId: number | null; listId?: number },
  files: Array<{ id: number; folder_id: number }>,
) {
  const listId = target.listId || 0;
  const ids = files
    .filter((file) => listId > 0 || Number(file.folder_id) === target.folderId)
    .map((file) => Number(file.id))
    .filter((id) => id > 0);
  if (ids.length === 0 || (target.beforeFileId !== null && ids.includes(target.beforeFileId))) return;
  const moved = listId > 0
    ? await moveLibraryCustomOrder(listId, currentQueryParams.value, ids, target.beforeFileId)
    : await moveFilesCustomOrder(target.folderId, ids, target.beforeFileId);
  if (!moved) {
    toast.error(t('toolbar.filter.custom_order_failed'));
    return;
  }
  groupFileIdsCache.clear();
  if (reorderLoadedFiles(ids, listId > 0 ? 0 : target.folderId, target.beforeFileId)) return;
  // Large lists (Library) have unloaded slots; re-sort from the id order and keep the loaded items.
  if (listId > 0 && await reorderLoadedListInPlace()) return;
  rememberFocusedFileForPresentationRefresh();
  pendingRestoreScrollTop.value = gridViewRef.value?.getScrollTop() ?? null;
  await updateContent(true);
}

// File index range of the group that contains `fileIndex` (grouped mode).
function getGroupedFileRange(fileIndex: number) {
  let cursor = 0;
  for (const group of groupedTimelineGroups.value) {
    const count = Number(group.count || 0);
    if (fileIndex >= cursor && fileIndex < cursor + count) {
      return { groupId: String(group.groupId || ''), rowIndex: Number(group.rowIndex || 0), start: cursor, count };
    }
    cursor += count;
  }
  return null;
}

// Mirrors the backend move in the already loaded list so the grid does not reload.
// Returns false when the list can't be updated reliably (unloaded slots in the way).
function reorderLoadedFiles(ids: number[], folderId: number, beforeFileId: number | null): boolean {
  const grouped = groupedModeActive.value;
  const list = fileList.value;
  const idSet = new Set(ids);
  const byId = new Map<number, any>();
  const movedIdx = new Set<number>();
  list.forEach((item, i) => {
    if (isRealFileItem(item) && idSet.has(Number(item.id))) {
      byId.set(Number(item.id), item);
      movedIdx.add(i);
    }
  });
  if (byId.size !== ids.length) return false;
  const sortedIdx = Array.from(movedIdx).sort((a, b) => a - b);
  // Grouped list: the move stays inside one group, which is a contiguous block of the list.
  let range: ReturnType<typeof getGroupedFileRange> = null;
  if (grouped) {
    range = getGroupedFileRange(sortedIdx[0]);
    if (!range || sortedIdx[sortedIdx.length - 1] >= range.start + range.count) return false;
  }
  let target: number;
  if (beforeFileId !== null) {
    target = list.findIndex(item => isRealFileItem(item) && Number(item.id) === beforeFileId);
    if (target < 0) return false;
    if (range && (target < range.start || target >= range.start + range.count)) return false;
  } else if (range) {
    target = range.start + range.count; // end of the group
  } else {
    let last = -1;
    list.forEach((item, i) => { if (isRealFileItem(item) && (folderId === 0 || Number(item.folder_id) === folderId)) last = i; });
    if (last < 0) return false;
    target = last + 1;
    const after = list[target];
    if (after !== undefined && !isRealFileItem(after)) return false;
  }
  const lo = Math.min(sortedIdx[0], target);
  const hi = Math.max(sortedIdx[sortedIdx.length - 1], target - 1);
  for (let i = lo; i <= hi; i++) if (!isRealFileItem(list[i])) return false;
  const focusedId = Number(list[selectedItemIndex.value]?.id || 0);
  const kept = list.filter((_, i) => !movedIdx.has(i));
  const insertAt = target - sortedIdx.filter(i => i < target).length;
  kept.splice(insertAt, 0, ...ids.map(id => byId.get(id)));
  fileList.value = kept;
  if (range) {
    // The item rows keep their positions; each shows the photo that now sits at its index.
    for (let f = lo; f <= hi; f++) {
      const row = groupedRows.value[range.rowIndex + 1 + (f - range.start)];
      const file = fileList.value[f];
      if (!isItemRow(row) || Number(row.file_index) !== f || !isRealFileItem(file)) continue;
      row.file = file;
      const rowId = String(row.id || '');
      if (rowId.startsWith('item-row-')) row.id = `item-row-${file.id}`;
      else if (rowId.startsWith('search-item-')) row.id = `search-item-${row.group_id || range.groupId}-${file.id}`;
    }
    // The rows were changed in place: the layout (Justified widths) does not see that by itself, so the boxes kept
    // the sizes of the photos that were there before until a refresh.
    layoutVersion.value++;
  }
  if (focusedId > 0) {
    const position = kept.findIndex(item => isRealFileItem(item) && Number(item.id) === focusedId);
    if (position >= 0) selectedItemIndex.value = position;
  }
  return true;
}

// Re-sorts the already loaded list from the authoritative id order of the current
// query (sort change, custom order reset) without reloading any thumbnails.
// Returns false when it can't be done reliably; the caller then falls back to a
// full refresh.
async function reorderLoadedListInPlace(syncSortParams = false): Promise<boolean> {
  if (currentQuerySource.value !== 'query' || groupedModeActive.value || tempViewMode.value !== 'none'
    || !contentReady.value || isLoading.value || fileList.value.length === 0) return false;
  if (syncSortParams) {
    if (Number(config.search.sortType) === RANDOM_SORT) return false;
    currentQueryParams.value = {
      ...currentQueryParams.value,
      sortType: Number(config.search.sortType),
      sortOrder: Number(config.search.sortOrder),
      listId: libraryOrderListId.value,
    };
  }
  const requestId = currentContentRequestId;
  const focusedId = Number(fileList.value[selectedItemIndex.value]?.id || 0);
  let orderedIds: any;
  try {
    orderedIds = await getCurrentQueryFileIds();
  } catch (error) {
    console.error('reorderLoadedListInPlace error:', error);
    return false;
  }
  if (requestId !== currentContentRequestId) return true; // superseded by a newer refresh
  if (!Array.isArray(orderedIds) || orderedIds.length !== fileList.value.length) return false;
  const availableIds = new Set<number>(orderedIds.map(Number));
  const retained = new Map<number, any>();
  for (const file of fileList.value) {
    if (!isRealFileItem(file)) continue;
    if (!availableIds.has(Number(file.id))) return false;
    retained.set(Number(file.id), file);
  }
  fileList.value = orderedIds.map((id: any) => retained.get(Number(id)) ?? null);
  lastVisibleRange = { start: -1, end: -1 };
  lastSelectedIndex.value = -1;
  keyboardSelectionAnchorIndex.value = -1;
  const position = focusedId > 0 ? orderedIds.findIndex((id: any) => Number(id) === focusedId) : -1;
  if (position >= 0) selectedItemIndex.value = position;
  if (!isSearchLikeView.value) {
    void getCurrentQueryTimeLine().then(data => {
      if (requestId === currentContentRequestId) timelineData.value = data;
    }).catch(error => console.error('Failed to refresh timeline:', error));
  }
  await nextTick();
  if (requestId !== currentContentRequestId) return true;
  gridViewRef.value?.refreshLayout?.();
  if (position >= 0) gridViewRef.value?.scrollToItem(position);
  // Reset the image viewer context (its list order changed too) without showing it.
  openImageViewer(selectedItemIndex.value, false, true);
  return true;
}

async function resetFolderCustomOrder() {
  const folderId = customOrderFolderId.value;
  const listId = libraryOrderListId.value;
  const albumId = customOrderAlbumId.value;
  if (folderId <= 0 && listId <= 0 && albumId <= 0) return;
  const done = listId > 0 && folderId <= 0
    ? await resetLibraryCustomOrder(listId)
    : folderId > 0
      ? await resetCustomOrder(folderId)
      : await resetAlbumCustomOrder(albumId);
  if (!done) {
    toast.error(t('toolbar.filter.custom_order_failed'));
    return;
  }
  groupFileIdsCache.clear();
  if (await reorderLoadedListInPlace()) return;
  rememberFocusedFileForPresentationRefresh();
  pendingRestoreScrollTop.value = gridViewRef.value?.getScrollTop() ?? null;
  await updateContent(true);
}

function markContentInternalDrag({
  event,
  index,
  hotspotXRatio,
  hotspotYRatio,
}: {
  event: PointerEvent;
  index: number;
  hotspotXRatio: number;
  hotspotYRatio: number;
}) {
  const draggedFile = fileList.value[index];
  const fileItem = document.getElementById(`item-${index}`);
  if (!fileItem || !isRealFileItem(draggedFile)) return;
  isContentInternalDrag.value = true;
  const selected = getActionableSelectedItems();
  pointerDragUsesSelection = Boolean(draggedFile.isSelected && selectedCount.value > 0);
  const files = pointerDragUsesSelection && selected.length > 0 ? selected : [draggedFile];
  draggedFileIds.value = new Set(files.map((file: any) => Number(file.id)).filter(id => id > 0));

  const canDragOut = !pointerDragUsesSelection || selectedCount.value <= MAX_NATIVE_DRAG_FILES;
  nativeDragPreview = canDragOut ? createDragPreview(fileItem.querySelector('img')) : [];
  nativeDragFiles = canDragOut
    ? (pointerDragUsesSelection ? getActionableSelectedItemsForAction() : Promise.resolve([draggedFile]))
    : null;
  pointerDragFiles = files.map((f: any) => ({
    id: f.id,
    file_path: f.file_path,
    folder_id: f.folder_id,
    album_id: f.album_id,
    size: f.size,
  }));
  createDragGhost(
    fileItem,
    draggedFile,
    files,
    pointerDragUsesSelection ? selectedCount.value : files.length,
    { xRatio: hotspotXRatio, yRatio: hotspotYRatio },
  );
  void tauriEmit('content-items-drag-state', { dragging: true });
  document.addEventListener('pointermove', updateContentDragPosition);
  document.documentElement.addEventListener('mouseleave', onContentWindowLeave);
  window.addEventListener('blur', onContentWindowBlur);
  document.addEventListener('keydown', onContentDragAltKey);
  document.addEventListener('keydown', updateDragGhostModifier);
  document.addEventListener('keyup', updateDragGhostModifier);
  updateContentDragPosition(event);
  if (canReorderByDrag.value && !reorderScrollFrame) reorderScrollFrame = requestAnimationFrame(reorderAutoScrollTick);
}

async function clearContentInternalDrag(event?: PointerEvent) {
  const dragViewRequestId = currentContentRequestId;
  const dragLibraryId = libConfig._libraryId;
  const target = pointerDropTarget;
  let files = pointerDragFiles;
  const usesSelection = pointerDragUsesSelection;
  const copy = event ? isCopyDragModifier(event) : false;
  const shouldDrop = event?.type !== 'pointercancel';
  isContentInternalDrag.value = false;
  draggedFileIds.value = new Set();
  pointerDragUsesSelection = false;
  pointerDragFiles = null;
  nativeDragFiles = null;
  nativeDragPreview = [];
  removeDragGhost();
  void tauriEmit('content-items-drag-state', { dragging: false });
  stopReorderAutoScroll();
  const reorder = reorderTarget;
  clearReorderIndicator();
  if (shouldDrop && event && !target && reorder && files?.length && canReorderByDrag.value) {
    await applyCustomReorder(reorder, files);
    return;
  }

  if (shouldDrop && event && target && files?.length) {
    if (usesSelection) {
      const selectedItems = await getActionableSelectedItemsForAction();
      if (!selectedItems) return;
      files = selectedItems.map((file: any) => ({
        id: file.id,
        file_path: file.file_path,
        folder_id: file.folder_id,
        album_id: file.album_id,
        size: file.size,
      }));
    }

    const collectionId = target.dataset.collectionDropId;
    const collectionDropNew = target.dataset.collectionDropNew === 'true';
    if (collectionId || collectionDropNew) {
      let targetCollectionId = Number(collectionId || 0);
      if (collectionDropNew) {
        const collection = await createCollection(t('collection.default_name', { index: 1 }));
        targetCollectionId = Number(collection?.id || 0);
      }
      if (targetCollectionId <= 0) return;
      const result = await addFilesToCollection(targetCollectionId, files.map((file: any) => Number(file.id)).filter((id: number) => id > 0));
      if (result) {
        const added = Number(result.added || 0);
        const skipped = Number(result.skipped || 0);
        if (added > 0) {
          toast.success(t('collection.added_toast', { count: added }));
        }
        if (skipped > 0) {
          toast.info(t('collection.already_exists_toast', { count: skipped }));
        }
        const addedFileIds = new Set(files.map((file: any) => Number(file.id)).filter((id: number) => id > 0));
        for (const file of fileList.value) {
          if (addedFileIds.has(Number(file?.id))) {
            file.has_collections = true;
            file.collectionVersion = Number(file.collectionVersion || 0) + 1;
          }
        }
      }
      await tauriEmit('collection-files-dropped', {
        collectionId: targetCollectionId,
        count: Number(result?.added || 0),
        fileIds: files.map((file: any) => file.id),
      });
      if (libConfig.activePane === 'collection' && Number(libConfig.collection.selectedId || 0) === targetCollectionId) {
        await updateContent(true);
      }
      return;
    }

    // Collection drops only change the catalog; filesystem drops need every original.
    if (!await requireOriginalFiles(files)) return;
    if (!await confirmLargeBatch(files.length)) return;

    const destPath = String(target.dataset.fileDropPath || '');
    const albumId = Number(target.dataset.fileDropAlbumId || 0);
    const selected = destPath && albumId > 0 ? await selectFolder(albumId, destPath) : null;
    if (selected?.id) {
      let done = 0;
      let indexFailureCount = 0;
      let transferFailureCount = 0;
      let applyAllPolicy: FileConflictPolicy | null = null;
      const affectedAlbumIds = new Set<number>([albumId]);
      const affectedFolderPaths = new Set<string>([destPath]);
      const movedFiles: Array<{ id: number; path: string }> = [];
      await withFileTransferBatch(async (batchId: number) => {
        for (const file of files) {
          if (!copy && file.folder_id === selected.id) continue;
          const conflict = await resolveConflictPolicy(
            file.file_path,
            getFolderName(file.file_path),
            destPath,
            applyAllPolicy,
            files.length > 1,
            !copy,
          );
          if (conflict.applyAll) applyAllPolicy = conflict.policy;
          if (conflict.policy === 'skip') continue;
          if (copy) {
            const copiedPath = await copyFile(file.file_path, destPath, conflict.policy, batchId);
            if (copiedPath) {
              if (await addFileToDb(selected.id, copiedPath)) {
                done++;
              } else {
                indexFailureCount++;
              }
            } else {
              transferFailureCount++;
            }
          } else {
            const movedPath = await moveFile(file.id, file.file_path, selected.id, destPath, conflict.policy, batchId);
            if (movedPath) {
              done++;
              movedFiles.push({ id: Number(file.id), path: String(movedPath) });
              affectedFolderPaths.add(getFolderPath(file.file_path));
              affectedAlbumIds.add(Number(file.album_id || 0));
            } else {
              transferFailureCount++;
            }
          }
        }
      });
      if (done > 0) {
        if (!copy && dragLibraryId === libConfig._libraryId
          && !contentQueryRefreshPending && movedFiles.length > 0) {
          try {
            await reconcileDraggedFileMoves(
              movedFiles,
              files,
              { path: destPath, folderId: Number(selected.id), albumId },
              currentContentRequestId,
              dragViewRequestId !== currentContentRequestId,
            );
          } catch (error) {
            console.error('Failed to reconcile moved files:', error);
          }
        }
        await refreshFolderSidebarCounts([...affectedFolderPaths]);
        await refreshAffectedAlbums(Array.from(affectedAlbumIds));
        await refreshLibraryTotalCount();
        if (copy) await tauriEmit('refresh-content');
      }
      if (indexFailureCount > 0) {
        toast.error(t('msgbox.copy_to_folder.index_error', {
          count: indexFailureCount.toLocaleString(),
        }));
      }
      if (transferFailureCount > 0) {
        toast.error(t(copy ? 'msgbox.copy_to_folder.error' : 'msgbox.move_to_folder.error', {
          source: files.length === 1
            ? getFolderName(files[0].file_path)
            : t('toolbar.filter.select_count', { count: files.length.toLocaleString() }),
          dest: getFolderName(destPath) || destPath,
        }));
      }
    }
  }
}

// Drag-move reconciliation (issue #483): apply completed moves to the current
// view in place — drop entries that left the query, refresh paths of entries
// that stayed — without a full content refresh, so the scroll position and
// already-loaded thumbnails survive the drop.
// While reconcileDraggedFileMoves rewrites the list and focus, GridView must
// not scroll the viewport to the new selection (issue #483).
const dragMoveSelectionScrollSuppressed = ref(false);

async function reconcileDraggedFileMoves(
  movedFiles: Array<{ id: number; path: string }>,
  dragFiles: Array<{ id: number; size?: number }>,
  dest: { path: string; folderId: number; albumId: number },
  dragViewRequestId: number,
  preserveFocus = false,
) {
  if (dragViewRequestId !== currentContentRequestId || movedFiles.length === 0) return;

  invalidateThumbnailRequests();
  dragViewRequestId = ++currentContentRequestId;
  pendingRequests.clear();
  visibleRangeSeqId++;
  dragMoveSelectionScrollSuppressed.value = true;
  try {
    await reconcileDraggedFileMovesInner(movedFiles, dragFiles, dest, dragViewRequestId, preserveFocus);
  } catch (error) {
    if (dragViewRequestId === currentContentRequestId) {
      pendingRestoreScrollTop.value = gridViewRef.value?.getScrollTop() ?? null;
      await updateContent(true);
    }
    throw error;
  } finally {
    // Release after the pending watcher flush so the suppressed assignments
    // have already passed through GridView's selection watcher.
    void nextTick(() => {
      dragMoveSelectionScrollSuppressed.value = false;
    });
  }
}

async function reconcileDraggedFileMovesInner(
  movedFiles: Array<{ id: number; path: string }>,
  dragFiles: Array<{ id: number; size?: number }>,
  dest: { path: string; folderId: number; albumId: number },
  dragViewRequestId: number,
  preserveFocus: boolean,
) {
  if (dragViewRequestId !== currentContentRequestId || movedFiles.length === 0) return;

  // Query every membership rather than inferring the whole batch from one
  // file: renaming on conflict can affect name filters and sort order.
  const orderedIds = await getCurrentQueryFileIds();
  if (dragViewRequestId !== currentContentRequestId) return;
  if (!Array.isArray(orderedIds)) throw new Error('Failed to query moved file membership');
  // A view opened during the transfer may already include some completed
  // moves. Its size cannot be corrected by subtracting the whole batch again.
  const currentTotals = preserveFocus ? await getCurrentQueryCountAndSum() : null;
  if (dragViewRequestId !== currentContentRequestId) return;
  if (preserveFocus && !Array.isArray(currentTotals)) throw new Error('Failed to query moved file totals');
  const availableIds = new Set<number>(orderedIds.map(Number));
  const movedIds = new Set(movedFiles.map(entry => Number(entry.id)));
  const removedIds = new Set(Array.from(movedIds).filter(id => !availableIds.has(id)));
  const scrollTop = gridViewRef.value?.getScrollTop() ?? 0;
  const firstMovedIndex = fileList.value.findIndex(file => movedIds.has(Number(file?.id)));
  const focusedFileId = Number(fileList.value[selectedItemIndex.value]?.id || 0);
  const focusFileId = preserveFocus ? focusedFileId : movedFiles[0].id;
  const selectedIds = new Set(Array.from(selectedFileIds).filter(id => availableIds.has(id)));
  const remainingSelectedSize = Math.max(0, selectedSize.value - dragFiles.reduce(
    (size, file) => size + (removedIds.has(Number(file.id)) && selectedFileIds.has(Number(file.id))
      ? getMediaItemSize(file) : 0), 0,
  ));
  const retainedFiles = new Map<number, any>();
  for (const file of fileList.value) {
    if (isRealFileItem(file) && availableIds.has(Number(file.id))) retainedFiles.set(Number(file.id), file);
  }
  for (const entry of movedFiles) {
    const file = retainedFiles.get(entry.id);
    if (file) Object.assign(file, {
      file_path: entry.path, name: getFolderName(entry.path),
      folder_id: dest.folderId, album_id: dest.albumId,
    });
  }

  let focusIndex = !preserveFocus && firstMovedIndex >= 0 ? firstMovedIndex : selectedItemIndex.value;
  if (groupedModeActive.value && isGroupingSupportedForCurrentView()) {
    pendingRestoreScrollTop.value = scrollTop;
    if (!await initializeGroupedFileList(dragViewRequestId, retainedFiles)) {
      throw new Error('Failed to rebuild moved file groups');
    }
    if (dragViewRequestId !== currentContentRequestId) return;
    if (availableIds.has(focusFileId)) {
      const position = await resolveGroupedFileIndex(focusFileId);
      if (dragViewRequestId !== currentContentRequestId) return;
      if (position !== null && position >= 0) focusIndex = position;
    }
    focusIndex = Math.max(0, Math.min(focusIndex, fileList.value.length - 1));
    if (fileList.value.length > 0 && !isRealFileItem(fileList.value[focusIndex])) {
      const rowIndex = getGroupedRowIndexForFileIndex(focusIndex);
      if (rowIndex < 0) throw new Error('Failed to locate moved file focus');
      await fetchGroupedRowsRange(rowIndex, rowIndex + 1);
      if (dragViewRequestId !== currentContentRequestId) return;
      if (!isRealFileItem(fileList.value[focusIndex])) throw new Error('Failed to load moved file focus');
    }
  } else {
    // Reuse loaded objects in authoritative query order; unloaded slots remain
    // virtual, so this never reads originals or reloads existing thumbnails.
    fileList.value = orderedIds.map(id => retainedFiles.get(Number(id)) ?? null);
    totalFileCount.value = orderedIds.length;
    totalFileSize.value = currentTotals ? Number(currentTotals[1] || 0) : Math.max(0, totalFileSize.value - dragFiles.reduce(
      (size, file) => size + (removedIds.has(Number(file.id)) ? getMediaItemSize(file) : 0), 0,
    ));
    const position = orderedIds.findIndex(id => Number(id) === focusFileId);
    if (position >= 0) focusIndex = position;
    lastVisibleRange = { start: -1, end: -1 };
    if (!isSearchLikeView.value) {
      void getCurrentQueryTimeLine().then(data => {
        if (dragViewRequestId === currentContentRequestId) timelineData.value = data;
      }).catch(error => console.error('Failed to refresh moved file timeline:', error));
    }
  }
  selectedFileIds.clear();
  for (const id of selectedIds) selectedFileIds.add(id);
  for (const file of fileList.value) {
    if (isRealFileItem(file)) file.isSelected = selectedIds.has(Number(file.id));
  }
  selectedCount.value = selectedIds.size;
  selectedSize.value = remainingSelectedSize;
  selectMode.value = selectedIds.size > 0;
  lastSelectedIndex.value = -1;
  keyboardSelectionAnchorIndex.value = -1;
  recomputeLoadedGroupSelectedCounts();
  syncSelectionVersions();
  const previousIndex = selectedItemIndex.value;
  selectedItemIndex.value = fileList.value.length > 0
    ? Math.max(0, Math.min(focusIndex, fileList.value.length - 1)) : -1;
  countedFolderRequestId.value = dragViewRequestId;
  markDedupSourceUpdated(dragViewRequestId);
  await nextTick();
  if (dragViewRequestId !== currentContentRequestId) return;
  // Replacing the file at the same index does not trigger the index watcher.
  if (selectedItemIndex.value === previousIndex && isRealFileItem(fileList.value[previousIndex])) {
    void updateSelectedImage(previousIndex);
    void syncSelectionToImageViewer(previousIndex);
  }
  gridViewRef.value?.refreshLayout?.();
  gridViewRef.value?.scrollToPosition(scrollTop);
  notifyViewerFilesLeftView(Array.from(removedIds));
}

// Files that left the current view after a drag move must also leave an open
// image viewer session; the viewer window updates its list from this event.
function notifyViewerFilesLeftView(fileIds: number[]) {
  if (fileIds.length === 0) return;
  const compareFileCount = removeDeletedFilesFromImageViewerSession(fileIds);
  void tauriEmit('files-deleted', {
    source: 'content',
    fileIds,
    fileCount: fileList.value.length,
    compareFileCount,
    selectedIndex: selectedItemIndex.value,
  });
}

const isProcessing = ref(false);  // show processing status
const isUpdatingRawGrouping = ref(false);
const isLoading = ref(false);     // show loading status in GridView (for empty file list)
const imageSearchError = ref(false);
const imageSearchLanguageUnsupported = ref(false);
const hasLoadedInitialResult = ref(false); // avoid showing "No files found" before first real result returns
const contentCountIsAuthoritative = ref(false);
const dedupSourceVersion = ref(0);

// Store current query params for virtual scrolling
const currentQueryParams = ref({
  searchFileType: 0,
  upscaled: -1,
  formats: [] as string[],
  sizeMin: 0,
  sizeMax: 0,
  pixelsMin: 0,
  pixelsMax: 0,
  nameFilter: '',
  sortType: 0,
  sortOrder: 0,
  randomSeed: 0,
  searchFileName: "",
  searchAllSubfolders: "",
  searchFolder: "",
  startDate: 0,
  endDate: 0,
  calendarSort: 0,
  folderSort: 0,
  categorySort: 0,
  make: "",
  model: "",
  lensMake: "",
  lensModel: "",
  locationCc: null,
  locationDepth: 0,
  locationAdmin1: "",
  locationName: "",
  isFavorite: false,
  rating: -1,
  cullingFlag: -1,
  tagId: 0,
  personId: 0,
});
const currentQuerySource = ref<'query' | 'smart' | 'collection' | 'search'>('query');
const isMapView = computed(() => config.settings.grid.viewMode === 'map');
const isGridLayoutView = computed(() => config.settings.grid.viewMode === 'grid');
const isFilmstripView = computed(() => config.settings.grid.viewMode === 'filmstrip');
const isMapVisible = computed(() => isMapView.value && !showQuickView.value && tempViewMode.value !== 'map');
const mapViewMounted = ref(isMapView.value);
const mapTempViewState = ref<{ lat: number; lon: number; zoom: number } | null>(null);
const currentSmartQueryParams = ref<any | null>(null);
const currentCollectionId = ref<number | null>(null);
const currentSearchFileIds = ref<number[]>([]);
const mapQueryParams = computed(() => (
  currentQuerySource.value === 'smart' && currentSmartQueryParams.value
    ? currentSmartQueryParams.value
    : currentQueryParams.value
));
const dedupSmartFileIds = ref<number[] | null>(null);
watch(isMapView, (active) => {
  if (active) mapViewMounted.value = true;
});

function passesAlbumFilters(file: any) {
  // Direct ID lookups also carry visibility computed from the owning album.
  return file?.album_visible !== false;
}

type SaveAsContext = {
  folderId?: number;
  collectionId?: number;
  tagId?: number;
};

// Capture this when opening the editor: the user can navigate elsewhere before saving.
// The editor window is reused, so contexts must remain tied to their source file.
const imageEditorSaveAsContexts = new Map<number, SaveAsContext | null>();

const getCurrentSaveAsContext = (file: any): SaveAsContext | null => {
  const folderId = Number(file?.folder_id || 0);
  const context: SaveAsContext = folderId > 0 ? { folderId } : {};
  const collectionId = Number(currentCollectionId.value || 0);
  if (currentQuerySource.value === 'collection' && collectionId > 0) {
    return { ...context, collectionId };
  }

  const tagId = Number(currentQueryParams.value.tagId || 0);
  if (currentQuerySource.value === 'query' && tagId > 0) {
    return { ...context, tagId };
  }

  return Object.keys(context).length > 0 ? context : null;
};

const scanStreamRequestInFlight = ref(false);
const scanStreamPullPending = ref(false);
const scanStreamAlbumId = ref<number | null>(null);
let scanStreamFlushTimer: ReturnType<typeof setTimeout> | null = null;
const scanStreamQueuedAlbumId = ref<number | null>(null);
const scanStreamQueuedIndexed = ref(0);
let scanVisiblePrefetchTimer: ReturnType<typeof setTimeout> | null = null;
const scanVisiblePrefetchStart = ref(0);
const scanVisiblePrefetchEnd = ref(0);
const pendingRestoreScrollTop = ref<number | null>(null);

const isFilmstripVertical = computed(() => isFilmstripView.value && config.settings.grid.previewPosition >= 2);

const libraryChecked = ref(false);

watch(() => props.libraryEmpty, () => {
  libraryChecked.value = true;
}, { immediate: true });

watch(contentReady, async (ready) => {
  if (!ready) return;
  contentQueryRefreshPending = false;
  if (!contentCountIsAuthoritative.value || tempViewMode.value !== 'none') return;
  await refreshRequestedSidebarCount();
});

function updateCount(owner: any, itemId: string | number, count: number) {
  owner.counts = {
    ...(owner.counts || {}),
    [String(itemId)]: Math.max(0, Number(count || 0)),
  };
}

async function refreshFolderSidebarCount(path: string) {
  const libraryId = libConfig._libraryId;
  const showSubfolderFiles = config.settings.showSubfolderFiles;
  try {
    const result = await getQueryCountAndSum({
      searchFileName: '', searchFileType: 0,
      sortType: 0, sortOrder: 0, searchAllSubfolders: showSubfolderFiles ? path : '',
      searchFolder: showSubfolderFiles ? '' : path,
      startDate: 0, endDate: 0, calendarSort: 0, make: '', model: '', lensMake: '', lensModel: '',
      locationCc: null, locationDepth: 0, locationAdmin1: '', locationName: '', isFavorite: false, rating: -1, cullingFlag: -1, tagId: 0, personId: 0,
    });
    if (result && libConfig._libraryId === libraryId
      && config.settings.showSubfolderFiles === showSubfolderFiles) {
      setFolderFileCount(path, Number(result[0] || 0));
    }
  } catch (error) {
    console.error('Failed to refresh folder count:', error);
  }
}

async function refreshFolderSidebarCounts(changedPaths: string[]) {
  const libraryId = libConfig._libraryId;
  const paths = new Map(changedPaths.filter(Boolean).map(path => [normalizePathForCompare(path), path]));
  if (config.settings.showSubfolderFiles) {
    for (const parent of getCountedFolderPaths()) {
      if (changedPaths.some(path => path && isWithinRootPath(path, parent))) {
        paths.set(normalizePathForCompare(parent), parent);
      }
    }
  }
  for (const path of paths.values()) {
    if (libConfig._libraryId !== libraryId) return;
    await refreshFolderSidebarCount(path);
  }
}

// Do not publish a previous query's total after switching folders.
const countedFolderRequestId = ref(-1);

watch(
  [totalFileCount, contentReady, isLoading, countedFolderRequestId],
  () => {
    const path = currentQueryParams.value.searchAllSubfolders || currentQueryParams.value.searchFolder;
    if (countedFolderRequestId.value !== currentContentRequestId || currentQuerySource.value !== 'query' || !path
      || !contentReady.value || isLoading.value || contentQueryRefreshPending
      || !contentCountIsAuthoritative.value || tempViewMode.value !== 'none'
      || activeFavoritesOnly.value || activeRatedOnly.value || hasExtraToolbarFilters.value || Number(currentQueryParams.value.searchFileType || 0) !== 0
      || !matchesRequestedSidebarCount({ source: 'album-folder', path })) return;
    setFolderFileCount(path, Math.max(0, Number(totalFileCount.value || 0)));
  },
);

function matchesRequestedSidebarCount(request: any) {
  switch (request?.source) {
    case 'library':
      return config.main.sidebarIndex === SIDEBAR.LIBRARY
        && libConfig.activePane === 'main'
        && libConfig.library.item === request.item
        && (request.item !== LIB_ITEM.RATINGS || Number(libConfig.rating.item) === Number(request.rating))
        && (request.item !== LIB_ITEM.CULLING || libConfig.culling.item === request.cullingItem)
        && (request.item !== LIB_ITEM.SUBJECTS || libConfig.library.smartId === request.smartId);
    case 'album':
      return config.main.sidebarIndex === SIDEBAR.ALBUM
        && libConfig.activePane === 'main'
        && libConfig.album.selected
        && Number(libConfig.album.id) === Number(request.id);
    case 'album-folder':
      return config.main.sidebarIndex === SIDEBAR.ALBUM
        && libConfig.activePane === 'main'
        && !libConfig.album.selected
        && libConfig.album.folderPath === request.path;
    case 'collection':
      return libConfig.activePane === 'collection'
        && Number(libConfig.collection.selectedId) === Number(request.id);
    case 'tag':
      return config.main.sidebarIndex === SIDEBAR.TAG && Number(libConfig.tag.id) === Number(request.id);
    case 'smart-album':
      return config.main.sidebarIndex === SIDEBAR.SMART_ALBUM
        && libConfig.smartAlbum.type === 'custom'
        && String(libConfig.smartAlbum.id) === String(request.id);
    case 'search':
      return config.main.sidebarIndex === SIDEBAR.SEARCH && libConfig.search.searchText === request.text;
    default:
      return false;
  }
}

function commitRequestedSidebarCount(count: number, request = uiStore.countUpdateRequest) {
  if (!request || uiStore.countUpdateRequest !== request) return;
  if (activeFavoritesOnly.value || activeRatedOnly.value || hasExtraToolbarFilters.value) {
    uiStore.clearCountUpdateRequest();
    return;
  }
  if (!matchesRequestedSidebarCount(request)) {
    uiStore.clearCountUpdateRequest();
    return;
  }

  switch (request.source) {
    case 'library': {
      const library = libConfig.library as any;
      if (request.item === LIB_ITEM.SUBJECTS) {
        library.subjectCounts = {
          ...(library.subjectCounts || {}),
          [String(request.smartId)]: Math.max(0, Number(count || 0)),
        };
      } else {
        const cachedValues = library.counts || {};
        const defaults = createEmptyLibraryCounts();
        const values = {
          ...defaults,
          ...cachedValues,
          ratings: { ...defaults.ratings, ...(cachedValues.ratings || {}) },
          culling: { ...defaults.culling, ...(cachedValues.culling || {}) },
        };
        if (request.item === LIB_ITEM.ALL) values.all = count;
        else if (request.item === LIB_ITEM.FAV) values.favorite = count;
        else if (request.item === LIB_ITEM.TODAY) values.today = count;
        else if (request.item === LIB_ITEM.RATINGS) {
          if (Number(request.rating) === RATE.ALL) values.rated = count;
          else if (Number(request.rating) === RATE.UNRATED) values.unrated = count;
          else values.ratings = { ...(values.ratings || {}), [Number(request.rating)]: count };
        } else if (request.item === LIB_ITEM.CULLING) {
          values.culling = { ...(values.culling || {}), [String(request.cullingItem)]: count };
        }
        library.counts = values;
      }
      break;
    }
    case 'album':
      updateCount(libConfig.album, request.id, count);
      break;
    case 'album-folder':
      setFolderFileCount(request.path, Math.max(0, Number(count || 0)));
      break;
    case 'collection':
      updateCount(libConfig.collection, request.id, count);
      break;
    case 'tag':
      updateCount(libConfig.tag, request.id, count);
      break;
    case 'smart-album': {
      const albums = [...(libConfig.smartAlbums || [])];
      const index = albums.findIndex((album: any) => String(album.id) === String(request.id));
      if (index >= 0) {
        albums[index] = {
          ...albums[index],
          count: Math.max(0, Number(count || 0)),
        };
        libConfig.smartAlbums = albums;
      }
      break;
    }
    case 'search': {
      const history = [...(libConfig.search.searchHistory || [])] as any[];
      const index = history.findIndex((item: any) => (typeof item === 'string' ? item : item?.text) === request.text);
      if (index >= 0) {
        const item = history[index];
        history[index] = {
          ...(typeof item === 'string' ? { text: item } : item),
          count: Math.max(0, Number(count || 0)),
        };
        libConfig.search.searchHistory = history;
      }
      break;
    }
  }
  uiStore.clearCountUpdateRequest();
}

const showWelcomeContent = computed(() => props.libraryEmpty && libraryChecked.value);
const showInlineWindowControls = computed(() => (isWin || isLinux) && config.settings.titleBarHidden !== false && !showWelcomeContent.value);
const hasConfirmedEmptyContent = computed(() => (
  contentReady.value
  && !isLoading.value
  && totalFileCount.value === 0
));
const showFilmstripLayout = computed(() => (
  isFilmstripView.value
  && !showWelcomeContent.value
  && !hasConfirmedEmptyContent.value
));
const isMapContentVisible = computed(() => isMapVisible.value && !showWelcomeContent.value);

const gridViewLayoutClass = computed(() => {
  const pos = config.settings.grid.previewPosition || 0;
  if (pos === 0) return 'flex-col';
  if (pos === 1) return 'flex-col-reverse';
  if (pos === 2) return 'flex-row';
  if (pos === 3) return 'flex-row-reverse';
  return 'flex-col';
});

// ai image search params
const currentImageSearchParams = ref({
  searchText: "",
  fileId: 0,
  threshold: 0,
});

function showEmptyContent(requestId: number) {
  if (requestId !== currentContentRequestId) return;
  clearSelectionForFileListUpdate();
  clearContentRows();
  totalFileCount.value = 0;
  totalFileSize.value = 0;
  contentCountIsAuthoritative.value = true;
  timelineData.value = [];
  lastVisibleRange = { start: -1, end: -1 };
  visibleRangeSeqId++;
  markDedupSourceUpdated(requestId);
  openImageViewer(0, false, true);
  isLoading.value = false;
  hasLoadedInitialResult.value = true;
  contentReady.value = true;
}

function showLoadingContent(requestId: number) {
  if (requestId !== currentContentRequestId) return;
  clearSelectionForFileListUpdate();
  clearContentRows();
  totalFileCount.value = 0;
  totalFileSize.value = 0;
  contentCountIsAuthoritative.value = false;
  timelineData.value = [];
  isLoading.value = true;
  contentReady.value = false;
}

// Similar Search Mode State
const tempViewMode = ref<'none' | 'similar' | 'album' | 'person' | 'camera' | 'lens' | 'location' | 'map'>('none');
let suppressPersonContextRefresh = false;
const dedupQueryParams = computed(() => {
  return { ...currentQueryParams.value };
});
const dedupCollectionId = computed(() =>
  currentQuerySource.value === 'collection' ? currentCollectionId.value : null
);
const dedupFileIds = computed(() =>
  currentQuerySource.value === 'search'
    ? [...currentSearchFileIds.value]
    : currentQuerySource.value === 'smart'
      ? dedupSmartFileIds.value
      : null
);

const dedupScanKey = computed(() => {
  if (dedupSourceVersion.value <= 0) return '';
  if (currentQuerySource.value === 'smart' && dedupFileIds.value === null) return '';
  return `query:${JSON.stringify(dedupQueryParams.value)}|collection:${dedupCollectionId.value ?? ''}|files:${JSON.stringify(dedupFileIds.value)}|raw-pairs:${Boolean(config.settings.groupRawJpegPairs)}`;
});
const similarPhotoGroupingThreshold = computed(() => {
  const index = config.settings.similarPhotos?.groupingThresholdIndex ?? 1;
  return config.similarPhotoGroupingThresholds[index] ?? 0.93;
});
const similarViewVersion = ref(0);
const similarScanKey = ref('');
watch([dedupScanKey, similarPhotoGroupingThreshold], ([key, threshold]) => {
  similarScanKey.value = key
    ? `${key}|pair-scope:1|threshold:${threshold}|similar-view:${++similarViewVersion.value}`
    : '';
}, { immediate: true });

const currentTitleIcon = computed(() => {
  if (libConfig.activePane === 'collection') return IconCollection;
  switch (tempViewMode.value) {
    case 'none':
      if (contentTitle.value) {
        switch (config.main.sidebarIndex) {
          case SIDEBAR.LIBRARY:
            switch (libConfig.library.item) {
              case LIB_ITEM.ALL: return IconFiles;
              case LIB_ITEM.FAV: return IconHeartFilled;
              case LIB_ITEM.RATINGS: return libConfig.rating.item > 0 || libConfig.rating.item === RATE.ALL ? IconStarFilled : IconStar;
              case LIB_ITEM.CULLING:
                return libConfig.culling.item === CULLING.PICK
                  ? IconFlagFilled
                  : libConfig.culling.item === CULLING.REJECT
                    ? IconFlagOff
                    : IconFlag;
              case LIB_ITEM.SUBJECTS: return IconBolt;
              case LIB_ITEM.TODAY: return IconHistory;
              default: return IconFiles;
            }
          case SIDEBAR.ALBUM:
              return libConfig.album.selected || config.settings.showSubfolderFiles ? IconFolders : IconFolder;
          case SIDEBAR.SMART_ALBUM: return IconFolderCog;
          case SIDEBAR.SEARCH: return IconSearch;
          case SIDEBAR.CALENDAR:
            return config.calendar.view === 'months'
              ? IconCalendarMonth
              : config.calendar.view === 'days'
                ? IconCalendarDay
                : IconCalendar;
          case SIDEBAR.TAG: return IconTag;
          case SIDEBAR.PERSON: return IconPerson;
          case SIDEBAR.LOCATION: return IconLocation;
          case SIDEBAR.CAMERA: return config.camera.isCamera ? IconCamera : IconCameraAperture;
          default: return IconFiles;
        }
      }
      return null;
    case 'similar': return IconPhotoSearch;
    case 'album': return IconFolderSearch;
    case 'person': return IconPersonSearch;
    case 'camera': return IconCamera;
    case 'lens': return IconCameraAperture;
    case 'location': return IconLocation;
    default: return null;
  }
});

const backupState = ref<any>(null);

let unlistenAlbumAccessChanged: (() => void) | undefined;
let unlistenKeydown: () => void;
let unlistenImageViewer: () => void;
let unlistenViewerClosed: (() => void) | undefined;
let unlistenInfoReady: (() => void) | null = null;
let unlistenWatchChanged: (() => void) | null = null;
let unlistenUpscaleLevel: (() => void) | null = null;
let unlistenBrowseMetadata: (() => void) | null = null;
// Disk tab: the metadata of the selected photo are completed first.
let browsePrioritizeTimer: ReturnType<typeof setTimeout> | null = null;
watch(() => Number(fileList.value[selectedItemIndex.value]?.id || 0), (id) => {
  if (browsePrioritizeTimer) clearTimeout(browsePrioritizeTimer);
  browsePrioritizeTimer = null;
  if (id <= 0 || !((config.main as any).diskAlbumIds || []).map(Number).includes(Number(libConfig.album.id))) return;
  browsePrioritizeTimer = setTimeout(() => browsePrioritize(id), 150);
});
let unlistenImageEditor: (() => void) | null = null;
let unlistenMontage: (() => void) | null = null;
let unlistenFaceIndexProgress: (() => void) | null = null;
let unlistenLibraryTotalRefreshed: (() => void) | null = null;
let unlistenImportFilesAdded: (() => void) | null = null;
let unlistenImportFilesToFolder: (() => void) | null = null;
let unlistenPasteClipboard: (() => void) | null = null;

let resizeObserver: ResizeObserver | null = null;
let contentUpdateTimer: ReturnType<typeof setTimeout> | null = null;
let contentQueryRefreshPending = false;
let pendingScopeSelectionChange = false;
let sidebarCountRequestId = 0;

function scheduleContentRefresh(task: () => void) {
  if (contentUpdateTimer) {
    clearTimeout(contentUpdateTimer);
  }
  contentUpdateTimer = setTimeout(() => {
    contentUpdateTimer = null;
    task();
  }, 0);
}

function waitForContentLoadingPaint() {
  return new Promise<void>(resolve => {
    requestAnimationFrame(() => setTimeout(resolve, 0));
  });
}

function refreshContentFromSelectionChange() {
  // Filters/sorting/grouping retain the file by ID; a new scope starts at zero.
  if (!pendingScopeSelectionChange && !selectMode.value && selectedItemIndex.value >= 0) {
    rememberFocusedFileForPresentationRefresh();
  }

  if (!selectMode.value || selectedCount.value === 0) {
    scrollPosition.value = 0;
    gridViewRef.value?.scrollToPosition(0);
  }
  updateContent();
  // Reset ImageViewer context if open (without focusing/showing it)
  openImageViewer(selectedItemIndex.value, false, true);
}

onMounted(() => {
  if (gridScrollContainerRef.value) {
    resizeObserver = new ResizeObserver((entries) => {
      for (const entry of entries) {
        containerHeight.value = entry.contentRect.height;
        containerWidth.value = entry.contentRect.width;
      }
    });
    resizeObserver.observe(gridScrollContainerRef.value);
    
    // Initial values
    containerHeight.value = gridScrollContainerRef.value.clientHeight;
    containerWidth.value = gridScrollContainerRef.value.clientWidth;
  }

  migrateRightPanelWidthToPixels();
  window.addEventListener('resize', handleWindowResize);
});

onBeforeUnmount(() => {
  fileImportDisposed = true;
  selectionAccessRequest++;
  if (selectionAccessTimer) clearTimeout(selectionAccessTimer);
  stopSlideShow();
  clearRightPanelAnimationTimer();
  if (contentUpdateTimer) {
    clearTimeout(contentUpdateTimer);
    contentUpdateTimer = null;
  }
  window.removeEventListener('resize', handleWindowResize);
  if (resizeObserver) {
    resizeObserver.disconnect();
  }
  if (unlistenKeydown) unlistenKeydown();
  if (unlistenImageViewer) unlistenImageViewer();
  if (unlistenInfoReady) unlistenInfoReady();
  if (unlistenWatchChanged) unlistenWatchChanged();
  if (unlistenUpscaleLevel) unlistenUpscaleLevel();
  if (unlistenBrowseMetadata) unlistenBrowseMetadata();
  if (browsePrioritizeTimer) clearTimeout(browsePrioritizeTimer);
  if (upscaleRefreshTimer) clearTimeout(upscaleRefreshTimer);
  if (unlistenImageEditor) unlistenImageEditor();
  if (unlistenLibraryTotalRefreshed) unlistenLibraryTotalRefreshed();
  if (unlistenImportFilesAdded) unlistenImportFilesAdded();
});

async function refreshImportedAlbumContent(albumId: number) {
  if (
    config.main.sidebarIndex !== SIDEBAR.ALBUM
    || Number(libConfig.album.id || 0) !== albumId
  ) return;

  const requestId = ++currentContentRequestId;
  if (libConfig.album.selected) {
    await getFileList({ searchAllSubfolders: libConfig.album.folderPath }, requestId);
    return;
  }

  const folderPath = libConfig.album.folderPath || '';
  if (!folderPath) return;
  await getFileList(
    config.settings.showSubfolderFiles
      ? { searchAllSubfolders: folderPath }
      : { searchFolder: folderPath },
    requestId,
  );
}

async function handleImportFilesAdded(event: any) {
  const albumId = Number(event.payload?.albumId || 0);
  const libraryId = libConfig._libraryId;
  if (config.settings.groupRawJpegPairs && libraryId) {
    try {
      await reconcileRawJpegPairs(libraryId, true);
    } catch (error) {
      console.error('Failed to reconcile RAW pairs after import:', error);
    }
    if (libraryId !== libConfig._libraryId) return;
  }
  await refreshImportedAlbumContent(albumId);
}

// New event handlers for GridView
function handleItemClicked(
  index: number,
  modifiers: { shiftKey?: boolean; metaKey?: boolean; ctrlKey?: boolean } = {}
) {
  if (!ensureGroupedFileAtIndex(index)) return;
  const shiftKey = !!modifiers.shiftKey;
  const toggleSelection = !!(modifiers.metaKey || modifiers.ctrlKey);

  if (!selectMode.value && shiftKey && selectedItemIndex.value >= 0 && selectedItemIndex.value !== index) {
    checkUnsavedChanges(() => {
      void selectRangeFromSingleSelection(selectedItemIndex.value, index);
    });
    return;
  }

  if (!selectMode.value && toggleSelection && selectedItemIndex.value >= 0) {
    checkUnsavedChanges(() => {
      const anchorIndex = selectedItemIndex.value;
      handleSelectMode(true);
      setItemSelected(anchorIndex, true);

      selectedItemIndex.value = index;
      if (index !== anchorIndex) {
        void handleItemSelectToggled(index);
      }
    });
    return;
  }

  if (index === selectedItemIndex.value) {
    if (selectMode.value) {
      void handleItemSelectToggled(index, shiftKey);
    }
    return;
  }
  
  checkUnsavedChanges(() => {
    selectedItemIndex.value = index;
    if (selectMode.value) {
      void handleItemSelectToggled(index, shiftKey);
    } else {
      lastSelectedIndex.value = index;
    }
  });
}

// Double click grid view item
function handleItemDblClicked(
  index: number,
  modifiers: { shiftKey?: boolean; metaKey?: boolean; ctrlKey?: boolean } = {}
) {
  if (!ensureGroupedFileAtIndex(index)) return;
  // Double-click opens the Image Viewer window (setting `dblClickNewWindow`);
  // holding Shift/Ctrl/Cmd does the opposite (in-window quick view).
  const modifierHeld = !!(modifiers.shiftKey || modifiers.metaKey || modifiers.ctrlKey);
  const openInNewWindow = config.settings.dblClickNewWindow !== false ? !modifierHeld : modifierHeld;
  if (openInNewWindow) {
    checkUnsavedChanges(() => {
      selectedItemIndex.value = index;
      openImageViewer(index, true);
    });
    return;
  }

  if (index === selectedItemIndex.value) {
    if (!isFilmstripView.value) {
      // quick view
      showQuickView.value = true;
      quickViewZoomFit.value = true;
    }
    return;
  }
  
  checkUnsavedChanges(() => {
    selectedItemIndex.value = index;

    if (!isFilmstripView.value) {
      // quick view
      showQuickView.value = true;
      quickViewZoomFit.value = true;
    }
  });
}

// Track last selected index for shift-click range selection
const lastSelectedIndex = ref(-1);
const keyboardSelectionAnchorIndex = ref(-1);

async function hydrateSelectionRange(startIndex: number, endIndex: number) {
  const start = Math.max(0, Math.min(startIndex, endIndex));
  const end = Math.min(fileList.value.length - 1, Math.max(startIndex, endIndex));
  if (start > end) return false;

  if (groupedModeActive.value) {
    const rowStart = getGroupedRowIndexForFileIndex(start);
    const rowEnd = getGroupedRowIndexForFileIndex(end);
    if (rowStart < 0 || rowEnd < 0) return false;
    await fetchGroupedRowsRange(Math.min(rowStart, rowEnd), Math.max(rowStart, rowEnd) + 1);
    for (let i = start; i <= end; i++) {
      if (!isRealFileItem(fileList.value[i]) && !ensureGroupedFileAtIndex(i)) {
        return false;
      }
    }
    return true;
  }

  const hasPlaceholders = fileList.value
    .slice(start, end + 1)
    .some(isPendingFileItem);
  return !hasPlaceholders || await hydrateRangeForSelection(start, end + 1);
}

async function selectRangeFromSingleSelection(anchorIndex: number, targetIndex: number) {
  const start = Math.min(anchorIndex, targetIndex);
  const end = Math.max(anchorIndex, targetIndex);
  if (!await hydrateSelectionRange(start, end)) {
    toast.error(t('info_panel.selection_load_failed'));
    return;
  }

  clearLoadedSelectionFlags();
  resetSelectionSummary();
  groupSelectedCountMap.value = {};
  groupSelectedSizeMap.value = {};
  selectMode.value = true;
  showQuickView.value = false;
  stopSlideShow();

  for (let i = start; i <= end; i++) {
    if (isRealFileItem(fileList.value[i])) {
      setItemSelected(i, true);
    }
  }

  selectedItemIndex.value = targetIndex;
  lastSelectedIndex.value = targetIndex;
}

async function handleItemSelectToggled(index: number, shiftKey: boolean = false) {
  if (!ensureGroupedFileAtIndex(index)) return;
  const targetItem = fileList.value[index];
  if (!targetItem) return;

  if (shiftKey && lastSelectedIndex.value !== -1 && lastSelectedIndex.value !== index) {
    // Range selection: select all items between lastSelectedIndex and index
    const start = Math.min(lastSelectedIndex.value, index);
    const end = Math.max(lastSelectedIndex.value, index);
    
    // Set all items in range to the same selection state as the target item
    const targetState = !targetItem.isSelected;
    if (!await hydrateSelectionRange(start, end)) {
      toast.error(t('info_panel.selection_load_failed'));
      return;
    }
    for (let i = start; i <= end; i++) {
      if (isRealFileItem(fileList.value[i])) {
        setItemSelected(i, targetState);
      }
    }
  } else {
    // Single toggle
    setItemSelected(index, !targetItem.isSelected);
  }

  // Checkbox clicks do not bubble to handleItemClicked. Keep the operated
  // thumbnail as the current item even when this click unchecks it.
  selectedItemIndex.value = index;
  
  // Update last selected index
  lastSelectedIndex.value = index;
}

function toggleKeyboardSelection(direction: 'prev' | 'next' | 'up' | 'down') {
  if (getActivePreviewMode() !== 'none') return false;

  const currentIndex = selectedItemIndex.value;
  const vertical = direction === 'up' || direction === 'down';
  const nextIndex = vertical
    ? usesGeometryNavigation.value
      ? gridViewRef.value?.getNextItemIndex(currentIndex, direction) ?? -1
      : Math.max(0, Math.min(fileList.value.length - 1,
        currentIndex + (direction === 'down' ? 1 : -1) * (gridViewRef.value?.getColumnCount() || 1)))
    : direction === 'next' ? currentIndex + 1 : currentIndex - 1;
  if (currentIndex < 0 || nextIndex < 0 || nextIndex >= fileList.value.length || nextIndex === currentIndex) return false;
  const requestId = currentContentRequestId;

  checkUnsavedChanges(() => {
    void (async () => {
      if (keyboardSelectionAnchorIndex.value < 0) {
        keyboardSelectionAnchorIndex.value = currentIndex;
      }

      if (!selectMode.value) {
        handleSelectMode(true);
      }

      const start = Math.min(keyboardSelectionAnchorIndex.value, nextIndex);
      const end = Math.max(keyboardSelectionAnchorIndex.value, nextIndex);
      if (!await hydrateSelectionRange(start, end)) {
        if (requestId !== currentContentRequestId) return;
        toast.error(t('info_panel.selection_load_failed'));
        return;
      }
      if (requestId !== currentContentRequestId || !selectMode.value) return;
      for (let i = start; i <= end; i++) {
        if (isRealFileItem(fileList.value[i])) {
          setItemSelected(i, true);
        }
      }

      selectedItemIndex.value = nextIndex;
      lastSelectedIndex.value = nextIndex;
    })();
  });
  return true;
}

async function handleDateGroupSelect({ startIndex, endIndex, selected }: { startIndex: number; endIndex: number; selected: boolean }) {
  if (!selectMode.value) return;
  const start = Math.max(0, Math.min(Number(startIndex || 0), fileList.value.length));
  const end = Math.max(start, Math.min(Number(endIndex || start), fileList.value.length));
  if (start >= end) return;

  const needsLoad = fileList.value.slice(start, end).some(isPendingFileItem);
  if (needsLoad) {
    await fetchDataRange(start, end);
  }

  for (let i = start; i < end; i++) {
    if (isRealFileItem(fileList.value[i])) {
      setItemSelected(i, selected);
    }
  }

  lastSelectedIndex.value = selected ? start : -1;
}

async function handleGroupSelectToggled(groupRow: any, selected: boolean) {
  const groupId = String(groupRow?.group_id || '');
  if (!groupId || groupSelectionLoading.value[groupId]) return;

  groupSelectionLoading.value = {
    ...groupSelectionLoading.value,
    [groupId]: true,
  };

  try {
    const ids = await getCachedGroupFileIds(groupId);
    if (!ids || ids.length === 0) return;

    selectMode.value = true;
    const idSet = new Set(ids.map(id => Number(id)).filter(id => Number.isFinite(id) && id > 0));
    const loadedById = new Map<number, number>();
    fileList.value.forEach((file, index) => {
      const fileId = Number(file?.id || 0);
      if (fileId) loadedById.set(fileId, index);
    });

    for (const fileId of idSet) {
      if (selected) selectedFileIds.add(fileId);
      else selectedFileIds.delete(fileId);

      const index = loadedById.get(fileId);
      if (index === undefined) continue;
      const file = fileList.value[index];
      if (isRealFileItem(file)) {
        file.isSelected = selected;
      }
    }

    const currentGroupCount = Number(groupSelectedCountMap.value[groupId] || 0);
    const currentGroupSize = Number(groupSelectedSizeMap.value[groupId] || 0);
    const nextGroupCount = selected ? Number(groupRow.count || idSet.size) : 0;
    const nextGroupSize = selected ? Number(groupRow.size || groupMetaMap.get(groupId)?.size || 0) : 0;
    updateGroupSelectedCount(groupId, nextGroupCount);
    updateGroupSelectedSize(groupId, nextGroupSize);
    selectedCount.value = Math.max(0, selectedCount.value + (nextGroupCount - currentGroupCount));
    selectedSize.value = Math.max(0, selectedSize.value + (nextGroupSize - currentGroupSize));

    if (selected) {
      let firstFileIndex = 0;
      for (const group of groupedTimelineGroups.value) {
        if (String(group.groupId) === groupId) {
          selectedItemIndex.value = firstFileIndex;
          lastSelectedIndex.value = firstFileIndex;
          break;
        }
        firstFileIndex += Number(group.count || 0);
      }
    }

    syncSelectionVersions();
  } catch (error) {
    console.error('handleGroupSelectToggled error:', error);
    toast.error(t('info_panel.selection_load_failed'));
  } finally {
    groupSelectionLoading.value = {
      ...groupSelectionLoading.value,
      [groupId]: false,
    };
  }
}

async function getCachedGroupFileIds(groupId: string) {
  const cached = groupFileIdsCache.get(groupId);
  if (cached) return cached;

  const result = currentQuerySource.value === 'collection' && currentCollectionId.value
    ? await getCollectionGroupFileIds(currentCollectionId.value, getGroupingQueryParams(), groupId)
    : currentQuerySource.value === 'smart' && currentSmartQueryParams.value
      ? await getSmartGroupFileIds(getGroupingQueryParams(), groupId)
      : await getGroupFileIds(getGroupingQueryParams(), groupId);
  const ids = Array.isArray(result)
    ? result
    : Array.isArray(result?.file_ids)
      ? result.file_ids
      : Array.isArray(result?.fileIds)
        ? result.fileIds
        : [];
  const normalized = ids.map((id: any) => Number(id)).filter((id: number) => Number.isFinite(id) && id > 0);
  groupFileIdsCache.set(groupId, normalized);
  for (const id of normalized) fileIdToGroupId.set(id, groupId);
  return normalized;
}

function unselectFileFromSelection(fileId: number) {
  const targetId = Number(fileId);
  const file = fileList.value.find(item => Number(item?.id || 0) === targetId);
  if (!file) return;
  const index = fileList.value.indexOf(file);
  setItemSelected(index, false);
}

async function handleTimelineSelectItem(index: number) {
  if (groupedModeActive.value) {
    if (index < 0 || index >= totalRowCount.value) return;
    const fileIndex = getGroupedFileIndexForRowIndex(index);
    if (fileIndex < 0 || fileIndex >= fileList.value.length) return;
    const rowIndex = getGroupedRowIndexForFileIndex(fileIndex);
    if (rowIndex >= 0) {
      await fetchGroupedRowsRange(rowIndex, rowIndex + 1);
    }
    if (!ensureGroupedFileAtIndex(fileIndex)) return;
    if (fileIndex === selectedItemIndex.value) return;

    checkUnsavedChanges(() => {
      selectedItemIndex.value = fileIndex;
      if (!selectMode.value) {
        lastSelectedIndex.value = fileIndex;
      }
    });
    return;
  }

  if (index < 0 || index >= fileList.value.length) return;
  if (index === selectedItemIndex.value) return;

  checkUnsavedChanges(() => {
    selectedItemIndex.value = index;
  });
}

// Shows the upscaled (cached) result of the focused photo in the file explorer, with the file selected.
async function revealUpscaledResult() {
  const file = fileList.value[selectedItemIndex.value];
  if (!file?.file_path) return;
  if (!upscalerConfigured(config.settings as any)) {
    toast.info(t('image_viewer.upscale_no_result'));
    return;
  }
  const resultPath = await upscaleResultPath(file.file_path);
  if (!resultPath) {
    toast.info(t('image_viewer.upscale_no_result'));
    return;
  }
  revealPath(resultPath);
}

function currentOriginalsUnavailable() {
  if (selectMode.value && selectionHasUnavailable.value) return true;
  const files = selectMode.value ? getActionableSelectedItems() : [fileList.value[selectedItemIndex.value]];
  return files.some(isOriginalUnavailable);
}
async function requireOriginalFiles(files: any[]) {
  if (files.some(isOriginalUnavailable)) {
    toast.warning(t('offline.requires_original'));
    return false;
  }
  const libraryId = libConfig._libraryId;
  for (let i = 0; i < files.length; i += 8) {
    const results = await Promise.all(files.slice(i, i + 8).map(async file => {
      if (!file?.file_path) return false;
      try {
        const available = await checkFileAccessibility(file.file_path);
        if (libraryId === libConfig._libraryId) setFileAccessibility(file.file_path, available);
        return available;
      } catch { return false; }
    }));
    if (libraryId !== libConfig._libraryId) return false;
    if (results.some(available => !available)) {
      toast.warning(t('offline.requires_original'));
      return false;
    }
  }
  return true;
}
async function requireCurrentOriginals() {
  const files = selectMode.value ? await getActionableSelectedItemsForAction() : [fileList.value[selectedItemIndex.value]].filter(Boolean);
  return !!files?.length && await requireOriginalFiles(files);
}

const batchRenameSelection = ref<{ files: any[]; libraryId: string } | null>(null);
let batchRenameOpening = false;
async function openBatchRename() {
  if (batchRenameSelection.value || batchRenameOpening || selectedCount.value === 0) return;
  batchRenameOpening = true;
  const libraryId = libConfig._libraryId;
  const requestId = currentContentRequestId;
  const selectedIds = new Set(selectedFileIds);
  try {
    const byId = new Map(getActionableSelectedItems()
      .filter(file => selectedIds.has(Number(file.id)))
      .map(file => [Number(file.id), file]));
    const orderedIds = byId.size === selectedIds.size
      ? Array.from(byId.keys())
      : await getCurrentQueryFileIds();
    if (!Array.isArray(orderedIds) || libraryId !== libConfig._libraryId || requestId !== currentContentRequestId || !selectMode.value) return;
    if (selectedIds.size !== selectedFileIds.size || Array.from(selectedIds).some(id => !selectedFileIds.has(id))) return;
    const files = orderedIds.filter(id => selectedIds.has(Number(id)))
      .map(id => byId.get(Number(id)) || { id: Number(id) });
    if (files.length !== selectedIds.size) { toast.error(t('info_panel.selection_load_failed')); return; }
    batchRenameSelection.value = { files, libraryId };
  } catch (error) {
    toast.error(String(error));
  } finally { batchRenameOpening = false; }
}
function onBatchRenameDone(result: any) {
  const selection = batchRenameSelection.value;
  batchRenameSelection.value = null;
  if (!selection || selection.libraryId !== libConfig._libraryId) return;
  fileInfoRevision.value++;
  toast.success(t('msgbox.batch_rename.success', { count: result.items.length }));
  refreshContentFromSelectionChange();
}

function clickRename() {
  if (currentOriginalsUnavailable()) return;
  // Skip while an inline input is active (e.g. FileInfo rename, where Enter confirms the edit).
  if (uiStore.inputStack.length > 0) return;
  if (selectMode.value) { void openBatchRename(); return; }
  renamingFileName.value = extractFileName(fileList.value[selectedItemIndex.value].name);
  showRenameMsgbox.value = true;
}

async function clickSetAlbumCover() {
  const file = fileList.value[selectedItemIndex.value];
  const albumId = libConfig.album.id || file?.album_id;
  
  if (file && albumId) {
    try {
      const result = await setAlbumCover(albumId, file.id);
      if (result === null) throw new Error('Failed to update album cover');
      await tauriEmit('album-cover-changed', { albumId: albumId, fileId: file.id });
      toast.success(localeMsg.value.tooltip.set_album_cover.success);
    } catch (error) {
      toast.error(localeMsg.value.tooltip.set_album_cover.failed);
    }
  }
}

async function clickSetDesktopWallpaper() {
  const file = fileList.value[selectedItemIndex.value];
  if (!file?.file_path || !await requireOriginalFiles([file])) return;
  const companionPath = file.media_subtype === 'raw_jpeg_pair'
    ? String(file.live_photo_video_path || '')
    : null;
  try {
    await setDesktopWallpaper(file.file_path, companionPath || null);
    toast.success(localeMsg.value.tooltip.set_desktop_wallpaper.success);
  } catch (error) {
    console.error('Failed to set desktop wallpaper:', error);
    toast.error(localeMsg.value.tooltip.set_desktop_wallpaper.failed);
  }
}

function handleItemAction(payload: { action: string, index: number }) {
  if (isSlideShow.value || isUpdatingRawGrouping.value) return;

  const { action, index } = payload;
  if (index >= 0) selectedItemIndex.value = index; // Panel actions have no thumbnail index.
  if (currentOriginalsUnavailable() && requiresOriginalAction(action)) return;

  if (action.startsWith('rating-')) {
    const rating = Number.parseInt(action.slice('rating-'.length), 10);
    if (!Number.isNaN(rating)) {
      void (selectMode.value ? selectModeSetRatings(rating) : setSelectedFileRating(rating));
    }
    return;
  }

  if (action.startsWith('culling-')) {
    const toggle = action.endsWith('-toggle');
    const baseAction = toggle ? action.slice(0, -'-toggle'.length) : action;
    const cullingFlag = baseAction === 'culling-pick'
      ? 1
      : baseAction === 'culling-reject'
        ? 2
        : baseAction === 'culling-unreviewed'
          ? 0
          : -1;
    if (cullingFlag >= 0) {
      if (selectMode.value) {
        void selectModeSetCullingFlags(cullingFlag, toggle);
      } else {
        void setSelectedFileCullingFlag(cullingFlag, false, toggle);
      }
    }
    return;
  }
  if (action.startsWith('open-external-app:')) {
    void openInExternalApp(action.slice('open-external-app:'.length));
    return;
  }
  if (action === 'manage-external-apps') {
    showExternalAppsDialog.value = true;
    return;
  }

  const actionMap = {
    'open': () => openImageViewer(selectedItemIndex.value, true),
    'print': () => void printImage(selectedItemIndex.value),
    'edit': () => void openImageEditor(selectedItemIndex.value),
    'open-external-app': () => {
      void openInExternalApp();
    },
    'compare-selected-images': () => {
      const files = getActionableSelectedItems().filter(item => item.file_type === 1 || item.file_type === 3);
      if (files.length < 2) return;
      void openImageViewer(0, true, false, {
        files,
        forceSplitCount: files.length === 2 ? 2 : 4,
      });
    },
    'create-montage': () => void openMontage(),
    'copy': () => void clickCopyImages(fileList.value[selectedItemIndex.value]),
    'rename': clickRename,
    'move-within-library': () => showMoveTo.value = true,
    'move-to-folder': () => void onMoveToFolder(),
    'copy-to-folder': () => void onCopyToFolder(),
    'trash': () => openFileDeletion(),
    'remove-from-collection': () => {
      if (currentQuerySource.value === 'collection' && currentCollectionId.value) {
        void removeFileFromCurrentCollection(selectedItemIndex.value);
      }
    },
    'reveal': () => revealPath(fileList.value[selectedItemIndex.value].file_path),
    'upscale-studio': () => {
      const file = fileList.value[selectedItemIndex.value];
      if (isRealFileItem(file) && file.file_path) void openUpscaleStudio(String(file.file_path));
    },
    'show-in-album': () => {
      const file = fileList.value[selectedItemIndex.value];
      if (isRealFileItem(file)) emit('showInAlbum', file);
    },
    'reveal-upscaled': () => void revealUpscaledResult(),
    'convert-to-jpeg': () => void openConvertDialog(),
    'add-restart-markers': () => void addRestartMarkersToSelection(),
    'refresh-file-info': () => selectMode.value ? startSelectedFileRefresh() : void updateFile(fileList.value[selectedItemIndex.value], true),
    'save-xmp': async () => {
      const ids = selectMode.value
        ? Array.from(selectedFileIds)
        : [fileList.value[selectedItemIndex.value]?.id].filter(Boolean);
      if (!ids.length) return;
      try {
        const result = await saveXmpMetadata(ids, libConfig._libraryId);
        if (result.savedIds.length) toast.success(t('menu.file.xmp_save_success', { count: result.savedIds.length }));
        if (result.failures.length) {
          toast.error(t('menu.file.xmp_save_failed', { count: result.failures.length }) + ': ' + result.failures[0].error);
        }
      } catch (error) { toast.error(String(error)); }
    },
    'favorite-all': () => void selectModeSetFavorites(true),
    'unfavorite-all': () => void selectModeSetFavorites(false),
    'remove-selected-from-collection': () => void removeSelectedFromCollection(),
    'favorite': toggleFavorite,
    'rotate': clickRotate,
    'info': () => (config.settings.infoInWindow ? void toggleInfoWindow() : toggleInfoPanel()),
    'tag': clickTag,
    'add-to-collection': clickAddToCollection,
    'comment': () => openCommentEditor(),
    'search-similar': () => enterSimilarSearchMode(fileList.value[selectedItemIndex.value]),
    'find-person': () => {
      if (!config.settings.face.enabled) return;
      enterPersonSearchMode(fileList.value[selectedItemIndex.value]);
    },
    'set-album-cover': clickSetAlbumCover,
    'set-desktop-wallpaper': () => void clickSetDesktopWallpaper(),
  };

  if ((actionMap as any)[action]) {
    // Check for unsaved changes before performing action, especially if it might change the context
    // Most actions here operate on `index` which becomes the selected index. 
    // If index is different from current selectedItemIndex, we should check.
    
    if (index !== selectedItemIndex.value) {
        checkUnsavedChanges(() => {
             (actionMap as any)[action]();
        });
    } else {
         (actionMap as any)[action]();
    }
  }
}

function requestNavigate(direction: 'prev' | 'next') {
  checkUnsavedChanges(() => {
    const viewer = showQuickView.value ? quickViewMediaRef.value : (isFilmstripView.value ? filmStripMediaRef.value : null);
    
    if (direction === 'next') {
      if (viewer) {
        viewer.triggerNext();
      } else {
        performNavigate('next');
      }
    } else {
      if (viewer) {
        viewer.triggerPrev();
      } else {
        performNavigate('prev');
      }
    }
  });
}

function performNavigate(direction: 'prev' | 'next') {
  checkUnsavedChanges(() => {
    if (direction === 'next') {
      if (selectedItemIndex.value < fileList.value.length - 1) {
        selectedItemIndex.value += 1;
      }
    } else {
      if (selectedItemIndex.value > 0) {
        selectedItemIndex.value -= 1;
      }
    }
  });
}

function updateScrollPosition(currentScrollTop: number, currentScrollHeight: number) {
    if (!isFilmstripView.value) {
      // Calculate max scroll top
      const totalRows = Math.ceil(scrollbarTotal.value / columnCount.value);
      const topPadding = config.settings.autoHideBars ? 0 : 38;
      const bottomPadding = layoutStatusBar.value ? 32 : 4;
      
      // Determine effective scroll height
      // If provided (from event), use it. Otherwise calculate based on layout.
      let scrollHeight = currentScrollHeight;
      if (!scrollHeight) {
         const contentHeight = layoutContentHeight.value > 0
            ? layoutContentHeight.value 
            : (totalRows * itemSize.value);
         scrollHeight = contentHeight + topPadding + bottomPadding;
      }

      const maxScrollTop = Math.max(0, scrollHeight - containerHeight.value);
      
      if (maxScrollTop <= 0) {
        scrollPosition.value = 0;
      } else {
        const ratio = Math.min(1, Math.max(0, currentScrollTop / maxScrollTop));
        const maxIndex = Math.max(1, scrollbarTotal.value - scrollbarPageSize.value);
        scrollPosition.value = Math.round(ratio * maxIndex);
      }
    } else if (isFilmstripView.value) {
      // Fallback for filmstrip or other layouts (horizontal)
      const rowIndex = Math.floor(currentScrollTop / itemSize.value);
      scrollPosition.value = rowIndex * columnCount.value;
    }
}

function handleGridScroll(event: any) {
  if (event && event.target) {
    if (applyScrollAnchor()) {
      // restoring relative to the selected file: do not save transient positions
    } else if (reapplyScrollGuard(event.target.scrollTop)) {
      // restoring: neither save nor track the transient position
    } else if (hasRestoredInitialSelection || pendingInitialSelectedIndex < 0) {
      const top = event.target.scrollTop;
      if (scrollSaveTimer) clearTimeout(scrollSaveTimer);
      scrollSaveTimer = setTimeout(() => { void setLastScrollTop(Number(top) || 0); }, 500);
      saveAlbumStateSoon();
    }
    updateScrollPosition(
        event.target.scrollTop, 
        event.target.scrollHeight
    );
  }
}

function handleLayoutUpdate({ height }: { height: number }) {
  layoutContentHeight.value = height;
  if (gridViewRef.value && scrollGuardTop > 0) {
    reapplyScrollGuard(gridViewRef.value.getScrollTop());
  }
  if (scrollAnchor) applyScrollAnchor();
  if (gridViewRef.value) {
    updateScrollPosition(gridViewRef.value.getScrollTop(), 0);
  }
}

function markDedupSourceUpdated(requestId?: number) {
  if (requestId !== undefined && requestId !== currentContentRequestId) {
    return;
  }
  dedupSourceVersion.value += 1;
}

function handleScrollUpdate(newIndex: number) {
  scrollPosition.value = newIndex;
  
  if (!isFilmstripView.value && gridViewRef.value) {
    // Calculate ratio (0 to 1)
    const maxIndex = Math.max(1, scrollbarTotal.value - scrollbarPageSize.value);
    const ratio = Math.min(1, Math.max(0, newIndex / maxIndex));
    
    // Calculate max scroll top
    const totalRows = Math.ceil(scrollbarTotal.value / columnCount.value);
    const topPadding = config.settings.autoHideBars ? 0 : 38;
    const bottomPadding = layoutStatusBar.value ? 32 : 4;
    
    // Use reported layout height when available; date headers also affect normal grid height.
    const contentHeight = layoutContentHeight.value > 0
      ? layoutContentHeight.value 
      : (totalRows * itemSize.value);
      
    const totalHeight = contentHeight + topPadding + bottomPadding;
    const maxScrollTop = Math.max(0, totalHeight - containerHeight.value);
    
    const newScrollTop = ratio * maxScrollTop;
    
    gridViewRef.value.scrollToPosition(newScrollTop);
  } else if (gridScrollContainerRef.value) {
    // For filmstrip or other layouts, fallback to simple calculation or existing logic
    // But filmstrip uses horizontal scroll, handled differently.
    // This block might be for fallback.
    const rowIndex = Math.floor(newIndex / columnCount.value);
    const newScrollTop = rowIndex * itemSize.value;
    gridScrollContainerRef.value.scrollTop = newScrollTop;
  }
}

// Keyboard navigation actions
const keyActions = {
  ArrowDown: () => {
    if (getActivePreviewMode() !== 'none') return;
    checkUnsavedChanges(() => {
      if (gridViewRef.value) {
        if (usesGeometryNavigation.value) {
          // Use geometry-aware navigation for variable-sized layouts.
          const nextIndex = gridViewRef.value.getNextItemIndex(selectedItemIndex.value, 'down');
          selectedItemIndex.value = nextIndex !== -1 ? nextIndex : selectedItemIndex.value;
        } else {
          selectedItemIndex.value = Math.min(selectedItemIndex.value + gridViewRef.value.getColumnCount(), fileList.value.length - 1);
        }
      }
    });
  },
  ArrowUp: () => {
    if (getActivePreviewMode() !== 'none') return;
    checkUnsavedChanges(() => {
      if (gridViewRef.value) {
        if (usesGeometryNavigation.value) {
          // Use geometry-aware navigation for variable-sized layouts.
          const nextIndex = gridViewRef.value.getNextItemIndex(selectedItemIndex.value, 'up');
          selectedItemIndex.value = nextIndex !== -1 ? nextIndex : selectedItemIndex.value;
        } else {
          selectedItemIndex.value = Math.max(selectedItemIndex.value - gridViewRef.value.getColumnCount(), 0);
        }
      }
    });
  },
  Home: () => {
    checkUnsavedChanges(() => {
      selectedItemIndex.value = 0;
    });
  },
  End: () => {
    checkUnsavedChanges(() => {
      selectedItemIndex.value = fileList.value.length - 1;
    });
  },
};

// Local keydown handler for navigation (prevents default browser behavior)
function handleLocalKeyDown(event: KeyboardEvent) {
  if (event.defaultPrevented || isUpdatingRawGrouping.value) return;

  // Do not intercept editing shortcuts while typing.
  const target = event.target as HTMLElement;
  if (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable) {
    return;
  }

  // Check if there are modal dialogs
  if (uiStore.inputStack.length > 0) {
    return;
  }

  if (matchesShortcut('view.findFile', event, shortcutPlatform)) {
    event.preventDefault();
    openNameFilter();
    return;
  }

  if (matchesShortcut('file.paste', event, shortcutPlatform)) {
    event.preventDefault();
    void pasteClipboardImage();
    return;
  }

  if (uiStore.activePane === 'left-sidebar') {
    return;
  }

  if (isMapVisible.value && (event.key === 'Space' || event.key === ' ')) {
    event.preventDefault();
    return;
  }

  if (event.key === 'Shift') {
    if (selectedItemIndex.value >= 0) {
      keyboardSelectionAnchorIndex.value = selectedItemIndex.value;
    }
    return;
  }

  if (selectMode.value && matchesShortcut('file.selectNone', event, shortcutPlatform)) {
    event.preventDefault();
    selectNoneInCurrentList();
    return;
  }

  if (selectMode.value && matchesShortcut('file.invertSelection', event, shortcutPlatform)) {
    event.preventDefault();
    void invertSelectionInCurrentList();
    return;
  }

  if (getActivePreviewMode() !== 'none' && matchesShortcut('view.infoTip', event, shortcutPlatform)) {
    event.preventDefault();
    if (!event.repeat) toggleInfoTip();
    return;
  }

  if (matchesShortcut('meta.info', event, shortcutPlatform)) {
    event.preventDefault();
    void (config.settings.infoInWindow ? toggleInfoWindow() : toggleInfoPanel());
    return;
  }

  if (showQuickView.value && fileList.value[selectedItemIndex.value]?.file_type !== 2 && (event.key === ' ' || event.key === 'Space') && matchesShortcut('view.quickPreview', event, shortcutPlatform)) {
    event.preventDefault();
    // macOS dispatches this shortcut through the capture/global channel.
    if (!isMac && !event.repeat) closeQuickPreview();
    return;
  }

  if (matchesShortcut('view.close', event, shortcutPlatform)) {
    // Close Quick Preview in one step, even in fullscreen. Unmount restores
    // the native window while preserving the saved fullscreen preference.
    if (showQuickView.value) {
      event.preventDefault();
      closeQuickPreview();
      return;
    }
    // Filmstrip is an embedded layout, so Escape returns to that layout.
    const preview = getActivePreviewMediaRef();
    if (preview?.isFullScreen) {
      event.preventDefault();
      void preview.exitPreviewFullScreen();
      return;
    }
    if (selectMode.value) {
      if (selectionPanelOpen.value) config.rightPanel.show = false;
      handleSelectMode(false);
      event.preventDefault();
      return;
    }
    if (tempViewMode.value !== 'none') {
      exitTempViewMode();
      event.preventDefault();
      return;
    } else if (config.rightPanel.show) {
      config.rightPanel.show = false;
      event.preventDefault();
      return;
    }
  }

  if (matchesShortcut('file.selectAll', event, shortcutPlatform)) {
    event.preventDefault();
    void selectAllInCurrentList();
    return;
  }

  if (selectedItemIndex.value < 0 || fileList.value.length === 0) {
    return;
  }

  if (matchesShortcut('file.convertToJpeg', event, shortcutPlatform)) {
    event.preventDefault();
    if (!event.repeat) void openConvertDialog();
    return;
  }

  if (canReorderByDrag.value) {
    const moveDirection = matchesShortcut('view.moveItemLeft', event, shortcutPlatform) ? 'left'
      : matchesShortcut('view.moveItemRight', event, shortcutPlatform) ? 'right'
        : matchesShortcut('view.moveItemUp', event, shortcutPlatform) ? 'up'
          : matchesShortcut('view.moveItemDown', event, shortcutPlatform) ? 'down' : null;
    if (moveDirection) {
      event.preventDefault();
      queueKeyboardReorder(moveDirection);
      return;
    }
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

  const ratingShortcut = getMatchedRating(event);
  if (ratingShortcut !== null) {
    event.preventDefault();
    if (selectMode.value && selectedCount.value === 0) return;
    if (selectMode.value) {
      void selectModeSetRatings(ratingShortcut);
    } else {
      if (!event.repeat) void setSelectedFileRating(ratingShortcut, event.shiftKey && config.settings.shiftAdvanceMetadata === true);
    }
    return;
  }

  const cullingShortcut = getMatchedCulling(event);
  if (cullingShortcut !== null) {
    event.preventDefault();
    if (selectMode.value && selectedCount.value === 0) return;
    if (selectMode.value) {
      void selectModeSetCullingFlags(cullingShortcut, cullingShortcut !== 0);
    } else {
      if (!event.repeat) void setSelectedFileCullingFlag(cullingShortcut, event.shiftKey && config.settings.shiftAdvanceMetadata === true, cullingShortcut !== 0);
    }
    return;
  }

  if (matchesShortcut('view.toggleBarsLayout', event, shortcutPlatform)) {
    if (target.tagName === 'SELECT' || target.tagName === 'INPUT' || target.tagName === 'TEXTAREA') return;
    event.preventDefault();
    // Bars take their own space (grid below them) or are hidden; unlike S they never float over the thumbnails.
    if (!event.repeat) config.settings.autoHideBars = !config.settings.autoHideBars;
    return;
  }

  if (matchesShortcut('view.toggleBars', event, shortcutPlatform)) {
    if (target.tagName === 'SELECT' || target.tagName === 'INPUT' || target.tagName === 'TEXTAREA') return;
    event.preventDefault();
    if (!event.repeat) toggleBarsByKey();
    return;
  }

  if (config.settings.aiSearchEnabled && matchesShortcut('file.searchSimilar', event, shortcutPlatform)) {
    event.preventDefault();
    if (selectMode.value && selectedCount.value === 0) return;
    enterSimilarSearchMode(fileList.value[selectedItemIndex.value]);
    return;
  }

  // Ctrl+Z right after a photo left the list because of its new rating: back it comes.
  if (ratingUndo && (event.ctrlKey || event.metaKey) && !event.shiftKey && !event.altKey && event.code === 'KeyZ'
      && target.tagName !== 'INPUT' && target.tagName !== 'TEXTAREA' && target.tagName !== 'SELECT') {
    event.preventDefault();
    if (!event.repeat) void undoRatingRemoval();
    return;
  }

  if (matchesShortcut('file.openExternalApp', event, shortcutPlatform)) {
    event.preventDefault();
    if (selectMode.value && selectedCount.value === 0) return;
    void openInExternalApp();
    return;
  }

  if (matchesShortcut('file.revealUpscaled', event, shortcutPlatform)) {
    event.preventDefault();
    if (selectMode.value && selectedCount.value === 0) return;
    void revealUpscaledResult();
    return;
  }

  if (matchesShortcut('file.reveal', event, shortcutPlatform)) {
    event.preventDefault();
    if (selectMode.value && selectedCount.value === 0) return;
    if (!currentOriginalsUnavailable()) revealPath(fileList.value[selectedItemIndex.value].file_path);
    return;
  }

  if (getActivePreviewMode() !== 'none' && matchesShortcut('view.cycleBackground', event, shortcutPlatform)) {
    event.preventDefault();
    config.cycleViewBackground();
    void tauriEmit('settings-viewBackground-changed', config.settings.viewBackground);
    return;
  }

  const viewBackground = getMatchedViewBackground(event);
  if (getActivePreviewMode() !== 'none' && viewBackground !== null) {
    event.preventDefault();
    setPreviewViewBackground(viewBackground);
    return;
  }

  if (target.tagName !== 'SELECT' && matchesShortcut('view.cycleRawPreview', event, shortcutPlatform)) {
    if (!event.repeat && getActivePreviewMediaRef()?.cycleRawPreview?.()) event.preventDefault();
    return;
  }
  if (getActivePreviewMode() !== 'none' && matchesShortcut('view.toggleFullscreen', event, shortcutPlatform)) {
    if (target.tagName === 'SELECT') return;
    event.preventDefault();
    if (!event.repeat) void getActivePreviewMediaRef()?.toggleFullScreen?.();
    return;
  }
  if (getActivePreviewMode() !== 'none' && matchesShortcut('view.upscale', event, shortcutPlatform)) {
    if (target.tagName === 'SELECT' || target.tagName === 'INPUT' || target.tagName === 'TEXTAREA') return;
    event.preventDefault();
    if (!event.repeat) getActivePreviewMediaRef()?.toggleUpscale?.();
    return;
  }
  if (getActivePreviewMode() !== 'none' && (matchesShortcut('view.upscalePrev', event, shortcutPlatform) || matchesShortcut('view.upscaleNext', event, shortcutPlatform))) {
    if (target.tagName === 'SELECT' || target.tagName === 'INPUT' || target.tagName === 'TEXTAREA') return;
    event.preventDefault();
    if (!event.repeat) getActivePreviewMediaRef()?.cycleUpscale?.(matchesShortcut('view.upscaleNext', event, shortcutPlatform) ? 1 : -1);
    return;
  }
  if (getActivePreviewMode() !== 'none' && matchesShortcut('view.toggleAfAreas', event, shortcutPlatform)) {
    if (target.tagName === 'SELECT') return;
    event.preventDefault();
    if (!event.repeat) getActivePreviewMediaRef()?.toggleAfAreas?.();
    return;
  }

  if (getActivePreviewMode() !== 'none' && matchesShortcut('view.saveViewport', event, shortcutPlatform)) {
    if (target.tagName === 'SELECT' || target.tagName === 'INPUT' || target.tagName === 'TEXTAREA') return;
    event.preventDefault();
    if (!event.repeat) getActivePreviewMediaRef()?.saveViewport?.();
    return;
  }
  if (getActivePreviewMode() !== 'none' && matchesShortcut('view.clearViewport', event, shortcutPlatform)) {
    if (target.tagName === 'SELECT' || target.tagName === 'INPUT' || target.tagName === 'TEXTAREA') return;
    event.preventDefault();
    if (!event.repeat) getActivePreviewMediaRef()?.clearSavedViewport?.();
    return;
  }

  if (getActivePreviewMode() !== 'none' && matchesShortcut('view.cyclePanBeyondEdges', event, shortcutPlatform)) {
    if (target.tagName === 'SELECT' || target.tagName === 'INPUT' || target.tagName === 'TEXTAREA') return;
    event.preventDefault();
    if (!event.repeat) toast.info(t(`image_viewer.${PAN_MODE_LABEL_KEYS[cyclePanMode(config)]}`));
    return;
  }

  if (getActivePreviewMode() !== 'none' && matchesShortcut('view.zoomLock', event, shortcutPlatform)) {
    if (target.tagName === 'SELECT' || target.tagName === 'INPUT' || target.tagName === 'TEXTAREA') return;
    event.preventDefault();
    if (!event.repeat) getActivePreviewMediaRef()?.toggleZoomLock?.();
    return;
  }

  if (getActivePreviewMode() !== 'none' && matchesShortcut('view.viewportLockMode', event, shortcutPlatform)) {
    if (target.tagName === 'SELECT' || target.tagName === 'INPUT' || target.tagName === 'TEXTAREA') return;
    event.preventDefault();
    if (!event.repeat) toast.info(t(toggleViewportLockMode(config) === 1 ? 'image_viewer.viewport_lock_mode_free' : 'image_viewer.viewport_lock_mode_block'));
    return;
  }

  if (getActivePreviewMode() !== 'none' && matchesShortcut('view.viewportLockCarry', event, shortcutPlatform)) {
    if (target.tagName === 'SELECT' || target.tagName === 'INPUT' || target.tagName === 'TEXTAREA') return;
    event.preventDefault();
    if (!event.repeat) toast.info(t(toggleViewportLockCarry(config) ? 'image_viewer.viewport_lock_carry_on' : 'image_viewer.viewport_lock_carry_off'));
    return;
  }

  if (getActivePreviewMode() !== 'none' && matchesShortcut('view.viewportLock', event, shortcutPlatform)) {
    if (target.tagName === 'SELECT' || target.tagName === 'INPUT' || target.tagName === 'TEXTAREA') return;
    event.preventDefault();
    if (!event.repeat) getActivePreviewMediaRef()?.toggleViewportLock?.();
    return;
  }

  // Typed zoom: digits on the numpad (or the plain top row) set that zoom in percent,
  // e.g. 5 then 5 -> 55 %. Shift+digit stays reserved for ratings.
  if (getActivePreviewMode() !== 'none' && !event.ctrlKey && !event.altKey && !event.metaKey
    && /^[0-9]$/.test(event.key) && (event.code.startsWith('Numpad') || !event.shiftKey)
    && target.tagName !== 'SELECT' && target.tagName !== 'INPUT' && target.tagName !== 'TEXTAREA') {
    if (getActivePreviewMediaRef()?.typeZoomDigit?.(event.key)) {
      event.preventDefault();
      return;
    }
  }

  if (getActivePreviewMode() !== 'none' && matchesShortcut('view.zoomFit', event, shortcutPlatform)) {
    event.preventDefault();
    if (!event.repeat) {
      if (getActivePreviewMode() === 'quick-view') {
        quickViewZoomFit.value = !quickViewZoomFit.value;
      } else {
        filmStripZoomFit.value = !filmStripZoomFit.value;
      }
    }
    return;
  }

  if (getActivePreviewMode() !== 'none' && matchesShortcut('view.zoomFitScreen', event, shortcutPlatform)) {
    event.preventDefault();
    if (!event.repeat) getActivePreviewMediaRef()?.zoomFitScreen?.();
    return;
  }

  if (getActivePreviewMode() !== 'none' && matchesShortcut('view.zoomActual', event, shortcutPlatform)) {
    event.preventDefault();
    if (!event.repeat) getActivePreviewMediaRef()?.zoomActualSize?.();
    return;
  }

  if (getActivePreviewMode() !== 'none' && matchesShortcut('view.zoomIn', event, shortcutPlatform) && event.key === '=') {
    event.preventDefault();
    getActivePreviewMediaRef()?.zoomIn?.();
    return;
  }

  if (getActivePreviewMode() !== 'none' && matchesShortcut('view.zoomOut', event, shortcutPlatform) && event.key === '-') {
    event.preventDefault();
    getActivePreviewMediaRef()?.zoomOut?.();
    return;
  }

  if (getActivePreviewMode() === 'none' && matchesShortcut('view.zoomIn', event, shortcutPlatform) && event.key === '=') {
    if (!isContentInteractionActive()) return;
    event.preventDefault();
    setGridSize(gridSize.value + 10);
    return;
  }

  if (getActivePreviewMode() === 'none' && matchesShortcut('view.zoomOut', event, shortcutPlatform) && event.key === '-') {
    if (!isContentInteractionActive()) return;
    event.preventDefault();
    setGridSize(gridSize.value - 10);
    return;
  }

  if (matchesShortcut('meta.favorite', event, shortcutPlatform)) {
    event.preventDefault();
    if (selectMode.value) {
      void toggleSelectModeFavorite();
    } else {
      if (!event.repeat) void toggleFavorite(event.shiftKey && config.settings.shiftAdvanceMetadata === true);
    }
    return;
  }

  if (matchesShortcut('meta.tag', event, shortcutPlatform)) {
    event.preventDefault();
    if (selectMode.value && selectedCount.value === 0) return;
    void clickTag();
    return;
  }

  if (matchesShortcut('meta.edit', event, shortcutPlatform)) {
    event.preventDefault();
    if (!event.repeat) void openCommentEditor();
    return;
  }

  if (matchesShortcut('meta.collection', event, shortcutPlatform)) {
    event.preventDefault();
    if (selectMode.value && selectedCount.value === 0) return;
    void clickAddToCollection();
    return;
  }

  if (matchesShortcut('meta.rotate', event, shortcutPlatform)
    || matchesShortcut('meta.rotateCounterclockwise', event, shortcutPlatform)) {
    event.preventDefault();
    if (selectMode.value && selectedCount.value === 0) return;
    void rotateSelected(event.shiftKey ? -90 : 90);
    return;
  }

  if (matchesShortcut('file.moveTo', event, shortcutPlatform)) {
    event.preventDefault();
    if (selectMode.value && selectedCount.value === 0) return;
    if (!currentOriginalsUnavailable()) showMoveTo.value = true;
    return;
  }

  if (matchesShortcut('file.rename', event, shortcutPlatform)) {
    event.preventDefault();
    event.stopPropagation();
    clickRename();
    return;
  }

  if (!isMac && matchesShortcut('view.first', event, shortcutPlatform)) {
    event.preventDefault();
    checkUnsavedChanges(() => {
      selectedItemIndex.value = 0;
    });
    return;
  }

  if (!isMac && matchesShortcut('view.last', event, shortcutPlatform)) {
    event.preventDefault();
    checkUnsavedChanges(() => {
      selectedItemIndex.value = fileList.value.length - 1;
    });
    return;
  }

  if (matchesShortcut('view.pageUp', event, shortcutPlatform) || matchesShortcut('view.pageDown', event, shortcutPlatform)) {
    if (getActivePreviewMode() === 'none') {
      event.preventDefault();
      return; // Navigation is dispatched once through global-keydown below.
    }
    // Viewer: Page Up / Page Down step to the previous / next photo.
    event.preventDefault();
    requestNavigate(matchesShortcut('view.pageUp', event, shortcutPlatform) ? 'prev' : 'next');
    return;
  }

  const handledKeys = ['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Home', 'End', 'Enter', 'Space', ' '];

  if (!isMac) {
    handleQuickPreviewShortcut(event);
  }

  if (handledKeys.includes(event.key)) {
    event.preventDefault();
  }

  const isFilmstrip = isFilmstripView.value;
  const selectionDirection =
    event.key === 'ArrowRight' || (isFilmstrip && event.key === 'ArrowDown')
      ? 'next'
      : event.key === 'ArrowLeft' || (isFilmstrip && event.key === 'ArrowUp')
        ? 'prev'
        : null;

  if (event.shiftKey && selectionDirection && toggleKeyboardSelection(selectionDirection)) {
    return;
  }

  if (event.key === 'ArrowRight' || (isFilmstrip && event.key === 'ArrowDown')) {
    requestNavigate('next');
  } else if (event.key === 'ArrowLeft' || (isFilmstrip && event.key === 'ArrowUp')) {
    requestNavigate('prev');
  }
}

function handlePreviewSpaceKeyDown(event: KeyboardEvent) {
  const mode = getActivePreviewMode();
  const togglesSelection = selectMode.value && mode === 'filmstrip' && !isSlideShow.value;
  if (mode === 'none' || (!togglesSelection && fileList.value[selectedItemIndex.value]?.file_type !== 2)
    || uiStore.inputStack.length > 0 || uiStore.activePane === 'left-sidebar') return;
  handleVideoEscapeShortcut(event, shortcutPlatform, () => handleLocalKeyDown(event));
  if (event.defaultPrevented) return;
  // Consume Space before video.js controls. macOS performs selection through
  // the App capture/global channel; other platforms dispatch it here once.
  handleVideoPlaybackShortcut(event, shortcutPlatform, () => {
    if (togglesSelection) {
      if (!isMac) handleQuickPreviewShortcut(event);
    } else {
      getActivePreviewMediaRef()?.togglePlay?.();
    }
  });
}

function handleQuickPreviewShortcut(event: { key: string; code?: string; repeat?: boolean }): boolean {
  if (!matchesShortcut('view.quickPreview', event, shortcutPlatform)) {
    return false;
  }
  if (event.repeat) return true;

  if (event.key === 'Enter') {
    if (!showQuickView.value && !isFilmstripView.value) {
      showQuickView.value = true;
      quickViewZoomFit.value = true;
    }
    return true;
  }

  if (event.key !== 'Space' && event.key !== ' ') {
    return false;
  }

  if (selectMode.value && getActivePreviewMode() !== 'quick-view') {
    checkUnsavedChanges(() => { void handleItemSelectToggled(selectedItemIndex.value); });
    return true;
  }

  // Video Space is dispatched once by the capture handler above.
  if (getActivePreviewMode() !== 'none' && fileList.value[selectedItemIndex.value]?.file_type === 2) return true;

  if (getActivePreviewMode() === 'quick-view') {
    closeQuickPreview();
  } else if (!isFilmstripView.value) {
    showQuickView.value = true;
    quickViewZoomFit.value = true;
  }

  return true;
}

function handleLocalKeyUp(event: KeyboardEvent) {
  if (event.key === 'Shift') {
    keyboardSelectionAnchorIndex.value = -1;
  }
}

function isContentInteractionActive() {
  return isContentHovered.value && !uiStore.mapActive;
}

// Fired by the album list / folder tree / disk tree after the user picks a location: hand keyboard
// focus to the thumbnails so Home/End/PgUp/PgDn and arrows act on them (ZPS behaviour).
function handleFocusGridRequest() {
  uiStore.setActivePane('content');
  const el = document.activeElement as HTMLElement | null;
  if (el && el !== contentRootRef.value && el.closest?.('input, textarea, [contenteditable="true"]')) return;
  contentRootRef.value?.focus({ preventScroll: true });
}
onMounted(() => window.addEventListener('lap-focus-grid', handleFocusGridRequest));
onBeforeUnmount(() => window.removeEventListener('lap-focus-grid', handleFocusGridRequest));

function activateContentPane(event?: Event) {
  uiStore.setActivePane('content');
  // Don't steal focus from an editable field: this mousedown.capture runs before the field's own
  // handlers, so focusing contentRoot would blur it (e.g. abort FileInfo's rename on a mere click).
  const target = event?.target as HTMLElement | null;
  if (target?.closest?.('input, textarea, [contenteditable="true"]')) return;
  contentRootRef.value?.focus({ preventScroll: true });
}

function restoreOpenPreviewFocus() {
  if (uiStore.inputStack.length > 0) return;
  activateContentPane();
}

function handleContentWheel(event: WheelEvent) {
  if (!event.ctrlKey) return;
  if (getActivePreviewMode() !== 'none') return;
  if (!isContentInteractionActive()) return;

  event.preventDefault();
  event.stopPropagation();

  const currentSize = gridSize.value;
  const delta = event.deltaY < 0 ? 10 : -10;
  setGridSize(currentSize + delta);
}

function isTextInputFocused() {
  const active = document.activeElement as HTMLElement | null;
  if (!active) return false;
  return active.tagName === 'INPUT' || active.tagName === 'TEXTAREA' || active.isContentEditable;
}

// Global keydown handler (from Tauri)
const handleKeyDown = (e: any) => {
  if (isUpdatingRawGrouping.value) return;
  if (uiStore.activePane === 'left-sidebar') {
    return;
  }

  if (isTextInputFocused()) {
    return;
  }

  if (uiStore.inputStack.length > 0) {
    return;
  }

  const event = e.payload;
  const { key } = event;

  if (matchesShortcut('view.pageUp', event, shortcutPlatform) || matchesShortcut('view.pageDown', event, shortcutPlatform)) {
    if (getActivePreviewMode() !== 'none' || isSlideShow.value || selectedItemIndex.value < 0) return;
    checkUnsavedChanges(() => {
      const direction = matchesShortcut('view.pageUp', event, shortcutPlatform) ? 'up' : 'down';
      const nextIndex = gridViewRef.value?.getNextItemIndex(selectedItemIndex.value, direction, true);
      if (nextIndex !== undefined && nextIndex >= 0) selectedItemIndex.value = nextIndex;
    });
    return;
  }

  if (isMapVisible.value && (key === 'Space' || key === ' ')) {
    return;
  }

  // Disable global shortcuts during slideshow except close for safety.
  if (isSlideShow.value && !matchesShortcut('view.close', event, shortcutPlatform) &&
    !(showQuickView.value && (key === ' ' || key === 'Space') && matchesShortcut('view.quickPreview', event, shortcutPlatform))) {
    return;
  }

  // GridView prevents Space's default behavior before Content's window listener on macOS,
  // so Quick Preview uses the App capture/global channel there.
  if (isMac && handleQuickPreviewShortcut(event)) {
    return;
  }

  if (matchesShortcut('file.openNewWindow', event, shortcutPlatform)) {
    if (selectMode.value && selectedCount.value === 0) return;
    openImageViewer(selectedItemIndex.value, true);
  } else if (
    isMac &&
    selectedItemIndex.value >= 0 &&
    selectedItemIndex.value < fileList.value.length &&
    fileList.value.length > 0 &&
    matchesShortcut('file.rename', event, shortcutPlatform)
  ) {
    // GridView may consume Enter before Content's DOM keydown handler on macOS.
    // Handle the shortcut in the capture/global channel as a fallback.
    clickRename();
  } else if (matchesShortcut('file.copyPath', event, shortcutPlatform)) {
    event.preventDefault?.();
    if (!event.repeat) void clickCopyFilePaths();
  } else if (matchesShortcut('file.copy', event, shortcutPlatform)) {
    if (selectMode.value && selectedCount.value === 0) return;
    event.preventDefault?.();
    if (!event.repeat) void clickCopyImages(fileList.value[selectedItemIndex.value]);
  // macOS handles Cmd+Arrow in App's capture listener before the content DOM handler.
  } else if (isMac && matchesShortcut('view.first', event, shortcutPlatform)) {
    keyActions.Home();
  } else if (isMac && matchesShortcut('view.last', event, shortcutPlatform)) {
    keyActions.End();
  } else if (matchesShortcut('file.editImage', event, shortcutPlatform)) {
    if (selectMode.value && selectedCount.value === 0) return;
    const file = fileList.value[selectedItemIndex.value];
    if (file && (file.file_type === 1 || file.file_type === 3)) {
      void openImageEditor(selectedItemIndex.value);
    }
  } else if (matchesShortcut('file.deletePermanently', event, shortcutPlatform)) {
    event.preventDefault?.();
    if (!event.repeat) void openFileDeletion('permanent');
  } else if (matchesShortcut('file.trash', event, shortcutPlatform)) {
    event.preventDefault?.();
    if (!event.repeat) void openFileDeletion('trash');
  } else if (key === 'ArrowUp' || key === 'ArrowDown') {
    if (event.shiftKey && !event.ctrlKey && !event.metaKey && !event.altKey && !isFilmstripView.value
      && toggleKeyboardSelection(key === 'ArrowDown' ? 'down' : 'up')) return;
    (keyActions as any)[key]();
  }
};

// --- Indexing Logic ---
let unlistenIndexProgress: (() => void) | undefined;
let unlistenIndexFinished: (() => void) | undefined;
let unlistenThumbnailReady: (() => void) | undefined;
let unlistenTriggerNextAlbum: (() => void) | undefined;
let unlistenRefreshContent: (() => void) | undefined;
let unlistenFilesDeleted: (() => void) | undefined;
let unlistenAlbumUpdated: (() => void) | undefined;
const showIndexRecoveryMsgbox = ref(false);
const recoverySkipFilePath = ref('');  // local: file path from crash trace
const indexRecoveryTitle = computed(() => localeMsg.value.search.index.recovery.title);
const indexRecoveryOkText = computed(() => localeMsg.value.search.index.recovery.continue);
const indexRecoverySkipLabel = computed(() => localeMsg.value.search.index.recovery.skip_once);
const indexRecoveryFileLabel = computed(() => localeMsg.value.search.index.recovery.file_label);
const indexRecoveryMessage = computed(() => {
  return localeMsg.value.search.index.recovery.message;
});

async function processNextAlbum(skipFilePath: string | null = null, skipRecoveryCheck = false) {
  if (libConfig.index.albumQueue.length > 0) {
    const albumId = libConfig.index.albumQueue[0];
    // Hide the previous scan's completed progress before awaiting album lookup.
    scanProgressSession.value++;
    libConfig.index.phase = 'complete';
    const album = await getAlbum(albumId);
    if (album) {
      // Check for crash recovery: if trace file exists and matches this album
      if (!skipFilePath && !skipRecoveryCheck) {
        const recoveryInfo = await getIndexRecoveryInfo();
        if (recoveryInfo && Number(recoveryInfo.album_id) === Number(albumId)) {
          recoverySkipFilePath.value = String(recoveryInfo.file_path || '');
          libConfig.index.status = 2;
          showIndexRecoveryMsgbox.value = true;
          return;
        }
      }
      libConfig.index.status = 1;
      libConfig.index.pausedAlbumIds = (libConfig.index.pausedAlbumIds as any[]).filter(
        id => Number(id) !== Number(albumId)
      );
      libConfig.index.albumName = album.name;
      libConfig.index.phase = 'discovering';
      libConfig.index.discovered = 0;
      libConfig.index.processed = 0;
      libConfig.index.searchReady = 0;
      libConfig.index.indexed = 0;
      libConfig.index.total = 0;
      libConfig.index.searchTotal = 0;
      libConfig.index.failed = 0;
      await indexAlbum(albumId, skipFilePath || null);
    } else {
      // album not found (maybe deleted), remove from queue and process next
      libConfig.index.albumQueue.shift();
      processNextAlbum();
    }
  } else {
    if (libConfig.index.status !== 2) {
      libConfig.index.status = 0;
    }
  }
}

// Check if current album is being indexed
const isIndexing = computed(() => {
  return config.main.sidebarIndex === SIDEBAR.ALBUM &&
         libConfig.activePane !== 'collection' &&
         !!libConfig.album.id && libConfig.album.id > 0 && // Valid album
         Number(libConfig.index.albumQueue[0] || 0) === Number(libConfig.album.id) &&
         Number(libConfig.index.status || 0) !== 2;
});

const isAnyIndexing = computed(() =>
  libConfig.index.albumQueue.length > 0 && Number(libConfig.index.status || 0) !== 2
);

const isScanStreamingMode = computed(() =>
  isIndexing.value &&
  config.main.sidebarIndex === SIDEBAR.ALBUM &&
  Boolean(libConfig.album.selected)
);

// When scanning starts, close panels and multi-select which rely on a stable file list.
watch(isScanStreamingMode, (streaming) => {
  if (streaming) {
    config.rightPanel.show = false;
    if (selectMode.value) selectMode.value = false;
  }
  if (groupedModeActive.value || effectiveGroupBy.value > 0) {
    updateContent();
  }
});

const isAlbumPaused = (albumId: number | null | undefined) =>
  (libConfig.index.pausedAlbumIds as any[]).some(id => Number(id) === Number(albumId || 0));
const syncIndexStatus = () => {
  if ((libConfig.index.albumQueue as any[]).length > 0) {
    libConfig.index.status = 1;
  } else if ((libConfig.index.pausedAlbumIds as any[]).length > 0) {
    libConfig.index.status = 2;
  } else {
    libConfig.index.status = 0;
  }
};

const isRecoveryInProgress = ref(false);

const confirmIndexRecoveryContinue = async (shouldSkip = false) => {
  showIndexRecoveryMsgbox.value = false;
  const skipFilePath = shouldSkip ? recoverySkipFilePath.value : null;
  recoverySkipFilePath.value = '';
  await clearIndexRecoveryInfo();  // delete trace file first to prevent re-detection
  isRecoveryInProgress.value = true;
  await processNextAlbum(skipFilePath, true);
  isRecoveryInProgress.value = false;
};

const cancelIndexRecovery = () => {
  showIndexRecoveryMsgbox.value = false;
  libConfig.index.status = 2;
};
const activeScanningAlbumId = computed(() => Number(libConfig.index.albumQueue[0] || 0));
const suppressNextIndexingIdleRefresh = ref(false);
const selectedAlbumIdForStatusBar = computed(() => Number(libConfig.album.id || 0));
const selectedAlbumScanState = computed(() => getAlbumScanState({
  albumId: selectedAlbumIdForStatusBar.value,
  albumQueue: libConfig.index.albumQueue as any[],
  pausedAlbumIds: libConfig.index.pausedAlbumIds as any[],
  status: Number(libConfig.index.status || 0),
}));
const selectedAlbumScanIcon = computed(() => getAlbumScanIcon(selectedAlbumScanState.value));
const selectedAlbumScanAnimating = computed(() => shouldAnimateAlbumScanIcon(selectedAlbumScanState.value));
const isOtherTabScanning = computed(() =>
  config.main.sidebarIndex !== SIDEBAR.ALBUM &&
  (libConfig.index.albumQueue as any[]).length > 0 &&
  Number(libConfig.index.status || 0) !== 2
);
const showBackgroundScanningIcon = computed(() =>
  selectedAlbumScanState.value === 'complete' &&
  (libConfig.index.albumQueue as any[]).length > 0 &&
  Number(libConfig.index.status || 0) !== 2
);

const statusBarScanMode = computed<'none' | 'current' | 'waiting' | 'background' | 'paused'>(() => {
  if (config.main.sidebarIndex === SIDEBAR.ALBUM) {
    if (selectedAlbumScanState.value === 'scanning') return 'current';
    if (selectedAlbumScanState.value === 'queued') return 'waiting';
    if (selectedAlbumScanState.value === 'paused') return 'paused';
    if (showBackgroundScanningIcon.value) return 'background';
    return 'none';
  }
  if (isOtherTabScanning.value) return 'background';
  return 'none';
});

const statusBarShowUpdateIcon = computed(() =>
  selectedAlbumScanIcon.value !== 'none' || statusBarScanMode.value === 'background'
);
const statusBarUpdateIcon = computed<'update' | 'dot'>(() =>
  statusBarScanMode.value === 'background' ? 'update' : selectedAlbumScanIcon.value === 'dot' ? 'dot' : 'update'
);
const statusBarIsUpdateAnimating = computed(() =>
  statusBarScanMode.value === 'background' || selectedAlbumScanAnimating.value
);

const statusBarScanText = computed(() => {
  const discovered = Number(libConfig.index.discovered || 0).toLocaleString();
  const processed = Number(libConfig.index.processed || libConfig.index.indexed || 0).toLocaleString();
  const searchReady = Number(libConfig.index.searchReady || 0).toLocaleString();
  const total = Number(libConfig.index.total || 0).toLocaleString();
  const searchTotal = Number(libConfig.index.searchTotal || 0).toLocaleString();
  const phase = String(libConfig.index.phase || 'discovering');

  if (statusBarScanMode.value === 'waiting') {
    return localeMsg.value.search.index.wait_index || 'Wait for scan...';
  }
  if (statusBarScanMode.value === 'paused') {
    return localeMsg.value.search.index.paused || 'Scan paused';
  }
  if (statusBarScanMode.value !== 'current') return '';

  if (phase === 'preparing_previews') {
    return (localeMsg.value.search.index.preparing_previews || 'Generating previews... {count} / {total}')
      .replace('{count}', processed)
      .replace('{total}', total);
  }
  if (phase === 'preparing_search') {
    return (localeMsg.value.search.index.preparing_search || 'Preparing search... {count} / {total}')
      .replace('{count}', searchReady)
      .replace('{total}', searchTotal);
  }
  if (phase === 'complete') {
    if (Number(libConfig.index.failed || 0) > 0) {
      return (localeMsg.value.search.index.complete_with_issues || 'Scan complete with {count} issues')
        .replace('{count}', Number(libConfig.index.failed || 0).toLocaleString());
    }
    return localeMsg.value.search.index.complete || 'Scan complete';
  }

  return (localeMsg.value.search.index.discovering || 'Scanning library... {count} / {total}')
    .replace('{count}', discovered)
    .replace('{total}', total);
});

const topProgressPercent = computed(() => {
  const phase = String(libConfig.index.phase || 'discovering');
  const total = Number(libConfig.index.total || 0);
  const discovered = Number(libConfig.index.discovered || 0);
  const processed = Number(libConfig.index.processed || 0);
  const searchReady = Number(libConfig.index.searchReady || 0);
  const searchTotal = Number(libConfig.index.searchTotal || 0);
  const ratio = (current: number, max: number) => max > 0
    ? Math.min(1, Math.max(0, current / max))
    : 0;

  if (phase === 'preparing_previews') {
    return 46 + Math.round(ratio(processed, total) * 44);
  }
  if (phase === 'preparing_search') {
    return 91 + Math.round(ratio(searchReady, searchTotal) * 8);
  }
  return Math.max(1, Math.round(ratio(discovered, total) * 45));
});

const showTopProgressBar = computed(() =>
  Number(libConfig.index.status) === 1 &&
  (libConfig.index.albumQueue as any[]).length > 0 &&
  String(libConfig.index.phase || '') !== 'complete'
);

function buildScanStreamQueryParams() {
  return {
    searchFileType: 0,
    sortType: 9, // internal sort: by id asc (insert/scan order)
    sortOrder: 0,
    searchFileName: "",
    searchAllSubfolders: libConfig.album.folderPath || "",
    searchFolder: "",
    startDate: 0,
    endDate: 0,
    calendarSort: 0,
    folderSort: 0,
    categorySort: 0,
    make: "",
    model: "",
    lensMake: "",
    lensModel: "",
    locationCc: null,
    locationDepth: 0,
    locationAdmin1: "",
    locationName: "",
    isFavorite: false,
    rating: -1,
    tagId: 0,
    personId: 0,
  };
}

async function syncScanStreamingTitle(albumId: number) {
  const album = await getAlbum(albumId);
  if (
    isScanStreamingMode.value &&
    Number(libConfig.album.id) === Number(albumId) &&
    album
  ) {
    contentTitle.value = album.name;
  }
}

function enterScanStreamingMode(albumId: number) {
  // Scan order is a new query snapshot: pages from the previous sort or album
  // must not hydrate its placeholders or enqueue thumbnails after this reset.
  currentContentRequestId++;
  invalidateThumbnailRequests();
  scanStreamAlbumId.value = albumId;
  void syncScanStreamingTitle(albumId);
  clearSelectionForFileListUpdate();
  clearContentRows();
  totalFileCount.value = 0;
  totalFileSize.value = 0;
  selectedItemIndex.value = -1;
  isLoading.value = false;
  hasLoadedInitialResult.value = true;
  contentReady.value = true;
  currentQuerySource.value = 'query';
  currentSmartQueryParams.value = null;
  currentCollectionId.value = null;
  currentSearchFileIds.value = [];
  currentQueryParams.value = buildScanStreamQueryParams();
  timelineData.value = [];
  lastVisibleRange = { start: -1, end: -1 };
  visibleRangeSeqId++;
  markDedupSourceUpdated();
}

async function pullScanStreamingDelta(albumId: number, current: number) {
  if (!isScanStreamingMode.value || Number(libConfig.album.id) !== Number(albumId)) {
    return;
  }

  if (scanStreamAlbumId.value !== albumId) {
    enterScanStreamingMode(albumId);
  }

  const targetCount = Math.max(0, Number(current || 0));
  const offset = fileList.value.length;
  const gap = targetCount - offset;
  if (gap <= 0) return;

  for (let i = 0; i < gap; i++) {
    const idx = offset + i;
    fileList.value.push({
      id: `scan-ph-${albumId}-${idx}`,
      isPlaceholder: true,
      name: '',
      size: 0,
      isSelected: false,
      rotate: 0,
    });
  }

  totalFileCount.value = fileList.value.length;
  const startIndex = lastVisibleRange.start >= 0 ? lastVisibleRange.start : 0;
  const endIndex =
    lastVisibleRange.end > startIndex
      ? lastVisibleRange.end
      : Math.min(fileList.value.length, selectionChunkSize.value);
  queueScanVisiblePrefetch(startIndex, endIndex);
  markDedupSourceUpdated();
}

function queueScanVisiblePrefetch(startIndex: number, endIndex: number) {
  const buffer = 200;
  scanVisiblePrefetchStart.value = startIndex - buffer;
  scanVisiblePrefetchEnd.value = endIndex + buffer;

  if (scanVisiblePrefetchTimer) return;
  scanVisiblePrefetchTimer = setTimeout(() => {
    scanVisiblePrefetchTimer = null;
    fetchDataRange(scanVisiblePrefetchStart.value, scanVisiblePrefetchEnd.value);
  }, 80);
}

async function scheduleScanStreamingPull(albumId: number, current: number) {
  if (scanStreamRequestInFlight.value) {
    scanStreamPullPending.value = true;
    return;
  }

  scanStreamRequestInFlight.value = true;
  try {
    await pullScanStreamingDelta(albumId, current);
  } finally {
    scanStreamRequestInFlight.value = false;
    if (scanStreamPullPending.value) {
      scanStreamPullPending.value = false;
      await scheduleScanStreamingPull(albumId, libConfig.index.discovered);
    }
  }
}

function queueScanStreamingPull(albumId: number, current: number) {
  scanStreamQueuedAlbumId.value = albumId;
  scanStreamQueuedIndexed.value = Math.max(scanStreamQueuedIndexed.value, Number(current || 0));

  if (scanStreamFlushTimer) return;
  scanStreamFlushTimer = setTimeout(async () => {
    scanStreamFlushTimer = null;
    const queuedAlbumId = scanStreamQueuedAlbumId.value;
    const queuedIndexed = scanStreamQueuedIndexed.value;
    scanStreamQueuedAlbumId.value = null;
    scanStreamQueuedIndexed.value = 0;

    if (!queuedAlbumId || queuedIndexed < 0) return;
    await scheduleScanStreamingPull(queuedAlbumId, queuedIndexed);

    const currentAlbumId = Number(libConfig.album.id || 0);
    if (
      isScanStreamingMode.value &&
      currentAlbumId > 0 &&
      Number(libConfig.index.albumQueue[0] || 0) === currentAlbumId &&
      Number(libConfig.index.discovered || 0) > fileList.value.length
    ) {
      queueScanStreamingPull(currentAlbumId, Number(libConfig.index.discovered || 0));
    }
  }, 300);
}

function restoreScrollAfterRefresh() {
  const scrollTop = pendingRestoreScrollTop.value;
  if (scrollTop === null) return;
  nextTick(() => {
    if (gridViewRef.value) {
      gridViewRef.value.scrollToPosition(scrollTop);
    }
    pendingRestoreScrollTop.value = null;
  });
}

watch(isIndexing, (val) => {
  if (!val) {
    if (suppressNextIndexingIdleRefresh.value) {
      suppressNextIndexingIdleRefresh.value = false;
      return;
    }
    updateContent();
  }
});

watch(
  () => [config.main.sidebarIndex, libConfig.activePane, libConfig.album.id, isAnyIndexing.value],
  () => {
    if (!isScanStreamingMode.value) {
      scanStreamAlbumId.value = null;
      scanStreamPullPending.value = false;
      scanStreamQueuedAlbumId.value = null;
      scanStreamQueuedIndexed.value = 0;
      if (scanStreamFlushTimer) {
        clearTimeout(scanStreamFlushTimer);
        scanStreamFlushTimer = null;
      }
      if (scanVisiblePrefetchTimer) {
        clearTimeout(scanVisiblePrefetchTimer);
        scanVisiblePrefetchTimer = null;
      }
    }
  }
);

watch(
  () => [config.main.sidebarIndex, libConfig.activePane, libConfig.album.id, activeScanningAlbumId.value],
  ([sidebarIndex, activePane, albumId, activeId]) => {
    const targetAlbumId = Number(activeId || 0);
    if (
      sidebarIndex === SIDEBAR.ALBUM &&
      activePane !== 'collection' &&
      Number(albumId || 0) > 0 &&
      Number(albumId || 0) === targetAlbumId &&
      targetAlbumId > 0
    ) {
      // Re-entering album tab should immediately sync placeholder length
      // to current indexed count, instead of waiting for next progress tick.
      if (scanStreamAlbumId.value !== targetAlbumId) {
        enterScanStreamingMode(targetAlbumId);
      }
      queueScanStreamingPull(targetAlbumId, Number(libConfig.index.discovered || 0));
    }
  }
);

watch(
  () => [libConfig.index.discovered, libConfig.album.id, config.main.sidebarIndex, libConfig.activePane, libConfig.album.selected],
  ([discovered, albumId, sidebarIndex, activePane, selected]) => {
    if (
      sidebarIndex === SIDEBAR.ALBUM &&
      activePane !== 'collection' &&
      Number(albumId) > 0 &&
      Number(libConfig.index.albumQueue[0] || 0) === Number(albumId) &&
      Number(discovered || 0) >= 0
    ) {
      queueScanStreamingPull(Number(albumId), Number(discovered || 0));
    }
  },
  { immediate: true }
);

// Cancel indexing for current album
async function cancelIndexing() {
  const albumId = libConfig.album.id;
  const index = normalizedAlbumQueue.value.findIndex(id => id === Number(albumId || 0));
  if (index === -1) return;

  showIndexRecoveryMsgbox.value = false;

  if (index === 0) {
      libConfig.index.albumQueue.shift();
      await cancelIndexingApi(albumId);
      if (!isAlbumPaused(albumId)) {
        (libConfig.index.pausedAlbumIds as any[]).push(Number(albumId || 0));
      }
      if (libConfig.index.albumQueue.length > 0) {
        syncIndexStatus();
        setTimeout(() => {
          processNextAlbum();
        }, 1000);
      } else {
        syncIndexStatus();
      }
  } else {
    libConfig.index.albumQueue.splice(index, 1);
    if (!isAlbumPaused(albumId)) {
      (libConfig.index.pausedAlbumIds as any[]).push(Number(albumId || 0));
    }
    syncIndexStatus();
  }
}

onMounted( async() => {
  const appConfig = await getAppConfig();
  if (!hasRestoredInitialSelection) {
    pendingInitialSelectedIndex = Number(appConfig?.last_selected_item_index ?? -1);
    pendingInitialScrollTop = Number(appConfig?.last_scroll_top ?? 0);
  }

  window.addEventListener('wheel', endScrollGuard, { passive: true });
  window.addEventListener('pointerdown', endScrollGuard, true);
  window.addEventListener('keydown', endScrollGuard, true);
  window.addEventListener('keydown', handleLocalKeyDown);
  window.addEventListener('keydown', handlePreviewSpaceKeyDown, true);
  window.addEventListener(PREVIEW_WINDOW_FOCUS_RESTORED, restoreOpenPreviewFocus);
  window.addEventListener('keyup', handleLocalKeyUp);
  unlistenAlbumAccessChanged = await listen('album-accessibility-changed', (event: any) => {
    if (event.payload?.libraryId !== libConfig._libraryId || event.payload?.selectionChanged) return;
    if (config.main.sidebarIndex === SIDEBAR.ALBUM && Number(libConfig.album.id) > 0
      && Number(event.payload?.albumId || libConfig.album.id) !== Number(libConfig.album.id)) return;
    pendingInitialSelectedIndex = selectedItemIndex.value;
    hasRestoredInitialSelection = false;
    pendingRestoreScrollTop.value = gridViewRef.value?.getScrollTop() ?? null;
    updateContent(true);
  });
  unlistenKeydown = await listen('global-keydown', handleKeyDown);

  unlistenLibraryTotalRefreshed = await listen('library-total-refreshed', (event: any) => {
    if (event?.payload?.source === 'content') return;
    if (isScanStreamingMode.value) return;
    if (config.main.sidebarIndex === SIDEBAR.ALBUM) {
      pendingInitialSelectedIndex = selectedItemIndex.value;
      hasRestoredInitialSelection = false;
      updateContent(true);
    }
  });
  unlistenImportFilesAdded = await listen('import-files-added', (event: any) => {
    void handleImportFilesAdded(event);
  });
  unlistenImportFilesToFolder = await listen('import-files-to-folder', (event: any) => {
    const albumId = Number(event.payload?.albumId || 0);
    const folderPath = String(event.payload?.folderPath || '');
    if (albumId > 0 && folderPath) void importFilesToFolder({ albumId, folderPath });
  });
  unlistenPasteClipboard = await listen('paste-clipboard-to-folder', (event: any) => {
    const albumId = Number(event.payload?.albumId || 0);
    const folderPath = String(event.payload?.folderPath || '');
    if (albumId > 0 && folderPath) {
      void pasteClipboardImage({ albumId, folderPath });
    }
  });

  // Drag-drop file import. Tauri native drag/drop is disabled so internal
  // HTML5 drag interactions (e.g. sortable lists) keep their drop events.
  domDragEnter = (e: DragEvent) => {
    if (isReturningNativeFileDrag(e)) {
      e.preventDefault();
      clearDropOverlay();
      return;
    }
    if (isInternalReorderActive()) {
      clearDropOverlay();
      return;
    }
    if (!hasExternalDragIntent(e)) return;
    updateExternalDrag(e);
    if (externalDragKind.value !== 'files') {
      clearDropOverlay();
      return;
    }
    e.preventDefault();
    if (acceptDrops.value) {
      dragOverCount.value++;
      isDragOver.value = true;
    }
  };
  domDragLeave = (e: DragEvent) => {
    if (isReturningNativeFileDrag(e)) {
      e.preventDefault();
      clearDropOverlay();
      return;
    }
    if (isInternalReorderActive()) {
      clearDropOverlay();
      return;
    }
    if (!hasExternalDragIntent(e)) return;
    e.preventDefault();
    dragOverCount.value = Math.max(0, dragOverCount.value - 1);
    if (dragOverCount.value === 0) isDragOver.value = false;
  };
  domDragOver = (e: DragEvent) => {
    if (isReturningNativeFileDrag(e)) {
      e.preventDefault();
      clearDropOverlay();
      return;
    }
    if (isInternalReorderActive()) {
      clearDropOverlay();
      return;
    }
    if (!hasExternalDragIntent(e)) return;
    updateExternalDrag(e);
    if (externalDragKind.value !== 'files') {
      clearDropOverlay();
      return;
    }
    if (acceptDrops.value) isDragOver.value = true;
    e.preventDefault();
  };
  domDrop = async (e: DragEvent) => {
    finishExternalDrag();
    if (isReturningNativeFileDrag(e)) {
      e.preventDefault();
      clearDropOverlay();
      return;
    }
    if (isInternalReorderActive() || isContentInternalDrag.value) {
      clearDropOverlay();
      clearContentInternalDrag();
      return;
    }
    if (!hasExternalDomDrop(e)) {
      clearDropOverlay();
      return;
    }
    e.preventDefault();
    clearDropOverlay();
    updateExternalDrag(e);
    if (externalDragKind.value === 'folders' || externalDragKind.value === 'mixed') return;
    if (!acceptDrops.value) {
      showDropWarning.value = true;
      return;
    }
    const dt = e.dataTransfer;
    if (!dt) return;
    const droppedFiles = Array.from(dt.files);
    const droppedUris = getExternalDropUris(dt);
    const nativeDragPayloadPromise = isMac
      ? getDragPayload() as Promise<{ filePaths?: string[]; url?: string | null }>
      : Promise.resolve(null);
    const destination = await resolveCurrentAlbumImportDestination();
    if (!destination) return;
    const nativeDragPayload = await nativeDragPayloadPromise;
    const { albumId, folderId, folderPath } = destination;

    let imported = await importDroppedFiles([
      ...getExternalFileDropPaths(droppedUris),
      ...(nativeDragPayload?.filePaths || []),
    ], folderId, folderPath);
    if (imported > 0) {
      await refreshImportedFiles(albumId, folderPath);
      toast.success(t('msgbox.drop_import.success', { count: imported }));
      return;
    }

    if (droppedFiles.length > 0) {
      const MAX_FILE_SIZE = 200 * 1024 * 1024; // 200 MB
      const extRE = /\.(\w+)$/i;
      imported = 0;
      for (const file of droppedFiles) {
        if (!extRE.test(file.name) || file.size <= 0 || file.size > MAX_FILE_SIZE) continue;
        try {
          const buf = await file.arrayBuffer();
          if (buf.byteLength === 0) continue;
          const bytes = Array.from(new Uint8Array(buf));
          const result = await importFileBytes(bytes, file.name, folderId, folderPath);
          if (result) imported++;
        } catch (err) {
          console.error('Failed to import file via bytes:', file.name, err);
        }
      }
      if (imported > 0) {
        await refreshImportedFiles(albumId, folderPath);
        toast.success(t('msgbox.drop_import.success', { count: imported }));
        return;
      }
      // Fall through to URL handling — some browsers provide both
      // file-like items and text/uri-list.
    }

    const urls = [
      ...getExternalHttpDropUrls(droppedUris),
      ...(nativeDragPayload?.url ? [nativeDragPayload.url] : []),
    ];
    if (urls.length > 0) {
      void handleDropUrls([...new Set(urls)], destination);
      return;
    }
    toast.warning(t('msgbox.drop_import.no_files'));
  };
  domDragEnd = () => { clearDropOverlay(); resetExternalDrag(); };
  document.addEventListener('dragenter', domDragEnter);
  document.addEventListener('dragleave', domDragLeave);
  document.addEventListener('dragover', domDragOver);
  document.addEventListener('dragend', domDragEnd);
  document.addEventListener('drop', domDrop);

  unlistenWatchChanged = await listen('watch-folder-changed', async (event: any) => {
    const p = event.payload || {};
    if (p.libraryId && p.libraryId !== libConfig._libraryId) return;
    if (Number(p.albumId) !== Number(libConfig.album.id)) return;
    if (!libConfig.album.selected && !samePath(p.folderPath, libConfig.album.folderPath)) return;
    if (Number(libConfig.index.albumQueue[0] || 0) === Number(p.albumId)) return; // a scan is running anyway
    // Apply the change to the loaded list in place (keeps scroll and the selected photo);
    // fall back to a reload that restores the selection if that is not possible.
    const addedIds: number[] = (p.addedIds || []).map(Number);
    const removedIds: number[] = (p.removedIds || []).map(Number);
    let applied = !groupedModeActive.value && !isMapView.value && !isLoading.value;
    // The awaits below can outlive an album switch; never touch a list of another view.
    const watchRequestId = currentContentRequestId;
    const watchAlbumKey = [libConfig._libraryId, libConfig.album.id, libConfig.album.folderPath, libConfig.album.selected].join('|');
    const watchStale = () => watchRequestId !== currentContentRequestId
      || watchAlbumKey !== [libConfig._libraryId, libConfig.album.id, libConfig.album.folderPath, libConfig.album.selected].join('|');
    if (applied && removedIds.length) applied = removeDeletedRows(new Set(removedIds));
    if (applied) {
      // overwritten files: refresh their row (size, dimensions, date) and thumbnail in place
      for (const id of ((p.changedIds || []) as any[]).map(Number)) {
        const at = fileList.value.findIndex((f: any) => Number(f?.id) === id);
        if (at < 0) continue;
        const info: any = await getFileInfo(id);
        if (watchStale()) return;
        if (!info) continue;
        const previous = fileList.value[at];
        if (!previous || Number(previous.id) !== id) continue;
        // a new version of the file: the viewer must not reuse its cached preview
        uiStore.updateFileVersion(previous.file_path);
        clearPreviewPreloadCache(previous.file_path);
        if (isImageViewerWindowOpen.value) void tauriEmit('message-from-content', { message: 'reload-file', fileId: id });
        const nextFile = { ...previous, ...info, isSelected: previous.isSelected, rotate: info.rotate || 0, thumbnail: undefined };
        totalFileSize.value += getMediaItemSize(nextFile) - getMediaItemSize(previous);
        fileList.value.splice(at, 1, nextFile);
        await nextTick();
        void updateThumbForFile(fileList.value[at]);
      }
      for (const id of addedIds) {
        if (fileList.value.some((f: any) => Number(f?.id) === id)) continue;
        const info: any = await getFileInfo(id);
        if (watchStale()) return;
        if (!info) { applied = false; break; }
        const position = await getCurrentQueryFilePosition(id);
        if (watchStale()) return;
        if (position === null || position < 0) continue; // not part of this view (filters)
        const nextFile = { ...info, isSelected: false, rotate: info.rotate || 0 };
        const at = Math.min(position, fileList.value.length);
        fileList.value.splice(at, 0, nextFile);
        totalFileCount.value += 1;
        totalFileSize.value += getMediaItemSize(nextFile);
        if (selectedItemIndex.value >= at) selectedItemIndex.value += 1;
        await nextTick();
        if (fileList.value[at]) void updateThumbForFile(fileList.value[at]);
      }
    }
    if (!applied) {
      const keepFileId = Number(fileList.value[selectedItemIndex.value]?.id || 0);
      const oldIndex = selectedItemIndex.value;
      if (gridViewRef.value) pendingRestoreScrollTop.value = gridViewRef.value.getScrollTop();
      await updateContent(true);
      if (keepFileId > 0) {
        const idx = fileList.value.findIndex((f: any) => Number(f?.id || 0) === keepFileId);
        selectedItemIndex.value = idx >= 0 ? idx : Math.max(0, Math.min(oldIndex, fileList.value.length - 1));
      }
    }
    refreshLibraryTotalCount();
  });
  // A photo got an upscaled result (Upscale studio, Image Viewer): the upscaled filter and grouping come from a flag that
  // is refreshed only when the list is read, so a view that depends on it is read again when the number changed.
  // Disk tab: the complete metadata of files that were listed with their basic data.
  unlistenBrowseMetadata = await listen('browse-metadata-ready', async (event: any) => {
    const { file_ids, library_id } = event.payload || {};
    if (library_id !== libConfig._libraryId || !Array.isArray(file_ids)) return;
    const readyIds = new Set(file_ids.map(Number));
    const ids = fileList.value.filter((file: any) => isRealFileItem(file) && readyIds.has(Number(file.id))).map((file: any) => Number(file.id));
    if (ids.length === 0) return;
    const refreshed = new Map((await getFilesByIds(ids) || []).map((file: any) => [Number(file.id), file]));
    if (library_id !== libConfig._libraryId) return;
    for (const file of fileList.value) {
      const updated: any = refreshed.get(Number(file?.id));
      if (updated) Object.assign(file, updated, { rotate: file.rotate, isSelected: file.isSelected });
    }
    if (refreshed.has(Number(fileList.value[selectedItemIndex.value]?.id || 0))) fileInfoRevision.value++;
  });
  unlistenUpscaleLevel = await listen('upscale-level-changed', () => {
    if (upscaleRefreshTimer) clearTimeout(upscaleRefreshTimer);
    upscaleRefreshTimer = setTimeout(() => { void refreshForUpscaledChange(); }, 800);
  });
  unlistenInfoReady = await listen('info-window-ready', () => { void pushInfoWindowFile(); });
  unlistenViewerClosed = await listen('image-viewer-closed', async () => {
    // photos rated in the viewer that no longer fit the rating filter leave the list now
    isImageViewerWindowOpen.value = false;
    void dropRatingMismatches();
    if (upscaleRefreshPending) void refreshForUpscaledChange();
    if (!config.settings.activateMainOnViewerClose) return;
    const mainWin = getCurrentWebviewWindow();
    try {
      if (await mainWin.isMinimized()) await mainWin.unminimize();
      await mainWin.show();
      await mainWin.setFocus();
    } catch (e) { console.warn('activate main window failed', e); }
  });
  unlistenImageViewer = await listen('message-from-image-viewer', async (event) => {
    const { message } = event.payload as any;
    switch (message) {
      case 'request-file-at-index':
        const requestIndex = (event.payload as any).index;
        const requestedPane = String((event.payload as any).pane || 'left');
        const pane = ['left', 'right', 'bottomLeft', 'bottomRight'].includes(requestedPane)
          ? requestedPane
          : 'left';
        const session = imageViewerSession.value;
        const requestLabel = String((event.payload as any).windowLabel || 'imageviewer');
        const requestBinding = session.mode === 'normal' ? viewerBindings.get(requestLabel) : undefined;
        if (requestBinding && requestBinding.key !== currentListKey()) {
          // The main window shows another list now: the viewer goes on with the one it was opened from.
          await answerDetachedRequest(requestLabel, requestBinding, Number(requestIndex), pane);
          break;
        }
        if (session.mode === 'normal') {
          if (!isRealFileItem(fileList.value[requestIndex])) {
            ensureGroupedFileAtIndex(requestIndex);
          }
          if (!isRealFileItem(fileList.value[requestIndex])) {
            if (groupedModeActive.value) {
              // The viewer asks for a photo number, the grouped list is loaded by rows (group headers count too):
              // after a deletion the list is reloaded and the photo to show may not be loaded yet.
              const rowIndex = getGroupedRowIndexForFileIndex(requestIndex);
              const from = rowIndex >= 0 ? rowIndex : requestIndex;
              await fetchGroupedRowsRange(from, from + 3);
              ensureGroupedFileAtIndex(requestIndex);
              // the chunk may already be on its way (the reload after the deletion): wait for it for a moment
              for (let attempt = 0; attempt < 12 && !isRealFileItem(fileList.value[requestIndex]); attempt++) {
                await new Promise(resolve => setTimeout(resolve, 150));
                if (!ensureGroupedFileAtIndex(requestIndex)) await fetchGroupedRowsRange(from, from + 3);
                ensureGroupedFileAtIndex(requestIndex);
              }
            } else {
              await fetchDataRange(requestIndex, requestIndex + 2);
            }
          }
          // Reflect the viewer's navigation in the main-window selection so the
          // grid highlight/scroll follows the image being viewed.
          if (pane === 'left' && selectedItemIndex.value !== requestIndex) {
            suppressImageViewerSync = true;
            selectedItemIndex.value = requestIndex;
            void nextTick(() => { suppressImageViewerSync = false; });
          }
        }
        const viewerFiles = session.mode === 'compare' ? session.files : fileList.value;
        const file = viewerFiles[requestIndex];
        if (isRealFileItem(file)) {
           const replyLabel = String((event.payload as any).windowLabel || 'imageviewer');
           const imageWindow = await WebviewWindow.getByLabel(replyLabel.startsWith('imageviewer') ? replyLabel : 'imageviewer');
           if (imageWindow) {
             if (pane === 'left' && session.mode === 'normal') noteViewerShows(imageWindow.label, file.id, requestIndex);
             imageWindow.emit('update-img', {
               targetLabel: imageWindow.label,
               fileId: file.id,
               fileIndex: requestIndex,
               fileCount: viewerFiles.length,
               nextFilePath: (() => {
                 const next = viewerFiles[requestIndex + 1];
                 return next && !next.isPlaceholder && next.file_type === 1 ? next.file_path : '';
               })(),
               neighborFilePaths: getNeighborImagePaths(requestIndex, viewerFiles),
               pane,
             });
           }
        }
        break;
      case 'delete-file': {
        // Delete requested (and already confirmed) in the Image Viewer window.
        const deleteId = Number((event.payload as any).fileId);
        const deleteIndex = fileList.value.findIndex(item => isRealFileItem(item) && Number(item.id) === deleteId);
        if (deleteIndex < 0) {
          // the photo of a viewer that was left with its list: it is not in the list of the main window
          for (const binding of viewerBindings.values()) {
            if (binding.lastId !== deleteId || binding.key === currentListKey()) continue;
            const row = binding.items.get(deleteId) ?? (await getFilesByIds([deleteId]))?.[0];
            if (isRealFileItem(row)) {
              void openFileDeletion((event.payload as any).permanently ? 'permanent' : 'trash', { file: row, confirmed: true });
            }
            break;
          }
          break;
        }
        // The photo shown in the viewer is the focused one of the main window too: whatever the grid had selected,
        // the reloaded list continues from the place of the deleted photo.
        viewerDeleteFileId = deleteId;
        if (selectedItemIndex.value !== deleteIndex) {
          suppressImageViewerSync = true;
          selectedItemIndex.value = deleteIndex;
          void nextTick(() => { suppressImageViewerSync = false; });
        }
        void openFileDeletion((event.payload as any).permanently ? 'permanent' : 'trash',
          { file: fileList.value[deleteIndex], confirmed: true });
        break;
      }
      case 'update-file-meta':
        const targetFileId = Number((event.payload as any).fileId);
        const changes = (event.payload as any).changes || {};
        if (targetFileId > 0) {
          const file = fileList.value.find(file => Number(file?.id) === targetFileId);
          if (file) {
            const previousAspectRatio = getAspectRatio(file);
            const previousRating = Number(file.rating || 0);
            Object.assign(file, changes);
            if (!Object.is(previousAspectRatio, getAspectRatio(file))) refreshFileGeometryLayout();
            if (changes.rating !== undefined) void noteRatingChanges([{ id: targetFileId, previous: previousRating }]);
          }
          if (changes.culling_flag !== undefined || changes.cullingFlag !== undefined) {
            void tauriEmit('culling-status-updated', { fileIds: [targetFileId], cullingFlag: changes.culling_flag ?? changes.cullingFlag });
          }
        }
        break;
      default:
        break;
    }
  });

  unlistenMontage = await listen('message-from-montage', async (event: any) => {
    const { type, filePath } = event.payload as any;
    if (type !== 'success') return;
    try {
      await (await WebviewWindow.getByLabel('montage'))?.destroy();
    } catch (error) {
      console.error('Failed to destroy Montage window from parent:', error);
    }
    // ponytail: saved elsewhere, the file is not indexed now; it appears when its folder is scanned
    if (normalizePathForCompare(getFolderPath(filePath)) === normalizePathForCompare(montageSourceFolder)) {
      await onFileSaved(true, { saveAsNew: true, filePath, saveAsContext: montageSaveAsContext });
    } else {
      toast.success(localeMsg.value.tooltip.save_image.save_as_success || localeMsg.value.tooltip.save_image.success);
    }
  });

  unlistenImageEditor = await listen('message-from-image-editor', async (event: any) => {
    const { type, saveAsNew, filePath, sourceFileId } = event.payload as any;
    const sourceId = Number(sourceFileId || 0);
    if (type === 'success') {
      const saveAsContext = sourceId > 0 ? imageEditorSaveAsContexts.get(sourceId) || null : null;
      if (sourceId > 0) imageEditorSaveAsContexts.delete(sourceId);
      try {
        const editorWindow = await WebviewWindow.getByLabel('imageeditor');
        if (editorWindow) {
          try {
            await editorWindow.destroy();
          } catch (error) {
            console.error('Failed to destroy ImageEditor window from parent:', error);
          }
        }

        if (!saveAsNew && filePath) {
          uiStore.updateFileVersion(filePath);
        }
        await onFileSaved(true, { saveAsNew, filePath, saveAsContext });
      } catch (error) {
        console.error('Failed handling ImageEditor save success:', error);
      }
    } else if (type === 'failed') {
      if (sourceId > 0) imageEditorSaveAsContexts.delete(sourceId);
      await onFileSaved(false);
    }
  });

  // Indexing listeners
  unlistenIndexProgress = await listenIndexProgress(async (event: any) => {
    const { album_id, phase, current, discovered, processed, search_ready, total, search_total, current_size, failed } = event.payload;
    if (libConfig.index.albumQueue.length > 0 && libConfig.index.albumQueue[0] === album_id) {
        libConfig.index.phase = String(phase || libConfig.index.phase || 'discovering');
        libConfig.index.discovered = Number(discovered || 0);
        libConfig.index.processed = Number(processed || current || 0);
        libConfig.index.searchReady = Number(search_ready || 0);
        libConfig.index.indexed = Number(processed || current || 0);
        libConfig.index.total = Number(total || 0);
        libConfig.index.searchTotal = Number(search_total || 0);
        libConfig.index.failed = Number(failed || 0);
        if (
          config.main.sidebarIndex === SIDEBAR.ALBUM &&
          Number(libConfig.album.id || 0) === Number(album_id || 0)
        ) {
          totalFileSize.value = Number(current_size || 0);
        }
    }
  });

  unlistenIndexFinished = await listenIndexFinished(async (event: any) => {
    if (event.payload.library_id && event.payload.library_id !== libConfig._libraryId) return;
    const metadataFailed = Number(event.payload.metadata_failed || 0);
    if (metadataFailed > 0) toast.warning(t('msgbox.file_refresh.metadata_failed', { count: metadataFailed.toLocaleString() }));
    const { album_id, phase, indexed, processed, search_ready, total, search_total, failed } = event.payload;
    // notify album list to update cover
    await tauriEmit('album-cover-changed', { albumId: album_id, fileId: null });
    const shouldRefreshCurrentView =
      config.main.sidebarIndex === SIDEBAR.ALBUM &&
      Number(libConfig.album.id) > 0 &&
      Number(libConfig.album.id) === Number(album_id);

    if (libConfig.index.albumQueue.length > 0 && libConfig.index.albumQueue[0] === album_id) {
      libConfig.index.phase = String(phase || 'complete');
      libConfig.index.discovered = Number(total || 0);
      libConfig.index.processed = Number(processed || indexed || 0);
      libConfig.index.searchReady = Number(search_ready || 0);
      libConfig.index.indexed = Number(processed || indexed || 0);
      libConfig.index.total = Number(total || 0);
      libConfig.index.searchTotal = Number(search_total || 0);
      libConfig.index.failed = Number(failed || 0);
      libConfig.index.albumQueue.shift();
      if (libConfig.index.albumQueue.length > 0) {
        processNextAlbum();
      } else {
        syncIndexStatus();
      }
    }

    if (shouldRefreshCurrentView) {
      scanStreamAlbumId.value = null;
      scanStreamPullPending.value = false;
      scanStreamQueuedAlbumId.value = null;
      scanStreamQueuedIndexed.value = 0;
      if (scanStreamFlushTimer) {
        clearTimeout(scanStreamFlushTimer);
        scanStreamFlushTimer = null;
      }
      if (scanVisiblePrefetchTimer) {
        clearTimeout(scanVisiblePrefetchTimer);
        scanVisiblePrefetchTimer = null;
      }
      if (gridViewRef.value) {
        pendingRestoreScrollTop.value = gridViewRef.value.getScrollTop();
      }
      // Avoid duplicated refresh: this explicit refresh replaces the
      // watch(isIndexing) idle refresh for this finish cycle.
      suppressNextIndexingIdleRefresh.value = true;
      // Keep the selected photo (a rescan only adds/removes files); fall back to the first one.
      const keepFileId = Number(fileList.value[selectedItemIndex.value]?.id || 0);
      if (keepFileId <= 0) selectedItemIndex.value = 0;
      setTimeout(async () => {
        await updateContent(true);
        if (keepFileId > 0) {
          const idx = fileList.value.findIndex((f: any) => Number(f?.id || 0) === keepFileId);
          selectedItemIndex.value = idx >= 0 ? idx : 0;
        }
      }, 200);
    }

    refreshLibraryTotalCount();
  });

  unlistenThumbnailReady = await listen('thumbnail_ready', async (event: any) => {
    const { file_ids, invalidate = true, library_id, metadata_changed = true } = event.payload || {};
    const eventLibrary = libConfig._libraryId;
    if (library_id && library_id !== eventLibrary) return;
    if (!Array.isArray(file_ids) || file_ids.length === 0) return;

    const readyIds = new Set(
      file_ids.map((id: any) => Number(id)).filter((id: number) => Number.isFinite(id) && id > 0)
    );
    if (readyIds.size === 0) return;
    // A companion edit changes the grouped RAW display even though its own
    // modified_at timestamp and logical selection ID remain unchanged.
    for (const file of fileList.value) {
      if (file.media_subtype === 'raw_jpeg_pair' && readyIds.has(Number(file.live_photo_video_id))) {
        readyIds.add(Number(file.id));
      }
    }

    // A normal scan emits this event when the thumbnail first becomes ready.
    // The streaming list is already fetching that image, so clearing it here
    // would turn a successful first paint into a second, visible load. Only
    // invalidation events represent an existing thumbnail being replaced.
    if (!invalidate) {
      if (fileList.value.length === 0) return;
      const missingFiles = fileList.value.filter(
        (file: any) => file && !file.isPlaceholder && (!file.thumbnail || file.rawThumbnailStale) && readyIds.has(Number(file.id || 0))
      );
      if (missingFiles.length > 0) getFileListThumb(missingFiles);
      return;
    }

    // The backend has just replaced these thumbnails after detecting a changed
    // file. Drop their data-URL entries even when this view is empty, so a
    // later list render cannot reuse an outdated image from memory.
    for (const fileId of readyIds) {
      clearCachedThumbnailDataUrl(fileId, config.settings.thumbnailSize);
    }
    if (fileList.value.length === 0) return;

    const loadedFiles = fileList.value.filter(
      (file: any) => file && !file.isPlaceholder && readyIds.has(Number(file.id || 0))
    );
    if (loadedFiles.length === 0) return;

    if (metadata_changed) {
      // Pick up the new modified_at value before rebuilding URLs; it is the
      // persistent cache version for this file's contents.
      let sizeDelta = 0;
      await Promise.all(loadedFiles.map(async (file: any) => {
        const refreshed = await getFileInfo(Number(file.id));
        if (refreshed && eventLibrary === libConfig._libraryId && fileList.value.includes(file)) {
          sizeDelta += getMediaItemSize(refreshed) - getMediaItemSize(file);
          Object.assign(file, refreshed);
        }
      }));

      if (eventLibrary !== libConfig._libraryId) return;
      refreshFileGeometryLayout();
      totalFileSize.value += sizeDelta;
      fileInfoRevision.value++;
    }
    if (eventLibrary !== libConfig._libraryId) return;
    // Keep the current thumbnail until its replacement is ready.
    for (const file of loadedFiles) {
      file.rawThumbnailStale = true;
    }

    // Match Refresh file info: changing filePath makes Image.vue reload the
    // currently displayed file after its on-disk contents have changed.
    const activeFile = fileList.value[selectedItemIndex.value];
    if (metadata_changed && activeFile && readyIds.has(Number(activeFile.id || 0)) && activeFile.file_path) {
      const activePath = activeFile.file_path;
      activeFile.file_path = '';
      await nextTick();
      activeFile.file_path = activePath;
    }

    getFileListThumb(loadedFiles, { bustCache: true });
  });

  // listen for external refresh requests (e.g. from folder context menu)
  unlistenRefreshContent = await listen<{ libraryId: string; albumId: number; folderPath: string; treeChanged: boolean }>('refresh-content', ({ payload }) => {
    if (payload?.folderPath) {
      if (payload.libraryId !== libConfig._libraryId) return;
      const affectedPaths = payload.treeChanged
        ? [payload.folderPath, ...getCountedFolderPaths().filter(path => isWithinRootPath(path, payload.folderPath))]
        : [payload.folderPath];
      void refreshFolderSidebarCounts(affectedPaths);
      void refreshAffectedAlbums([payload.albumId]);
      void refreshLibraryTotalCount();
      if (config.main.sidebarIndex !== SIDEBAR.ALBUM || libConfig.activePane === 'collection'
        || tempViewMode.value !== 'none') return;
      const { id, selected, folderPath } = libConfig.album;
      if (id === 0 || (id === payload.albumId && (selected
        || normalizePathForCompare(folderPath || '') === normalizePathForCompare(payload.folderPath)
        || (folderPath && config.settings.showSubfolderFiles && isWithinRootPath(payload.folderPath, folderPath))
        || (folderPath && payload.treeChanged && isWithinRootPath(folderPath, payload.folderPath))))) {
        void updateContent();
      }
      return;
    }
    // A manual folder refresh must bypass the mtime-sync debounce; otherwise
    // revisiting an already selected folder only reloads stale DB rows.
    lastSyncedAlbumFolder = '';
    updateContent();
  });

  unlistenTriggerNextAlbum = await listen('trigger-next-album', () => {
    processNextAlbum();
  });

  unlistenFilesDeleted = await listen('files-deleted', async (event: any) => {
    if (event?.payload?.source === 'content') return;
    const deletedIds = Array.isArray(event?.payload?.fileIds)
      ? event.payload.fileIds.map((id: any) => Number(id)).filter((id: number) => id > 0)
      : [];
    const compareFileCount = removeDeletedFilesFromImageViewerSession(deletedIds);
    if (compareFileCount !== undefined) {
      // Re-broadcast with the comparison count after its session snapshot has
      // been updated. The ImageViewer must never fall back to the full list.
      await tauriEmit('files-deleted', {
        source: 'content',
        fileIds: deletedIds,
        fileCount: fileList.value.length,
        compareFileCount,
      });
    }
    if (deletedIds.length === 0 || fileList.value.length === 0) return;

    if (tempViewMode.value !== 'none') {
      updateContent();
      return;
    }

    const deleteSet = new Set(deletedIds);
    let removedAny = false;
    for (let i = fileList.value.length - 1; i >= 0; i--) {
      if (deleteSet.has(fileList.value[i].id)) {
        fileList.value.splice(i, 1);
        removedAny = true;
      }
    }
    if (!removedAny) return;

    totalFileCount.value = fileList.value.length;
    totalFileSize.value = fileList.value.reduce((total, file) => total + getMediaItemSize(file), 0);
    if (fileList.value.length === 0) {
      selectedItemIndex.value = -1;
    } else {
      selectedItemIndex.value = Math.min(selectedItemIndex.value, fileList.value.length - 1);
      if (selectedItemIndex.value < 0) selectedItemIndex.value = 0;
    }
    await updateSelectedImage(selectedItemIndex.value);
  });

  unlistenAlbumUpdated = await listen('album-updated', (event: any) => {
    const { albumId, name, filtersChanged } = event.payload || {};
    if (filtersChanged) {
      clearFolderFileCounts();
      uiStore.clearCountUpdateRequest();
      libConfig.clearLazySidebarCounts();
      scheduleContentRefresh(() => refreshContentFromSelectionChange());
    }
    const targetId = Number(albumId || 0);
    if (targetId <= 0 || !name) return;
    for (const file of fileList.value) {
      if (Number(file.album_id) === targetId) {
        file.album_name = name;
      }
    }
  });

  if (libConfig.index.albumQueue.length > 0 && libConfig.index.status === 1) {
    processNextAlbum();
  }

  // Face Indexing listeners
  unlistenFaceIndexProgress = await listenFaceIndexProgress((event: any) => {
    if (config.main.sidebarIndex === SIDEBAR.PERSON && fileList.value.length > 0) {
      clearContentRows();
      totalFileCount.value = 0;
      totalFileSize.value = 0;
      scrollPosition.value = 0;
      selectedItemIndex.value = -1;
    }
  });
});

function restoreInitialSelectionIfNeeded() {
  if (hasRestoredInitialSelection || pendingInitialSelectedIndex < 0 || fileList.value.length === 0) {
    return;
  }

  selectedItemIndex.value = Math.min(pendingInitialSelectedIndex, fileList.value.length - 1);
  hasRestoredInitialSelection = true;
  void updateSelectedImage(selectedItemIndex.value);
  const savedTop = pendingInitialScrollTop;
  pendingInitialScrollTop = 0;
  const startKey = currentAlbumStateKey();
  const startSaved = startKey ? readAlbumStates()[startKey] : null;
  const startIndex = selectedItemIndex.value;
  if (startKey && startSaved && typeof startSaved.offset === 'number'
      && Number(startSaved.fileId) === Number(fileList.value[startIndex]?.id || 0)) {
    startScrollAnchor(startKey, startIndex, startSaved.offset);
  } else if (savedTop > 0) {
    scrollGuardTop = savedTop;
    scrollGuardUntil = Date.now() + 10000;
    // Apply after the selection's own scroll-into-view and layout have settled.
    for (const delay of [0, 150, 500]) {
      setTimeout(() => gridViewRef.value?.scrollToPosition(savedTop), delay);
    }
  }
}

onBeforeUnmount(() => {
  window.removeEventListener('wheel', endScrollGuard);
  window.removeEventListener('pointerdown', endScrollGuard, true);
  window.removeEventListener('keydown', endScrollGuard, true);
  if (scanStreamFlushTimer) {
    clearTimeout(scanStreamFlushTimer);
    scanStreamFlushTimer = null;
  }
  if (scanVisiblePrefetchTimer) {
    clearTimeout(scanVisiblePrefetchTimer);
    scanVisiblePrefetchTimer = null;
  }
  if (layoutRefreshTimer) {
    clearTimeout(layoutRefreshTimer);
    layoutRefreshTimer = null;
  }
  unlistenAlbumAccessChanged?.();
  window.removeEventListener('keydown', handleLocalKeyDown);
  window.removeEventListener('keydown', handlePreviewSpaceKeyDown, true);
  window.removeEventListener(PREVIEW_WINDOW_FOCUS_RESTORED, restoreOpenPreviewFocus);
  window.removeEventListener('keyup', handleLocalKeyUp);
  // unlisten
  unlistenImageViewer();
  unlistenViewerClosed?.();
  if (unlistenImageEditor) unlistenImageEditor();
  if (unlistenMontage) unlistenMontage();
  if (unlistenKeydown) unlistenKeydown();
  if (unlistenTriggerNextAlbum) unlistenTriggerNextAlbum();
  if (unlistenIndexProgress) unlistenIndexProgress();
  if (unlistenIndexFinished) unlistenIndexFinished();
  if (unlistenThumbnailReady) unlistenThumbnailReady();
  if (unlistenRefreshContent) unlistenRefreshContent();
  if (unlistenFilesDeleted) unlistenFilesDeleted();
  if (unlistenAlbumUpdated) unlistenAlbumUpdated();
  if (unlistenFaceIndexProgress) unlistenFaceIndexProgress();
  if (unlistenImportFilesToFolder) unlistenImportFilesToFolder();
  if (unlistenPasteClipboard) unlistenPasteClipboard();
  if (domDragEnter) document.removeEventListener('dragenter', domDragEnter);
  if (domDragLeave) document.removeEventListener('dragleave', domDragLeave);
  if (domDragOver) document.removeEventListener('dragover', domDragOver);
  if (domDragEnd) document.removeEventListener('dragend', domDragEnd);
  if (domDrop) document.removeEventListener('drop', domDrop);
  removeDragGhost();
});

let rawGroupingUpdate = Promise.resolve();
let rawGroupingRequest = 0;
watch(() => [config.settings.groupRawJpegPairs, libConfig._libraryId] as const, ([enabled, libraryId]) => {
  const request = ++rawGroupingRequest;
  if (!libraryId) {
    isUpdatingRawGrouping.value = false;
    return;
  }
  isUpdatingRawGrouping.value = true;
  const isCurrent = () => request === rawGroupingRequest && libraryId === libConfig._libraryId;
  rawGroupingUpdate = rawGroupingUpdate.then(async () => {
    try {
      if (!isCurrent()) return;
      await reconcileRawJpegPairs(libraryId, Boolean(enabled));
      if (!isCurrent()) return;
      await updateContent(true, false);
      if (isCurrent()) await refreshLibraryTotalCount();
    } catch (error) {
      if (isCurrent()) {
        console.error('Failed to update RAW grouping:', error);
        toast.error(t('info_panel.selection_load_failed'));
      }
    } finally {
      if (request === rawGroupingRequest) isUpdatingRawGrouping.value = false;
    }
  });
}, { flush: 'sync' });

/// watch appearance
watch(
  () => [config.settings.rawPreviewSource, config.settings.rawPairDisplaySource, config.settings.groupRawJpegPairs],
  () => {
    invalidateRawThumbnailPolicy();
    for (const file of fileList.value) {
      if (Number(file.file_type) === 3) {
        clearCachedThumbnailDataUrl(file.id, config.settings.thumbnailSize);
        file.rawThumbnailStale = true;
      }
    }
    const start = Math.max(0, lastVisibleRange.start);
    void fetchMissingVisibleThumbnails(start, Math.max(start + 40, lastVisibleRange.end));
  },
);

/// watch language
watch(() => config.settings.language, (newLanguage) => {
    locale.value = newLanguage; // update locale based on config.settings.language
    updateContent();
});

// Load tags when info panel is opened
watch(() => isInfoPanelOpen.value, async (newShow) => {
  const index = selectedItemIndex.value;
  if (newShow && index >= 0 && index < fileList.value.length) {
    const file = fileList.value[index];
    if (isRealFileItem(file) && file.has_tags && !file.tags) {
      // Load tags if has_tags is true but tags not yet loaded
      const tags = await getTagsForFile(file.id);
      if (fileList.value[index] === file) {
        file.tags = tags;
      }
    }
  }
});

watch(() => libConfig.index.status, (newStatus) => {
  if (newStatus === 1 && libConfig.index.albumQueue.length > 0 && !isRecoveryInProgress.value) {
    processNextAlbum();
  }
});

watch(() => libConfig.index.albumQueue.length, (newLength) => {
   if (newLength > 0 && libConfig.index.status === 0) {
       libConfig.index.status = 1; 
   }
});

watch(
  () => [config.settings.showSubfolderFiles, libConfig._libraryId],
  () => {
    clearFolderFileCounts();
  },
);

watch(() => libConfig._libraryId, () => {
  uiStore.clearCountUpdateRequest();
});

/// watch for file list changes
watch(
  () => JSON.stringify({
    libraryId: libConfig._libraryId,
    sidebar: config.main.sidebarIndex,
    pane: libConfig.activePane,
    collectionId: libConfig.collection.selectedId,
    libraryItem: libConfig.library.item,
    smartId: libConfig.library.smartId,
    searchText: libConfig.search.searchText,
    rating: libConfig.rating.item,
    culling: libConfig.culling.item,
    album: [libConfig.album.id, libConfig.album.folderId, libConfig.album.folderPath, libConfig.album.selected],
    smartAlbum: [libConfig.smartAlbum.type, libConfig.smartAlbum.id],
    personId: libConfig.person.id,
    calendar: [config.calendar.view, libConfig.calendar.year, libConfig.calendar.month, libConfig.calendar.date],
    tagId: libConfig.tag.id,
    location: [libConfig.location.cc, libConfig.location.admin1, libConfig.location.name],
    camera: [config.camera.isCamera, libConfig.camera.make, libConfig.camera.model, (libConfig.camera as any).lensMake, (libConfig.camera as any).lensModel],
  }),
  (nextView, previousView) => {
    if (previousView !== undefined && nextView !== previousView) {
      pendingScopeSelectionChange = true;
      pendingFocusedFileId = null;
      pendingTagRemovalAnchor = null;
      pendingSelectionRestore = null;
      pendingInitialSelectedIndex = -1;
      hasRestoredInitialSelection = true;
      clearSelectionForFileListUpdate();
      selectedItemIndex.value = 0;
      albumStateSaveKey = null;
      pendingAlbumRestore = null;
      const albumKey = currentAlbumStateKey();
      const saved = albumKey ? readAlbumStates()[albumKey] : null;
      if (albumKey && saved && Number(saved.fileId) > 0) {
        const restore = { key: albumKey, scrollTop: Number(saved.scrollTop) || 0, offset: typeof saved.offset === 'number' ? saved.offset : undefined };
        if (historyFocusRequest && Date.now() <= historyFocusRequest.expires) {
          // A requested file takes over; the remembered one is used only if the file is not in the list.
          historyFocusRequest.fallback = { fileId: Number(saved.fileId), restore };
        } else {
          pendingFocusedFileId = Number(saved.fileId);
          pendingAlbumRestore = restore;
        }
      }
    }
  },
);

let contentRefreshToken = 0;
// Filter, sort and grouping are remembered separately for each sidebar tab (Library, Albums, ...).
// config.search always holds the values of the active tab; the other tabs wait in config.search.perTab.
// A sync watcher swaps them before any content refresh reads the new tab's settings.
// State of the toolbar "find file" box (see openNameFilter); declared early because the content watcher reads it.
const nameFilterOpen = ref(false);
const nameFilterInput = ref('');
const appliedNameFilter = ref('');
const nameFilterInputRef = ref<HTMLInputElement | null>(null);
let nameFilterTimer: ReturnType<typeof setTimeout> | null = null;

const SEARCH_TAB_DEFAULTS = { fileType: 5, // images + RAW, no video
   formats: [] as string[], sizeMin: 0, sizeMax: 0, mpMin: 0, mpMax: 0, favoritesOnly: false, upscaled: -1, sortType: 0, sortOrder: 0, groupBy: 0 };
watch(
  () => config.main.sidebarIndex,
  (next, previous) => {
    if (next === previous || previous === undefined) return;
    const search = config.search as any;
    const perTab = { ...(search.perTab || {}) };
    perTab[String(previous)] = {
      fileType: search.fileType,
      formats: [...(search.formats || [])],
      sizeMin: search.sizeMin, sizeMax: search.sizeMax, mpMin: search.mpMin, mpMax: search.mpMax,
      favoritesOnly: search.favoritesOnly,
      upscaled: search.upscaled,
      sortType: search.sortType,
      sortOrder: search.sortOrder,
      groupBy: search.groupBy,
    };
    const saved = perTab[String(next)] || SEARCH_TAB_DEFAULTS;
    delete perTab[String(next)];
    search.perTab = perTab;
    search.fileType = SEARCH_TAB_DEFAULTS.fileType; // the file type is fixed (images), see main.js
    search.formats = [...(saved.formats || [])];
    search.sizeMin = saved.sizeMin ?? 0;
    search.sizeMax = saved.sizeMax ?? 0;
    search.mpMin = saved.mpMin ?? 0;
    search.mpMax = saved.mpMax ?? 0;
    search.favoritesOnly = saved.favoritesOnly ?? SEARCH_TAB_DEFAULTS.favoritesOnly;
    search.upscaled = saved.upscaled ?? SEARCH_TAB_DEFAULTS.upscaled;
    search.sortType = saved.sortType ?? SEARCH_TAB_DEFAULTS.sortType;
    search.sortOrder = saved.sortOrder ?? SEARCH_TAB_DEFAULTS.sortOrder;
    search.groupBy = saved.groupBy ?? SEARCH_TAB_DEFAULTS.groupBy;
    applyFolderView(true);
  },
  { flush: 'sync' },
);

// Sort order, grouping and the filters are remembered for every folder of the Albums tab and every Library item
// (two switches in Settings: sortPerFolder, filterPerFolder). A folder that has no memory of its own starts with the
// base (the values that were in use when this memory was first used); a change made in a folder is remembered for
// that folder only, and a folder set back to the base is forgotten again. The Disk tab and the other views keep one
// value per tab (see above). A sync watcher applies the values before the content refresh reads them.
const FOLDER_VIEWS_MAX = 400;
const FOLDER_VIEW_SORT_FIELDS = ['sortType', 'sortOrder', 'groupBy'];
const FOLDER_VIEW_FILTER_FIELDS = ['formats', 'sizeMin', 'sizeMax', 'mpMin', 'mpMax', 'favoritesOnly', 'upscaled'];
const FOLDER_VIEW_FIELDS = [...FOLDER_VIEW_SORT_FIELDS, ...FOLDER_VIEW_FILTER_FIELDS];
let folderViewKey: string | null = null;   // folder whose values config.search holds now
let folderViewApplying = false;
let folderViewSidebar = config.main.sidebarIndex;
function folderViewContext(): string | null {
  if (config.main.sidebarIndex === SIDEBAR.DISK || (config.main.sidebarIndex === SIDEBAR.ALBUM && config.main.diskTreeActive)) return null;
  return currentAlbumStateKey();
}
function folderViewActiveFields(): string[] {
  const grid = config.settings.grid as any;
  return [
    ...(grid.sortPerFolder === false ? [] : FOLDER_VIEW_SORT_FIELDS),
    ...(grid.filterPerFolder === false ? [] : FOLDER_VIEW_FILTER_FIELDS),
  ];
}
const cloneViewValue = (value: any) => Array.isArray(value) ? [...value] : value;
// The base gets the fields it does not know yet from the values in use (a switch turned on later).
function ensureFolderViewBase(search: any) {
  const base = { ...(search.folderViewBase || {}) };
  let changed = !search.folderViewBase;
  for (const field of FOLDER_VIEW_FIELDS) {
    if (base[field] === undefined) { base[field] = cloneViewValue(search[field] ?? SEARCH_TAB_DEFAULTS[field as keyof typeof SEARCH_TAB_DEFAULTS]); changed = true; }
  }
  if (changed) search.folderViewBase = base;
  return search.folderViewBase;
}
function applyFolderView(tabSwitched: boolean) {
  const search = config.search as any;
  const key = folderViewContext();
  folderViewSidebar = config.main.sidebarIndex;
  if (key === folderViewKey) return;
  const wasFolder = folderViewKey !== null;
  folderViewKey = key;
  // Out of a folder into a view without memory of its own (same tab): back to the base; a tab switch has set the values already.
  if (!key && (tabSwitched || !wasFolder)) return;
  const base = ensureFolderViewBase(search);
  const own = key ? search.folderViews?.[key] : null;
  folderViewApplying = true;
  for (const field of folderViewActiveFields()) {
    search[field] = cloneViewValue(own && own[field] !== undefined ? own[field] : base[field]);
  }
  folderViewApplying = false;
}
watch(
  () => [config.main.sidebarIndex, folderViewContext()],
  () => {
    if (config.main.sidebarIndex !== folderViewSidebar) return;   // a tab switch: the watcher above does it
    applyFolderView(false);
  },
  { flush: 'sync', immediate: true },
);
watch(
  () => FOLDER_VIEW_FIELDS.map((field) => JSON.stringify((config.search as any)[field] ?? null)).join('|'),
  () => {
    if (folderViewApplying) return;
    const key = folderViewContext();
    if (!key || key !== folderViewKey) return;
    const search = config.search as any;
    const base = ensureFolderViewBase(search);
    const all: Record<string, any> = { ...(search.folderViews || {}) };
    // The fields of a switched-off group keep what the folder had; the others take the values in use.
    const view: Record<string, any> = {};
    const active = folderViewActiveFields();
    for (const field of FOLDER_VIEW_FIELDS) {
      view[field] = cloneViewValue(active.includes(field) ? search[field] : (all[key]?.[field] ?? base[field]));
    }
    delete all[key];   // re-inserted last = most recently used
    if (FOLDER_VIEW_FIELDS.some((field) => JSON.stringify(view[field]) !== JSON.stringify(base[field]))) all[key] = view;
    const keys = Object.keys(all);
    for (const old of keys.slice(0, Math.max(0, keys.length - FOLDER_VIEWS_MAX))) delete all[old];
    search.folderViews = all;
  },
  { flush: 'sync' },
);

// Positions of config.search.sortType / sortOrder in the array watched below.
const CONTENT_WATCH_SORT_TYPE_INDEX = 18;
const CONTENT_WATCH_SORT_ORDER_INDEX = 19;

watch(
  () => [
    config.main.sidebarIndex,      // toolbar index
    libConfig.activePane,          // main content or collection tray
    libConfig.collection.selectedId, // collection
    (libConfig.library as any).item, // library
    libConfig.library.smartId,
    libConfig.album.id, libConfig.album.folderId, libConfig.album.folderPath, libConfig.album.selected, // album
    libConfig.smartAlbum.type, libConfig.smartAlbum.id,
    // Count and cover updates are query outputs, not refresh triggers.
    JSON.stringify((libConfig.smartAlbums || []).map(({ count, coverFileId, ...rest }: any) => rest)), // smart album
    libConfig.search.searchText,
    libConfig.rating.item, // rating
    libConfig.culling.item, // culling
    config.search.fileType, config.search.favoritesOnly, currentRatingFilter(), config.search.sortType, config.search.sortOrder, // search and sort
    config.settings.showSubfolderFiles,                                            // album folder view
    config.settings.folderSort, config.settings.calendarSort, config.settings.locationSort, config.settings.cameraSort, config.search.groupBy, // group sorting and filtering (tag/person sorts only affect their sidebars, not content grouping)
    libConfig.person.id,                                                              // person
    config.calendar.view, libConfig.calendar.year, libConfig.calendar.month, libConfig.calendar.date, // calendar
    libConfig.tag.id, libConfig.tag.activateTick, // tag
    libConfig.location.cc, libConfig.location.admin1, libConfig.location.name,                               // location
    libConfig.camera.make, libConfig.camera.model,                                    // camera 
    config.camera.isCamera, (libConfig.camera as any).lensMake, (libConfig.camera as any).lensModel, // lens
    // format, size and resolution filters (keep last: the indexes above are referenced)
    `${(config.search.formats || []).join(',')}|${config.search.sizeMin}-${config.search.sizeMax}|${config.search.mpMin}-${config.search.mpMax}|${config.search.upscaled ?? -1}`,
    appliedNameFilter.value, // find file text
  ], 
  (values, previousValues) => {
    // Replacing smartAlbums creates a new outer array even if these values match.
    if (previousValues && values.every((value, index) => value === previousValues[index])) return;
    contentQueryRefreshPending = true;
    const refreshToken = ++contentRefreshToken;
    // Only the sort type/order changed: reorder the loaded list in place.
    const changedIndexes = previousValues
      ? values.map((value, index) => (value !== previousValues[index] ? index : -1)).filter(index => index >= 0)
      : [];
    const sortOnlyChange = changedIndexes.length > 0
      && values[CONTENT_WATCH_SORT_TYPE_INDEX] === config.search.sortType
      && changedIndexes.every(index => index === CONTENT_WATCH_SORT_TYPE_INDEX || index === CONTENT_WATCH_SORT_ORDER_INDEX);
    // Clear active adjustments when the file list changes to avoid unnecessary confirmation dialogs
    uiStore.clearActiveAdjustments();

    // Entering the temporary person result updates person.id so face overlays
    // can identify the matched person. Ignore only that internal sync; later
    // query-context changes exit this temporary view like similar-image search.
    if (tempViewMode.value === 'person' && suppressPersonContextRefresh) {
      contentQueryRefreshPending = false;
      return;
    }

    // A changed query context invalidates other temporary result lists. Return
    // to the normal view instead of refreshing or retaining the temporary list.
    if (tempViewMode.value !== 'none') {
      updateContent();
      return;
    }
    
    scheduleContentRefresh(() => {
      // Double check in case tempViewMode changed during setTimeout
      if (tempViewMode.value !== 'none') {
        contentQueryRefreshPending = false;
        return;
      }

      if (sortOnlyChange) {
        void reorderLoadedListInPlace(true).then(done => {
          if (refreshToken !== contentRefreshToken) return; // a newer change took over
          if (done) contentQueryRefreshPending = false;
          else refreshContentFromSelectionChange();
        });
        return;
      }

      refreshContentFromSelectionChange();
    });
  }, 
  { immediate: true }
);

watch(
  () => uiStore.countUpdateTick,
  async () => {
    const request = uiStore.countUpdateRequest;
    if (
      !request
      || contentQueryRefreshPending
      || !contentReady.value
      || !contentCountIsAuthoritative.value
      || tempViewMode.value !== 'none'
    ) return;

    const requestId = ++sidebarCountRequestId;
    try {
      const result = await getSidebarQueryCountAndSum();
      if (requestId !== sidebarCountRequestId || uiStore.countUpdateRequest !== request) return;
      if (result) {
        commitRequestedSidebarCount(Number(result[0] || 0), request);
      } else {
        uiStore.clearCountUpdateRequest();
      }
    } catch (error) {
      console.error('Failed to refresh sidebar count:', error);
      if (requestId === sidebarCountRequestId && uiStore.countUpdateRequest === request) {
        uiStore.clearCountUpdateRequest();
      }
    }
  },
);

watch(
  () => Number(libConfig.album.activateTick || 0),
  () => {
    if (!showQuickView.value) return;
    showQuickView.value = false;
    stopSlideShow();
  }
);

// watch for selected item (not in select mode)
// Set while applying an index change that originated from the image viewer, so
// the push below does not echo the same index back to the viewer.
let suppressImageViewerSync = false;
watch(() => selectedItemIndex.value, (newIndex, oldIndex) => {
  if(oldIndex >= 0 && oldIndex !== newIndex && fileList.value[oldIndex]?.rotate >= 360) {
    fileList.value[oldIndex].rotate %= 360;
  }
  void setLastSelectedItemIndex(Number(newIndex ?? -1));
  saveAlbumStateSoon();
  updateSelectedImage(newIndex);
  // Keep an open image viewer in sync with the main-window selection.
  if (!suppressImageViewerSync) {
    void syncSelectionToImageViewer(newIndex);
  }
});

// watch for show preview or layout change
watch(() => config.settings.grid.style, () => {
  updateSelectedImage(selectedItemIndex.value);
  stopSlideShow();
});

watch(
  () => Boolean(isFilmstripView.value),
  (isFilmstrip) => {
    if (!isFilmstrip) stopSlideShow();
    // Filmstrip uses flat file order; grid needs the grouped query rows again.
    // Reload both directions so placeholders and the focused file use the
    // correct ordering, including when switching during an in-flight load.
    if (
      effectiveGroupBy.value > GROUP.NONE &&
      !isScanStreamingMode.value &&
      tempViewMode.value === 'none' &&
      currentQuerySource.value !== 'search'
    ) {
      refreshContentFromSelectionChange();
      return;
    }
    resetGroupingState();
    void nextTick(() => gridViewRef.value?.refreshLayout?.());
  },
);

function disablePreviewModes() {
  showQuickView.value = false;
  stopSlideShow();
}

watch(gridSize, (newSize, oldSize) => {
  if (newSize === oldSize) return;
  if (showQuickView.value || isSlideShow.value) {
    disablePreviewModes();
  }
});

function toggleFilmstripView() {
  showQuickView.value = false;
  // Filmstrip is a select-only view: clicking it when already active is a no-op.
  if (isFilmstripView.value) return;
  config.settings.grid.viewMode = 'filmstrip';
  filmStripZoomFit.value = true;
}

function toggleMapView() {
  if (showQuickView.value) {
    closeQuickPreview();
    return;
  }
  if (tempViewMode.value === 'map') {
    exitTempViewMode();
    return;
  }
  // Map is a select-only view: clicking it when already active is a no-op.
  if (isMapView.value) return;
  if (selectMode.value) handleSelectMode(false);
  config.settings.grid.viewMode = 'map';
}

function openMapClusterTempView(payload: { fileIds?: number[]; minLat: number; maxLat: number; minLon: number; maxLon: number; count: number; view: { lat: number; lon: number; zoom: number } }) {
  const selectionRequestId = ++mapSelectionRequestId;
  checkUnsavedChanges(async () => {
    if (payload.fileIds?.length) {
      const index = await resolveFileIndexForDedup(payload.fileIds[0]);
      if (selectionRequestId !== mapSelectionRequestId || !isMapContentVisible.value) return;
      if (index >= 0) selectedItemIndex.value = index;
    }
    enterMapClusterTempView(payload);
  });
}

function enterMapClusterTempView(payload: { fileIds?: number[]; minLat: number; maxLat: number; minLon: number; maxLon: number; count: number; view: { lat: number; lon: number; zoom: number } }) {
  if (tempViewMode.value === 'none') backupState.value = createViewBackup();
  mapTempViewState.value = payload.view;
  invalidateThumbnailRequests();
  tempViewMode.value = 'map';
  showQuickView.value = false;
  contentTitle.value = t('map.photos_in_view', { count: payload.count.toLocaleString() });
  const requestId = ++currentContentRequestId;
  showLoadingContent(requestId);
  scrollPosition.value = 0;
  selectedItemIndex.value = 0;
  const gpsParams = {
    ...currentQueryParams.value,
    gpsMinLat: payload.minLat,
    gpsMaxLat: payload.maxLat,
    gpsMinLon: payload.minLon,
    gpsMaxLon: payload.maxLon,
  };

  if (payload.fileIds) {
    void getMapSearchClusterFileList(payload.fileIds, gpsParams, requestId, true);
    return;
  }

  if (currentQuerySource.value === 'search') {
    void getMapSearchClusterFileList(currentSearchFileIds.value, gpsParams, requestId);
    return;
  }

  if (currentQuerySource.value === 'smart' && currentSmartQueryParams.value) {
    void getFileList(gpsParams, requestId, {
      source: 'smart',
      smartParams: {
        ...currentSmartQueryParams.value,
        gpsMinLat: payload.minLat,
        gpsMaxLat: payload.maxLat,
        gpsMinLon: payload.minLon,
        gpsMaxLon: payload.maxLon,
      },
    });
    return;
  }

  void getFileList(gpsParams, requestId, currentQuerySource.value === 'collection'
    ? { source: 'collection', collectionId: currentCollectionId.value }
    : null);
}

let mapPreviewRequestId = 0;
let mapSelectionRequestId = 0;
async function selectMapFile(fileId: number) {
  const requestId = ++mapSelectionRequestId;
  const index = await resolveFileIndexForDedup(fileId);
  if (requestId !== mapSelectionRequestId || index < 0) return;
  // Map selections are independent of the grid viewport used by thumbnail scheduling.
  void getFileListThumb([fileList.value[index]], { viewportBound: false });
  handleItemClicked(index);
}

async function openMapPreviewFile(fileId: number) {
  const requestId = ++mapPreviewRequestId;
  const index = await resolveFileIndexForDedup(fileId);
  if (requestId !== mapPreviewRequestId || index < 0) return;
  void getFileListThumb([fileList.value[index]], { viewportBound: false });
  handleItemDblClicked(index);
}

function cycleGridStyle() {
  showQuickView.value = false;
  // When grid layout isn't the active view (map or filmstrip), just switch to
  // grid layout; only cycle the style when grid layout is already active.
  if (config.settings.grid.viewMode !== 'grid') {
    config.settings.grid.viewMode = 'grid';
    return;
  }
  // Cycle between card and justified.
  config.settings.grid.style = config.settings.grid.style === 0 ? 2 : 0;
  void tauriEmit('settings-gridStyle-changed', config.settings.grid.style);
}

// Track pending requests to avoid duplicates
const pendingRequests = new Set();

// Sidebar totals describe the category, independently of the browser media filter.
const getSidebarQueryCountAndSum = () => {
  if (currentQuerySource.value === 'smart' && currentSmartQueryParams.value) {
    return getSmartQueryCountAndSum({ ...currentSmartQueryParams.value, fileType: 0 });
  }
  if (currentQuerySource.value === 'search') {
    return getSearchSidebarCountAndSum();
  }
  const params = { ...currentQueryParams.value, searchFileType: 0 };
  if (currentQuerySource.value === 'collection' && currentCollectionId.value) {
    return getCollectionCountAndSum(currentCollectionId.value, params);
  }
  return getQueryCountAndSum(params);
};

async function getSearchSidebarCountAndSum() {
  const textParams = { ...currentQueryParams.value, searchFileType: 0 };
  const imageParams = { ...currentImageSearchParams.value, fileType: 0 };
  const visualDisabled = imageSearchLanguageUnsupported.value;
  const [textResult, visualResult] = await Promise.all([
    getQueryFiles(textParams, 0, 0),
    visualDisabled ? Promise.resolve([]) : searchSimilarImages(imageParams),
  ]);
  // A failed query must not overwrite the previous authoritative history count.
  if (!Array.isArray(textResult) || !Array.isArray(visualResult)) return null;
  const files = new Map<number, any>();
  for (const file of textResult) files.set(Number(file.id), file);
  for (const file of visualResult) {
    if (passesAlbumFilters(file)) files.set(Number(file.id), file);
  }
  return [files.size, [...files.values()].reduce((sum, file) => sum + getMediaItemSize(file), 0)];
}

async function refreshRequestedSidebarCount() {
  const request = uiStore.countUpdateRequest;
  if (!request) return;
  const requestId = ++sidebarCountRequestId;
  const contentRequestId = currentContentRequestId;
  try {
    const result = await getSidebarQueryCountAndSum();
    if (requestId !== sidebarCountRequestId || contentRequestId !== currentContentRequestId) return;
    if (result) commitRequestedSidebarCount(Number(result[0] || 0), request);
  } catch (error) {
    console.error('Failed to refresh sidebar count:', error);
  }
}

const getCurrentQueryCountAndSum = () => {
  if (currentQuerySource.value === 'search') {
    return Promise.resolve([
      currentSearchFileIds.value.length,
      fileList.value.reduce((total, file) => total + getMediaItemSize(file), 0),
    ]);
  }
  if (currentQuerySource.value === 'collection' && currentCollectionId.value) {
    return getCollectionCountAndSum(currentCollectionId.value, currentQueryParams.value);
  }
  if (currentQuerySource.value === 'smart' && currentSmartQueryParams.value) {
    return getSmartQueryCountAndSum(currentSmartQueryParams.value);
  }
  return getQueryCountAndSum(currentQueryParams.value);
};

const getCurrentQueryTimeLine = () => {
  if (currentQuerySource.value === 'collection' || currentQuerySource.value === 'search') {
    return Promise.resolve([]);
  }
  if (currentQuerySource.value === 'smart' && currentSmartQueryParams.value) {
    return getSmartQueryTimeLine(currentSmartQueryParams.value);
  }
  return getQueryTimeLine(currentQueryParams.value);
};

const getCurrentQueryFiles = (offset: number, limit: number) => {
  if (currentQuerySource.value === 'search') {
    return Promise.resolve(fileList.value.slice(offset, offset + limit));
  }
  if (currentQuerySource.value === 'collection' && currentCollectionId.value) {
    return getCollectionFiles(currentCollectionId.value, currentQueryParams.value, offset, limit);
  }
  if (currentQuerySource.value === 'smart' && currentSmartQueryParams.value) {
    return getSmartQueryFiles(currentSmartQueryParams.value, offset, limit);
  }
  return getQueryFiles(currentQueryParams.value, offset, limit);
};

const getCurrentGroupedQueryRows = (offset: number, limit: number) => {
  if (currentQuerySource.value === 'collection' && currentCollectionId.value) {
    return getCollectionGroupedQueryRows(currentCollectionId.value, getGroupingQueryParams(), offset, limit);
  }
  if (currentQuerySource.value === 'smart' && currentSmartQueryParams.value) {
    return getSmartGroupedQueryRows(getGroupingQueryParams(), offset, limit);
  }
  return getGroupedQueryRows(getGroupingQueryParams(), offset, limit);
};

const getCurrentQueryFileIds = () => {
  if (currentQuerySource.value === 'search') {
    return Promise.resolve([...currentSearchFileIds.value]);
  }
  if (currentQuerySource.value === 'collection' && currentCollectionId.value) {
    return getCollectionQueryFileIds(currentCollectionId.value, getGroupingQueryParams());
  }
  if (currentQuerySource.value === 'smart' && currentSmartQueryParams.value) {
    return getSmartQueryFileIds(getGroupingQueryParams());
  }
  return getQueryFileIds(getGroupingQueryParams());
};

async function refreshDedupSmartFileIds(requestId: number, params: any) {
  try {
    const fileIds = await getSmartQueryFileIds(params);
    if (requestId !== currentContentRequestId || currentQuerySource.value !== 'smart') return;
    dedupSmartFileIds.value = (Array.isArray(fileIds) ? fileIds : [])
      .map((id: any) => Number(id))
      .filter((id: number) => Number.isFinite(id) && id > 0);
  } catch (error) {
    console.error('refreshDedupSmartFileIds error:', error);
    if (requestId === currentContentRequestId && currentQuerySource.value === 'smart') {
      dedupSmartFileIds.value = [];
    }
  }
}

const getCurrentQueryFilePosition = async (fileId: number) => {
  if (currentQuerySource.value === 'search') {
    return currentSearchFileIds.value.findIndex(id => Number(id) === Number(fileId));
  }
  if (currentQuerySource.value === 'collection' && currentCollectionId.value) {
    const ids = await getCollectionQueryFileIds(currentCollectionId.value, currentQueryParams.value);
    return Array.isArray(ids) ? ids.findIndex((id: number) => Number(id) === Number(fileId)) : null;
  }
  if (currentQuerySource.value === 'smart' && currentSmartQueryParams.value) {
    return getSmartQueryFilePosition(currentSmartQueryParams.value, fileId);
  }
  return getQueryFilePosition(currentQueryParams.value, fileId);
};

async function fetchDataRange(start: number, end: number, reverse = false) {
  if (groupedModeActive.value) {
    return fetchGroupedRowsRange(start, end, reverse);
  }

  const requestId = currentContentRequestId;

  // Clamp range
  start = Math.max(0, start);
  end = Math.min(totalFileCount.value, end);
  
  if (start >= end || requestId !== currentContentRequestId) return;

  // Fetch in chunks
  // Keep normal browsing requests close to the actual viewport size. Large
  // fixed chunks make the initial "all files" view decode metadata and fetch
  // thumbnails for many items that are not yet visible.
  const chunkSize = Math.max(
    1,
    Math.min(selectionChunkSize.value, Math.max(32, visibleItemCount.value)),
  );
  const startChunk = Math.floor(start / chunkSize);
  const endChunk = Math.floor((end - 1) / chunkSize);
  const chunkPromises: Promise<void>[] = [];

  const chunkStartIdx = reverse ? endChunk : startChunk;
  const chunkEndIdx = reverse ? startChunk : endChunk;
  for (let i = chunkStartIdx; reverse ? i >= chunkEndIdx : i <= chunkEndIdx; reverse ? i-- : i++) {
    const chunkStart = i * chunkSize;
    const chunkEnd = Math.min(totalFileCount.value, chunkStart + chunkSize);
    
    // Check if this chunk still contains any placeholders.
    let chunkNeedsLoad = false;
    for (let idx = chunkStart; idx < chunkEnd; idx++) {
      if (isPendingFileItem(fileList.value[idx])) {
        chunkNeedsLoad = true;
        break;
      }
    }

    if (chunkNeedsLoad) {
      const key = `${requestId}:${chunkStart}-${chunkSize}`;
      if (pendingRequests.has(key)) {
        continue;
      }
      
      pendingRequests.add(key);
      
      const promise = getCurrentQueryFiles(chunkStart, chunkSize)
        .then(async (newFiles) => {
          if (requestId !== currentContentRequestId) return;
          if (newFiles) {
            // Update fileList and collect reactive references
            const filesToFetch = [];
            for (let j = 0; j < newFiles.length; j++) {
              if (requestId !== currentContentRequestId) return;
              if (chunkStart + j >= fileList.value.length) continue;

              if (!rowBelongsToCurrentView(newFiles[j])) continue;
              const existingItem = fileList.value[chunkStart + j];
              // Avoid replacing already-loaded items; this prevents thumbnail flicker.
              if (existingItem && !existingItem.isPlaceholder) {
                continue;
              }

              // Preserve client-side state when upgrading placeholder -> real item.
              const fileId = Number(newFiles[j]?.id || 0);
              const isSelected = Boolean(existingItem?.isSelected) || (fileId > 0 && selectedFileIds.has(fileId));
              const rotate = existingItem ? (existingItem.rotate || 0) : 0;
              const thumbnail = existingItem?.thumbnail;

              fileList.value[chunkStart + j] = {
                ...newFiles[j],
                isSelected,
                rotate: rotate || newFiles[j].rotate || 0,
                thumbnail,
              };
              if (isSelected && fileId > 0 && !selectedFileIds.has(fileId)) {
                selectedFileIds.add(fileId);
                applySelectionDelta(fileList.value[chunkStart + j], 1);
              }

              // In scan streaming mode, total size starts at 0 and should grow
              // as placeholders are upgraded to real files.
              if (isScanStreamingMode.value) {
                totalFileSize.value += getMediaItemSize(newFiles[j]);
              }
              filesToFetch.push(fileList.value[chunkStart + j]);

              // Update ImageViewer if the selected file is loaded
              if (chunkStart + j === selectedItemIndex.value) {
                if (selectedItemIndex.value === 0) {
                  openImageViewer(selectedItemIndex.value, false, true);
                } else {
                  openImageViewer(selectedItemIndex.value, false);
                }
                updateSelectedImage(selectedItemIndex.value);
              }
            }
            // Trigger layout update as soon as metadata is available
            scheduleLayoutRefresh();
            // Fetch thumbnails for these files; await so the phase completes only when images are ready
            if (filesToFetch.length > 0) {
              if (reverse) filesToFetch.reverse();
              await getFileListThumb(filesToFetch);
            }
          }
        })
        .catch(err => {
            console.error(`Error fetching chunk ${key}:`, err);
        })
        .finally(() => {
          pendingRequests.delete(key);
        });

      chunkPromises.push(promise);
    } else {
        // console.log(`Chunk already loaded or invalid: ${chunkStart}`);
    }
  }

  if (chunkPromises.length > 0) {
    await Promise.all(chunkPromises);
  }
}

async function fetchGroupedRowsRange(start: number, end: number, reverse = false) {
  const requestId = currentContentRequestId;

  start = Math.max(0, start);
  end = Math.min(totalRowCount.value, end);
  if (start >= end || requestId !== currentContentRequestId) return;

  const chunkSize = selectionChunkSize.value;
  const startChunk = Math.floor(start / chunkSize);
  const endChunk = Math.floor((end - 1) / chunkSize);
  const chunkPromises: Promise<void>[] = [];

  const chunkStartIdx = reverse ? endChunk : startChunk;
  const chunkEndIdx = reverse ? startChunk : endChunk;
  for (let i = chunkStartIdx; reverse ? i >= chunkEndIdx : i <= chunkEndIdx; reverse ? i-- : i++) {
    const chunkStart = i * chunkSize;
    const chunkEnd = Math.min(totalRowCount.value, chunkStart + chunkSize);
    let chunkNeedsLoad = false;
    for (let idx = chunkStart; idx < chunkEnd; idx++) {
      if (groupedRows.value[idx]?.isPlaceholder) {
        chunkNeedsLoad = true;
        break;
      }
    }
    if (!chunkNeedsLoad) continue;

    const key = `${requestId}:grouped:${chunkStart}-${chunkSize}`;
    if (pendingRequests.has(key)) continue;
    pendingRequests.add(key);

    const promise = getCurrentGroupedQueryRows(chunkStart, chunkEnd - chunkStart)
      .then(async (result) => {
        if (requestId !== currentContentRequestId) return;
        const normalized = normalizeGroupedRowsResult(result);
        const filesToFetch = applyGroupedRows(normalized.rows, chunkStart);

        scheduleLayoutRefresh();
        if (filesToFetch.length > 0) {
          if (reverse) filesToFetch.reverse();
          await getFileListThumb(filesToFetch);
        }
      })
      .catch(err => {
        console.error(`Error fetching grouped chunk ${key}:`, err);
      })
      .finally(() => {
        pendingRequests.delete(key);
      });

    chunkPromises.push(promise);
  }

  if (chunkPromises.length > 0) {
    await Promise.all(chunkPromises);
  }
}

function normalizeGridRow(row: any, rowIndex: number) {
  if (!row) {
    return {
      id: `grouped-missing-${rowIndex}`,
      isPlaceholder: true,
    };
  }
  if (row?.type === 'group') {
    const groupId = String(row.group_id ?? row.groupId ?? row.id ?? `group-${rowIndex}`);
    return {
      ...row,
      type: 'group',
      id: row.row_id ?? row.rowId ?? `group-row-${groupId}`,
      group_id: groupId,
      label: formatGroupLabel(row.label ?? ''),
      count: Number(row.count || 0),
    };
  }

  const file = row?.file ?? row;
  const fileIndex = Number(row?.file_index ?? row?.fileIndex ?? rowIndex);
  const groupId = row?.group_id ?? row?.groupId;
  return {
    ...row,
    type: 'item',
    id: row?.row_id ?? row?.rowId ?? `item-row-${file?.id ?? rowIndex}`,
    group_id: groupId ? String(groupId) : '',
    file_index: fileIndex,
    file,
  };
}

function applyGroupedRows(rows: any[], rowOffset: number) {
  const filesToFetch: any[] = [];
  for (let j = 0; j < rows.length; j++) {
    const rowIndex = rowOffset + j;
    if (rowIndex >= groupedRows.value.length) continue;
    const row = normalizeGridRow(rows[j], rowIndex);

    if (isGroupRow(row)) {
      groupedRows.value[rowIndex] = row;
      const groupId = String(row.group_id || '');
      if (groupId) {
        groupMetaMap.set(groupId, {
          count: Number(row.count || 0),
          size: Number(row.size || 0),
        });
        if (groupSelectedCountMap.value[groupId] === undefined) {
          updateGroupSelectedCount(groupId, 0);
        }
        if (groupSelectedSizeMap.value[groupId] === undefined) {
          updateGroupSelectedSize(groupId, 0);
        }
      }
      continue;
    }

    if (isItemRow(row)) {
      const fileIndex = Number(row.file_index);
      const file = row.file;
      if (!Number.isFinite(fileIndex) || fileIndex < 0 || fileIndex >= fileList.value.length || !file) {
        groupedRows.value[rowIndex] = row;
        continue;
      }

      const existingItem = fileList.value[fileIndex];
      const fileId = Number(file?.id || 0);
      const isSelected = Boolean(existingItem?.isSelected) || (fileId > 0 && selectedFileIds.has(fileId));
      const rotate = existingItem ? (existingItem.rotate || 0) : 0;
      // Keep a thumbnail carried by the row itself (retained after a drag
      // move); a fresh placeholder slot has none to preserve.
      const thumbnail = existingItem?.thumbnail || file.thumbnail;
      const nextFile = {
        ...file,
        isSelected,
        rotate: rotate || file.rotate || 0,
        thumbnail,
      };
      fileList.value[fileIndex] = nextFile;
      row.file = fileList.value[fileIndex];
      groupedRows.value[rowIndex] = row;
      if (isSelected && fileId > 0 && !selectedFileIds.has(fileId)) {
        selectedFileIds.add(fileId);
        applySelectionDelta(fileList.value[fileIndex], 1);
      }

      const groupId = String(row.group_id || '');
      if (groupId && fileId) fileIdToGroupId.set(fileId, groupId);
      filesToFetch.push(fileList.value[fileIndex]);

      if (fileIndex === selectedItemIndex.value) {
        openImageViewer(selectedItemIndex.value, false, selectedItemIndex.value === 0);
        updateSelectedImage(selectedItemIndex.value);
      }
    }
  }
  return filesToFetch;
}

async function initializeGroupedFileList(requestId: number, retainedFiles?: Map<number, any>) {
  if (!isGroupingSupportedForCurrentView()) {
    resetGroupingState();
    return false;
  }

  if (effectiveGroupBy.value === GROUP.FOLDER) {
    await ensureFolderGroupRoots();
  }

  let rowOffset = retainedFiles ? Math.max(0, lastVisibleRange.start) : 0;
  const rowLimit = Math.max(selectionChunkSize.value, retainedFiles ? lastVisibleRange.end - rowOffset + 1 : 0);
  let groupedResult = await getCurrentGroupedQueryRows(rowOffset, rowLimit);
  if (requestId !== currentContentRequestId) return true;
  if (!groupedResult) {
    resetGroupingState();
    return false;
  }

  const normalized = normalizeGroupedRowsResult(groupedResult);
  if (rowOffset >= normalized.totalRowCount && normalized.totalRowCount > 0) {
    rowOffset = Math.max(0, normalized.totalRowCount - rowLimit);
    groupedResult = await getCurrentGroupedQueryRows(rowOffset, rowLimit);
    if (requestId !== currentContentRequestId || !groupedResult) return true;
    Object.assign(normalized, normalizeGroupedRowsResult(groupedResult));
  }
  // Invalidate the old viewport before replacing rows, so an unchanged range
  // still hydrates the new placeholders when the virtual scroller updates.
  lastVisibleRange = { start: -1, end: -1 };
  visibleRangeSeqId++;
  if (retainedFiles) resetGroupingState();
  clearSelectionForFileListUpdate();
  groupedModeActive.value = true;
  groupedTimelineGroups.value = normalized.groups;
  totalFileCount.value = normalized.totalItemCount;
  countedFolderRequestId.value = requestId;
  totalRowCount.value = normalized.totalRowCount;
  totalFileSize.value = normalized.totalSize;
  contentCountIsAuthoritative.value = true;
  if (!retainedFiles) scrollPosition.value = 0;
  timelineData.value = [];
  groupedRows.value = Array.from({ length: totalRowCount.value }).map((_, i) => ({
    id: `grouped-ph-${i}`,
    isPlaceholder: true,
  }));

  for (const group of normalized.groups) {
    const rowIndex = Number(group.rowIndex || 0);
    if (rowIndex < 0 || rowIndex >= groupedRows.value.length) continue;
    groupedRows.value[rowIndex] = createGroupHeaderRow(group);
    if (group.groupId) {
      groupMetaMap.set(group.groupId, {
        count: Number(group.count || 0),
        size: Number(group.size || 0),
      });
      updateGroupSelectedCount(group.groupId, 0);
      updateGroupSelectedSize(group.groupId, 0);
    }
  }

  fileList.value = Array.from({ length: totalFileCount.value }).map((_, i) => ({
    id: `ph-${i}`,
    isPlaceholder: true,
    name: '',
    size: 0,
  }));

  if (retainedFiles) {
    for (const row of normalized.rows) {
      if (isItemRow(row) && row.file) {
        const retained = retainedFiles.get(Number(row.file.id));
        if (retained) row.file = { ...retained, ...row.file, thumbnail: retained.thumbnail };
      }
    }
  }
  const initialFiles = applyGroupedRows(normalized.rows, rowOffset);
  if (initialFiles.length > 0) {
    await getFileListThumb(initialFiles);
  }
  await nextTick();
  if (requestId !== currentContentRequestId) return true;
  gridViewRef.value?.refreshLayout?.();
  markDedupSourceUpdated(requestId);
  if (!retainedFiles) restoreInitialSelectionIfNeeded();
  restoreScrollAfterRefresh();
  if (totalFileCount.value === 0) {
    openImageViewer(0, false, true);
  }
  return true;
}

async function hydrateRangeForSelection(startIndex: number, endIndex: number) {
  if (fileList.value.length === 0 || endIndex <= startIndex) return true;
  const requestId = currentContentRequestId;
  const chunkSize = selectionChunkSize.value;
  const cappedStart = Math.max(0, Math.min(startIndex, fileList.value.length));
  const cappedEnd = Math.max(cappedStart, Math.min(endIndex, fileList.value.length));
  let hydratedPlaceholders = false;
  isProcessing.value = true;

  try {
    const firstChunkStart = Math.floor(cappedStart / chunkSize) * chunkSize;
    for (let chunkStart = firstChunkStart; chunkStart < cappedEnd; chunkStart += chunkSize) {
      if (requestId !== currentContentRequestId) return false;
      const chunkEnd = Math.min(cappedEnd, chunkStart + chunkSize);
      const selectionStart = Math.max(cappedStart, chunkStart);
      const needsLoad = fileList.value
        .slice(selectionStart, chunkEnd)
        .some(isPendingFileItem);
      if (!needsLoad) continue;

      const loadedFiles = await getCurrentQueryFiles(chunkStart, chunkSize);
      if (requestId !== currentContentRequestId) return false; // view changed while loading
      if (!loadedFiles || loadedFiles.length === 0) return false;
      hydratedPlaceholders = true;

      for (let i = 0; i < loadedFiles.length; i++) {
        const targetIndex = chunkStart + i;
        if (targetIndex >= fileList.value.length || targetIndex >= cappedEnd) break;
        if (targetIndex < cappedStart) continue;
        if (!rowBelongsToCurrentView(loadedFiles[i])) continue;
        const existingItem = fileList.value[targetIndex];
        const fileId = Number(loadedFiles[i]?.id || 0);
        const isSelected = Boolean(existingItem?.isSelected) || (fileId > 0 && selectedFileIds.has(fileId));
        fileList.value[targetIndex] = {
          ...loadedFiles[i],
          isSelected,
          rotate: existingItem?.rotate || loadedFiles[i].rotate || 0,
        };
        if (isSelected && fileId > 0 && !selectedFileIds.has(fileId)) {
          selectedFileIds.add(fileId);
          applySelectionDelta(fileList.value[targetIndex], 1);
        }
      }
      if (fileList.value.slice(selectionStart, chunkEnd).some(isPendingFileItem)) {
        return false;
      }
    }
    return requestId === currentContentRequestId;
  } catch (err) {
    console.error('hydrateRangeForSelection error:', err);
    return false;
  } finally {
    isProcessing.value = false;
    if (hydratedPlaceholders) {
      scheduleLayoutRefresh();
    }
  }
}

async function hydrateSelectedFilesByIds() {
  if (selectedFileIds.size === 0) return getActionableSelectedItems();

  const loadedSelectedItems = getActionableSelectedItems();
  const loadedIds = new Set(
    loadedSelectedItems
      .map(item => Number(item.id || 0))
      .filter(id => id > 0),
  );
  const missingIds = Array.from(selectedFileIds).filter(id => !loadedIds.has(id));
  if (missingIds.length === 0) return loadedSelectedItems;

  const hydratedItems: any[] = [...loadedSelectedItems];
  const missingIdSet = new Set(missingIds);
  const chunkSize = Math.max(1, selectionChunkSize.value);
  isProcessing.value = true;
  try {
    for (let start = 0; start < totalFileCount.value && missingIdSet.size > 0; start += chunkSize) {
      const files = await getCurrentQueryFiles(start, chunkSize);
      if (!Array.isArray(files)) return null;

      for (const file of files) {
        const fileId = Number(file?.id || 0);
        if (fileId <= 0 || !missingIdSet.has(fileId)) continue;
        hydratedItems.push({
          ...file,
          isSelected: true,
          rotate: file.rotate || 0,
        });
        missingIdSet.delete(fileId);
      }
    }
    return missingIdSet.size === 0 ? hydratedItems : null;
  } catch (err) {
    console.error('hydrateSelectedFilesByIds error:', err);
    return null;
  } finally {
    isProcessing.value = false;
  }
}

async function getActionableSelectedItemsForAction() {
  if (selectedFileIds.size > getActionableSelectedItems().length) {
    const hydratedItems = await hydrateSelectedFilesByIds();
    if (!hydratedItems) {
      toast.error(t('info_panel.selection_load_failed'));
      return null;
    }
    return hydratedItems;
  }

  const hasSelectedPlaceholders = fileList.value.some(
    item => item?.isSelected && item?.isPlaceholder,
  );
  if (hasSelectedPlaceholders && !await hydrateRangeForSelection(0, fileList.value.length)) {
    toast.error(t('info_panel.selection_load_failed'));
    return null;
  }
  return getActionableSelectedItems();
}

async function getSelectedItemsForClipboard(showError = true) {
  const { files, missingIds } = clipboardSelection.value;
  if (!missingIds.length) return files;

  const libraryId = libConfig._libraryId;
  const hydrated = await getFilesByIds(missingIds);
  if (libraryId !== libConfig._libraryId) return null;
  const byId = new Map((hydrated || []).map(file => [Number(file.id), file]));
  if (missingIds.some(id => !byId.has(id))) {
    if (showError) toast.error(t('info_panel.selection_load_failed'));
    return null;
  }
  return [...files, ...missingIds.map(id => byId.get(id))];
}

// Track last visible range to avoid redundant fetches
let lastVisibleRange = { start: -1, end: -1 };
let visibleRangeSeqId = 0;

async function fetchMissingVisibleThumbnails(startIndex: number, endIndex: number) {
  const rows = groupedModeActive.value
    ? gridRows.value.slice(startIndex, endIndex + 1)
    : fileList.value.slice(startIndex, endIndex + 1);
  const seen = new Set<number>();
  const files = rows
    .map((row: any) => isItemRow(row) ? row.file : row)
    .filter((file: any) => {
      if (!isRealFileItem(file) || (file.thumbnail && !file.rawThumbnailStale && checkedThumbnailFiles.has(Number(file.id)))) return false;
      const fileId = Number(file.id || 0);
      if (fileId <= 0 || seen.has(fileId)) return false;
      seen.add(fileId);
      return true;
    });

  if (files.length > 0) {
    await getFileListThumb(files);
  }
}

function handleVisibleRangeUpdate({ startIndex, endIndex }: { startIndex: number, endIndex: number }) {
  const unchanged = lastVisibleRange.start === startIndex && lastVisibleRange.end === endIndex;
  lastVisibleRange = { start: startIndex, end: endIndex };
  refreshThumbnailViewport();
  // Skip if the range hasn't changed significantly
  if (unchanged) {
    void fetchMissingVisibleThumbnails(startIndex, endIndex);
    return;
  }

  const buffer = thumbnailPrefetchBuffer();
  const seqId = ++visibleRangeSeqId;

  // Phase 1: viewport thumbnails first (immediately visible)
  fetchDataRange(startIndex, endIndex + 1).then(() => {
    if (seqId !== visibleRangeSeqId) return;
    fetchMissingVisibleThumbnails(startIndex, endIndex).then(() => {
      if (seqId !== visibleRangeSeqId) return;

      // Phase 2: below viewport (most likely scroll direction)
      fetchDataRange(endIndex + 1, endIndex + 1 + buffer).then(() => {
        if (seqId !== visibleRangeSeqId) return;

        // Phase 3: above viewport (least likely, reverse: load closest to viewport first)
        fetchDataRange(Math.max(0, startIndex - buffer), startIndex, true).then(() => {
          if (seqId === visibleRangeSeqId) void backgroundLoadThumbnails(seqId, startIndex, endIndex);
        });
      });
    });
  });
}

// Optional: once the viewport and its neighbourhood are loaded, the rest of the album gets its
// metadata and (cached) thumbnails in the background, nearest to the viewport first, so that a quick
// scroll to the end finds them ready. Any scroll or content change stops it; the next idle phase resumes.
const BACKGROUND_THUMB_LIMIT = 2500;
const BACKGROUND_THUMB_CHUNK = 96;
async function backgroundLoadThumbnails(seqId: number, startIndex: number, endIndex: number) {
  if (config.settings.thumbnailBackgroundLoad === false || groupedModeActive.value) return;
  const requestId = currentContentRequestId;
  const thumbRequestId = currentThumbRequestId;
  const alive = () => seqId === visibleRangeSeqId && requestId === currentContentRequestId
    && thumbRequestId === currentThumbRequestId && !groupedModeActive.value
    && config.settings.thumbnailBackgroundLoad !== false;
  const total = totalFileCount.value;
  let loaded = 0;
  let below = endIndex + 1 + thumbnailPrefetchBuffer();
  let above = startIndex - thumbnailPrefetchBuffer();
  while (alive() && loaded < BACKGROUND_THUMB_LIMIT && (below < total || above > 0)) {
    // alternate: mostly below (scroll direction), then above
    for (const dir of ['below', 'below', 'above'] as const) {
      if (!alive()) return;
      let from: number, to: number;
      if (dir === 'below') {
        if (below >= total) continue;
        from = below; to = Math.min(total, below + BACKGROUND_THUMB_CHUNK); below = to;
      } else {
        if (above <= 0) continue;
        to = above; from = Math.max(0, above - BACKGROUND_THUMB_CHUNK); above = from;
      }
      await fetchDataRange(from, to);
      if (!alive()) return;
      const files = fileList.value.slice(from, to).filter((file: any) => isRealFileItem(file));
      for (const file of files) backgroundLoadedThumbnails.add(Number(file.id));
      await getFileListThumb(files, { viewportBound: false, batch: 32 });
      loaded += to - from;
      if (loaded >= BACKGROUND_THUMB_LIMIT) return;
    }
  }
}

// get file list 
async function getFileList(
  {
    searchFileType = config.search.fileType,
    sortType = config.search.sortType, 
    sortOrder = config.search.sortOrder, 
    searchFileName = '', 
    searchAllSubfolders = '',
    searchFolder = '', 
    startDate = 0,
    endDate = 0,
    calendarSort = config.settings.calendarSort,
    folderSort = config.settings.folderSort,
    categorySort = categorySortForGroup(effectiveGroupBy.value),
    make = '',
    model = '', 
    lensMake = '',
    lensModel = '',
    locationCc = null,
    locationDepth = 0,
    locationAdmin1 = '', 
    locationName = '', 
    isFavorite = activeFavoritesOnly.value,
    rating = activeRatingFilter.value,
    cullingFlag = -1,
    tagId = 0,
    personId = 0,
    gpsMinLat = null,
    gpsMaxLat = null,
    gpsMinLon = null,
    gpsMaxLon = null,
    formats = Array.isArray(config.search.formats) ? [...config.search.formats] : [],
    sizeMin = Number(config.search.sizeMin) || 0,
    sizeMax = Number(config.search.sizeMax) || 0,
    mpMin = Number(config.search.mpMin) || 0,
    mpMax = Number(config.search.mpMax) || 0,
    nameFilter = appliedNameFilter.value,
    upscaled = activeUpscaledFilter.value,
  } = {},
  requestId: number,
  sourceContext: { source: 'collection' | 'smart'; collectionId?: number | null; smartParams?: any } | null = null,
) { 
  const randomSeed = createRandomSeed();
  currentQuerySource.value = sourceContext?.source || 'query';
  currentSmartQueryParams.value = sourceContext?.source === 'smart'
    ? { ...sourceContext.smartParams, randomSeed }
    : null;
  currentCollectionId.value = sourceContext?.source === 'collection' ? sourceContext.collectionId || null : null;
  currentSearchFileIds.value = [];

  // Update current query params with all fields
  currentQueryParams.value = {
    searchFileType,
    sortType,
    sortOrder,
    randomSeed,
    searchFileName,
    searchAllSubfolders,
    searchFolder,
    startDate,
    endDate,
    calendarSort,
    folderSort,
    categorySort,
    make,
    model,
    lensMake,
    lensModel,
    locationCc,
    locationDepth,
    locationAdmin1,
    locationName,
    isFavorite,
    rating,
    cullingFlag,
    tagId,
    personId,
    gpsMinLat,
    gpsMaxLat,
    gpsMinLon,
    gpsMaxLon,
    listId: sourceContext ? 0 : libraryOrderListId.value,
    formats: sourceContext ? [] : formats,
    sizeMin: sourceContext ? 0 : Math.round(sizeMin * 1024 * 1024),
    sizeMax: sourceContext ? 0 : Math.round(sizeMax * 1024 * 1024),
    pixelsMin: sourceContext ? 0 : Math.round(mpMin * 1_000_000),
    pixelsMax: sourceContext ? 0 : Math.round(mpMax * 1_000_000),
    nameFilter: sourceContext ? '' : nameFilter,
    upscaled: sourceContext ? -1 : upscaled,
  };

  if (sourceContext?.source === 'smart') {
    void refreshDedupSmartFileIds(requestId, currentSmartQueryParams.value);
  }

  // Set loading state
  isLoading.value = true;

  try {
    // The upscaled filter and grouping are done by the database from a flag that is refreshed from the cache here.
    if (!sourceContext && (currentQueryParams.value.upscaled !== -1 || effectiveGroupBy.value === GROUP.UPSCALED)) {
      const flagged = await syncUpscaledFlagsCount(currentQueryParams.value);
      if (flagged !== null) upscaledFlagCount = flagged;
      if (requestId !== currentContentRequestId) return;
    }

    if (await initializeGroupedFileList(requestId)) return;

    // Get count and sum first
    const result = await getCurrentQueryCountAndSum();
    
    // Check if the request is still valid. 
    if (requestId !== currentContentRequestId) {
      return;
    }

    if (result) {
      clearSelectionForFileListUpdate();
      totalFileCount.value = result[0];
      countedFolderRequestId.value = requestId;
      totalFileSize.value = result[1];
      contentCountIsAuthoritative.value = true;
      
      // Get timeline data for date-based sorts
      getCurrentQueryTimeLine().then(data => {
        if (requestId === currentContentRequestId) {
          timelineData.value = data;
        }
      });
      
      // Initialize fileList with placeholders
      fileList.value = createVirtualFileSlots(totalFileCount.value);
      markDedupSourceUpdated(requestId);
      restoreInitialSelectionIfNeeded();
      restoreScrollAfterRefresh();
      if (totalFileCount.value === 0) {
        openImageViewer(0, false, true);
      }
      
      // Reset visible range tracking when changing views
      lastVisibleRange = { start: -1, end: -1 };
      visibleRangeSeqId++;
    } else {
      clearSelectionForFileListUpdate();
      clearContentRows();
      markDedupSourceUpdated(requestId);
      openImageViewer(0, false, true);
    }
  } catch (err) {
    console.error('getFileList error:', err);
    if (requestId === currentContentRequestId) {
      clearSelectionForFileListUpdate();
      clearContentRows();
      markDedupSourceUpdated(requestId);
      openImageViewer(0, false, true);
    }
  } finally {
    // Only clear loading state if this is still the active request
    if (requestId === currentContentRequestId) {
      isLoading.value = false;
      hasLoadedInitialResult.value = true;
      contentReady.value = true;
    }
  }
}

async function getMapSearchClusterFileList(fileIds: number[], gpsParams: Record<string, any>, requestId: number, exactMembers = false) {
  currentQuerySource.value = 'search';
  currentSmartQueryParams.value = null;
  currentCollectionId.value = null;
  currentQueryParams.value = gpsParams;
  isLoading.value = true;

  try {
    const files = await getFilesByIds(fileIds);
    if (requestId !== currentContentRequestId) return;

    const orderedIds = new Map(fileIds.map((id, index) => [Number(id), index]));
    const inCluster = (files || []).sort((a, b) => (orderedIds.get(Number(a.id)) ?? Infinity) - (orderedIds.get(Number(b.id)) ?? Infinity)).filter((file: any) => {
      if (!passesAlbumFilters(file)) return false;
      if (exactMembers) return true;
      if (file.gps_latitude == null || file.gps_longitude == null || file.gps_latitude === '' || file.gps_longitude === '') return false;
      const lat = Number(file.gps_latitude);
      const lon = Number(file.gps_longitude);
      if (!Number.isFinite(lat) || !Number.isFinite(lon)) return false;
      const lonMatches = gpsParams.gpsMinLon <= gpsParams.gpsMaxLon
        ? lon >= gpsParams.gpsMinLon && lon <= gpsParams.gpsMaxLon
        : lon >= gpsParams.gpsMinLon || lon <= gpsParams.gpsMaxLon;
      return lat >= gpsParams.gpsMinLat && lat <= gpsParams.gpsMaxLat && lonMatches;
    });

    clearSelectionForFileListUpdate();
    resetGroupingState();
    fileList.value = preserveLoadedThumbnails(inCluster);
    selectedItemIndex.value = inCluster.length > 0 ? 0 : -1;
    if (inCluster.length > 0) {
      void getFileListThumb([fileList.value[0]], { viewportBound: false });
    }
    currentSearchFileIds.value = inCluster
      .map((file: any) => Number(file.id))
      .filter((id: number) => Number.isFinite(id) && id > 0);
    totalFileCount.value = inCluster.length;
    totalFileSize.value = inCluster.reduce((total: number, file: any) => total + getMediaItemSize(file), 0);
    timelineData.value = [];
    markDedupSourceUpdated(requestId);
    restoreInitialSelectionIfNeeded();
    openImageViewer(0, false, true);
    lastVisibleRange = { start: -1, end: -1 };
    visibleRangeSeqId++;
  } catch (error) {
    console.error('getMapSearchClusterFileList error:', error);
    if (requestId === currentContentRequestId) showEmptyContent(requestId);
  } finally {
    if (requestId === currentContentRequestId) {
      isLoading.value = false;
      hasLoadedInitialResult.value = true;
      contentReady.value = true;
    }
  }
}

async function getCollectionFileList(collectionId: number, requestId: number) {
  currentQuerySource.value = 'collection';
  currentCollectionId.value = collectionId;
  currentSmartQueryParams.value = null;
  currentSearchFileIds.value = [];
  currentQueryParams.value = {
    ...currentQueryParams.value,
    searchFileType: config.search.fileType,
    sortType: config.search.sortType,
    sortOrder: config.search.sortOrder,
    randomSeed: createRandomSeed(),
    searchFileName: '',
    searchAllSubfolders: '',
    searchFolder: '',
    startDate: 0,
    endDate: 0,
    calendarSort: config.settings.calendarSort,
    folderSort: config.settings.folderSort,
    categorySort: categorySortForGroup(effectiveGroupBy.value),
    make: '',
    model: '',
    lensMake: '',
    lensModel: '',
    locationCc: null, locationDepth: 0, locationAdmin1: '',
    locationName: '',
    isFavorite: activeFavoritesOnly.value,
    rating: -1,
    tagId: 0,
    personId: 0,
  };

  isLoading.value = true;

  try {
    if (await initializeGroupedFileList(requestId)) return;

    const result = await getCurrentQueryCountAndSum();
    if (requestId !== currentContentRequestId) return;

    if (result) {
      clearSelectionForFileListUpdate();
      resetGroupingState();
      totalFileCount.value = result[0];
      totalFileSize.value = result[1];
      contentCountIsAuthoritative.value = true;
      timelineData.value = [];

      fileList.value = createVirtualFileSlots(totalFileCount.value);
      markDedupSourceUpdated(requestId);
      restoreInitialSelectionIfNeeded();
      restoreScrollAfterRefresh();
      if (totalFileCount.value === 0) {
        openImageViewer(0, false, true);
      }

      lastVisibleRange = { start: -1, end: -1 };
      visibleRangeSeqId++;
    } else {
      clearSelectionForFileListUpdate();
      clearContentRows();
      markDedupSourceUpdated(requestId);
      openImageViewer(0, false, true);
    }
  } catch (err) {
    console.error('getCollectionFileList error:', err);
    if (requestId === currentContentRequestId) {
      clearSelectionForFileListUpdate();
      clearContentRows();
      markDedupSourceUpdated(requestId);
      openImageViewer(0, false, true);
    }
  } finally {
    if (requestId === currentContentRequestId) {
      isLoading.value = false;
      hasLoadedInitialResult.value = true;
      contentReady.value = true;
    }
  }
}

async function getSmartFileList(smartAlbum: any, requestId: number) {
  const query = smartAlbum?.query;
  const rules = Array.isArray(query?.rules) ? query.rules : [];
  if (!query || rules.length === 0) {
    showEmptyContent(requestId);
    return;
  }

  currentQuerySource.value = 'smart';
  currentCollectionId.value = null;
  currentSearchFileIds.value = [];
  dedupSmartFileIds.value = null;
  currentSmartQueryParams.value = {
    version: Number(query.version || 1),
    match: query.match === 'any' ? 'any' : 'all',
    rules,
    favoritesOnly: Boolean(config.search.favoritesOnly),
    fileType: Number(config.search.fileType || 0),
    sortType: Number(smartAlbum?.sort?.type ?? 0),
    sortOrder: Number(smartAlbum?.sort?.order ?? 1),
    randomSeed: createRandomSeed(),
    folderSort: Number(config.settings.folderSort || 0),
    calendarSort: Number(config.settings.calendarSort || 0),
    categorySort: categorySortForGroup(effectiveGroupBy.value),
    groupBy: effectiveGroupBy.value,
  };
  void refreshDedupSmartFileIds(requestId, currentSmartQueryParams.value);
  void updateSmartAlbumCover(smartAlbum, requestId);

  isLoading.value = true;

  try {
    if (await initializeGroupedFileList(requestId)) return;

    const result = await getCurrentQueryCountAndSum();
    if (requestId !== currentContentRequestId) return;

    if (result) {
      clearSelectionForFileListUpdate();
      totalFileCount.value = result[0];
      totalFileSize.value = result[1];
      contentCountIsAuthoritative.value = true;

      getCurrentQueryTimeLine().then(data => {
        if (requestId === currentContentRequestId) {
          timelineData.value = data;
        }
      });

      fileList.value = createVirtualFileSlots(totalFileCount.value);
      markDedupSourceUpdated(requestId);
      restoreInitialSelectionIfNeeded();
      restoreScrollAfterRefresh();
      if (totalFileCount.value === 0) {
        openImageViewer(0, false, true);
      }

      lastVisibleRange = { start: -1, end: -1 };
      visibleRangeSeqId++;
    } else {
      clearSelectionForFileListUpdate();
      clearContentRows();
      markDedupSourceUpdated(requestId);
      openImageViewer(0, false, true);
    }
  } catch (err) {
    console.error('getSmartFileList error:', err);
    if (requestId === currentContentRequestId) {
      clearSelectionForFileListUpdate();
      clearContentRows();
      markDedupSourceUpdated(requestId);
      openImageViewer(0, false, true);
    }
  } finally {
    if (requestId === currentContentRequestId) {
      isLoading.value = false;
      hasLoadedInitialResult.value = true;
      contentReady.value = true;
    }
  }
}

async function updateSmartAlbumCover(smartAlbum: any, requestId: number) {
  const result = await getSmartQueryFiles({ ...currentSmartQueryParams.value, favoritesOnly: false, fileType: 0 }, 0, 1);
  if (
    requestId !== currentContentRequestId ||
    libConfig.smartAlbum.type !== 'custom' ||
    String(libConfig.smartAlbum.id) !== String(smartAlbum?.id)
  ) return;

  const firstFile = Array.isArray(result) ? result[0] : result?.files?.[0];
  const coverFileId = Number(firstFile?.id || 0) || null;
  const albums = [...(libConfig.smartAlbums || [])];
  const albumIndex = albums.findIndex((album: any) => String(album.id) === String(smartAlbum?.id));
  if (albumIndex < 0 || Number(albums[albumIndex].coverFileId || 0) === Number(coverFileId || 0)) return;

  albums[albumIndex] = {
    ...albums[albumIndex],
    coverFileId,
  };
  libConfig.smartAlbums = albums;
}

async function getImageSearchFileList(
  searchText: string,
  fileId: number,
  requestId: number,
  thresholdOverride?: number,
) {
  const thresholdIndex = config.settings.imageSearch.thresholdIndex;
  const threshold = thresholdOverride
    ?? (fileId > 0
      ? config.similarImageSearchThreshold
      : config.imageSearchThresholds[thresholdIndex]);
  currentQuerySource.value = 'search';
  currentSmartQueryParams.value = null;
  currentImageSearchParams.value = {
    searchText,
    fileId,
    threshold,
    fileType: tempViewMode.value === 'similar' ? 0 : Number(config.search.fileType || 0),
  };
  currentCollectionId.value = null;
  currentSearchFileIds.value = [];
  imageSearchError.value = false;
  imageSearchLanguageUnsupported.value = false;

  // set loading state
  isLoading.value = true;
  timelineData.value = []; // reset timeline data

  try {
    // Check if the request is still valid. 
    if (requestId !== currentContentRequestId) {
      return;
    }

    const result = await searchSimilarImages(currentImageSearchParams.value);
    if (requestId !== currentContentRequestId) return;

    if (result) {
      clearSelectionForFileListUpdate();
      resetGroupingState();
      fileList.value = preserveLoadedThumbnails(result.filter(passesAlbumFilters)
        .filter((file: any) => !activeFavoritesOnly.value || file.is_favorite));
      contentCountIsAuthoritative.value = true;
      currentSearchFileIds.value = fileList.value
        .map(file => Number(file.id))
        .filter(id => Number.isFinite(id) && id > 0);
      totalFileCount.value = fileList.value.length;
      totalFileSize.value = fileList.value.reduce((total, file) => total + getMediaItemSize(file), 0);
      markDedupSourceUpdated(requestId);
      restoreInitialSelectionIfNeeded();
      openImageViewer(0, false, true);

      // Reset visible range tracking when changing views
      lastVisibleRange = { start: -1, end: -1 };
      visibleRangeSeqId++;

      // Thumbnail loading is driven by visible-range updates. Avoid requesting
      // every semantic-search result before the user scrolls to it.
    } else {
      clearSelectionForFileListUpdate();
      clearContentRows();
      totalFileCount.value = 0;
      totalFileSize.value = 0;
      markDedupSourceUpdated(requestId);
    }
  } catch (err) {
    console.error('getImageSearchFileList error:', err);
    if (requestId === currentContentRequestId) {
      imageSearchError.value = true;
      clearSelectionForFileListUpdate();
      clearContentRows();
      totalFileCount.value = 0;
      totalFileSize.value = 0;
      markDedupSourceUpdated(requestId);
    }
  } finally {
    // Only clear loading state if this is still the active request
    if (requestId === currentContentRequestId) {
      isLoading.value = false;
      hasLoadedInitialResult.value = true;
      contentReady.value = true;
    }
  }
}

async function getUnifiedSearchFileList(searchText: string, requestId: number) {
  const textParams = {
    searchFileType: config.search.fileType,
    sortType: 3,
    sortOrder: 0,
    searchFileName: searchText,
    searchAllSubfolders: '',
    searchFolder: '',
    startDate: 0,
    endDate: 0,
    calendarSort: config.settings.calendarSort,
    folderSort: config.settings.folderSort,
    categorySort: categorySortForGroup(effectiveGroupBy.value),
    make: '',
    model: '',
    lensMake: '',
    lensModel: '',
    locationCc: null, locationDepth: 0, locationAdmin1: '',
    locationName: '',
    isFavorite: Boolean(config.search.favoritesOnly),
    rating: -1,
    tagId: 0,
    personId: 0,
    groupBy: 0,
  };
  currentQueryParams.value = textParams;
  currentQuerySource.value = 'search';
  currentSmartQueryParams.value = null;
  currentCollectionId.value = null;
  currentSearchFileIds.value = [];
  currentImageSearchParams.value = {
    searchText,
    fileId: 0,
    threshold: config.imageSearchThresholds[config.settings.imageSearch.thresholdIndex],
    fileType: Number(config.search.fileType || 0),
  };
  imageSearchError.value = false;
  const isDefaultModelUnsupportedLanguage =
    Number(config.settings.imageSearch.model || 0) === 0
    && hasNonLatinLetters(searchText);
  imageSearchLanguageUnsupported.value = isDefaultModelUnsupportedLanguage;
  isLoading.value = true;
  timelineData.value = [];
  let visualSearchFailed = false;

  try {
    const [textResult, visualResult] = await Promise.all([
      getQueryFiles(textParams, 0, 0).catch(error => {
        console.error('Text search failed:', error);
        return [];
      }),
      (isDefaultModelUnsupportedLanguage
        ? Promise.resolve([])
        : searchSimilarImages(currentImageSearchParams.value)
      ).catch(error => {
        console.error('Visual search failed:', error);
        visualSearchFailed = true;
        return [];
      }),
    ]);
    if (requestId !== currentContentRequestId) return;
    imageSearchError.value = visualSearchFailed;

    const textMatches = Array.isArray(textResult) ? textResult : [];
    const textIds = new Set(textMatches.map((file: any) => Number(file.id)));
    const visualMatches = (Array.isArray(visualResult) ? visualResult : [])
      .filter((file: any) => !textIds.has(Number(file.id)))
      .filter(passesAlbumFilters)
      .filter((file: any) => !config.search.favoritesOnly || file.is_favorite);
    const files = preserveLoadedThumbnails([...textMatches, ...visualMatches]);
    contentCountIsAuthoritative.value = true;

    clearSelectionForFileListUpdate();
    resetGroupingState();
    fileList.value = files;
    currentSearchFileIds.value = fileList.value
      .map(file => Number(file.id))
      .filter(id => Number.isFinite(id) && id > 0);
    totalFileCount.value = fileList.value.length;
    totalFileSize.value = fileList.value.reduce((total, file) => total + getMediaItemSize(file), 0);

    const groups = isFilmstripView.value ? [] : [
      textMatches.length > 0
        ? {
            id: 'search-text',
            label: localeMsg.value.search.text_matches,
            icon: IconFileSearch,
            files: textMatches,
            countLabel: String(textMatches.length),
          }
        : null,
      visualMatches.length > 0
        ? {
            id: 'search-visual',
            label: localeMsg.value.search.semantic_matches,
            icon: IconPhotoSearch,
            files: visualMatches,
            countLabel: String(visualMatches.length),
          }
        : null,
    ].filter(Boolean) as Array<{ id: string; label: string; icon: any; files: any[]; countLabel: string }>;

    let fileIndex = 0;
    for (const group of groups) {
      const rowIndex = groupedRows.value.length;
      const size = group.files.reduce((total, file) => total + getMediaItemSize(file), 0);
      groupedRows.value.push({
        type: 'group',
        id: `group-row-${group.id}`,
        group_id: group.id,
        label: group.label,
        icon: group.icon,
        count: group.files.length,
        countLabel: group.countLabel,
        size,
      });
      groupedTimelineGroups.value.push({
        groupId: group.id,
        label: group.label,
        icon: group.icon,
        count: group.files.length,
        size,
        rowIndex,
      });
      groupMetaMap.set(group.id, { count: group.files.length, size });
      groupFileIdsCache.set(group.id, group.files.map(file => Number(file.id)));

      for (let groupFileIndex = 0; groupFileIndex < group.files.length; groupFileIndex++) {
        // Always reference the reactive object stored in fileList. Thumbnail
        // updates made through the raw search result do not trigger a rerender.
        const loadedFile = fileList.value[fileIndex];
        const id = Number(loadedFile?.id || 0);
        if (id > 0) fileIdToGroupId.set(id, group.id);
        groupedRows.value.push({
          type: 'item',
          id: `search-item-${group.id}-${id}`,
          group_id: group.id,
          file_index: fileIndex,
          file: loadedFile,
        });
        fileIndex++;
      }
    }

    groupedModeActive.value = groups.length > 0;
    totalRowCount.value = groupedRows.value.length;
    selectedItemIndex.value = fileList.value.length > 0 ? 0 : -1;
    scrollPosition.value = 0;
    markDedupSourceUpdated(requestId);
    openImageViewer(0, false, true);

    if (fileList.value.length > 0) {
      getFileListThumb(fileList.value);
    }
  } finally {
    if (requestId === currentContentRequestId) {
      isLoading.value = false;
      hasLoadedInitialResult.value = true;
      contentReady.value = true;
    }
  }
}

let contentUpdateSeq = 0;

async function updateContent(force = false, preserveMultiSelection = selectMode.value) {
  pendingScopeSelectionChange = false;
  const updateSeq = ++contentUpdateSeq;
  const newIndex = config.main.sidebarIndex;
  const nextAlbumId = newIndex === SIDEBAR.ALBUM ? Number(libConfig.album.id || 0) : 0;
  const isCurrentAlbumIndexing =
    newIndex === SIDEBAR.ALBUM &&
    libConfig.activePane !== 'collection' &&
    !!libConfig.album.id &&
    libConfig.album.id > 0 &&
    Number(libConfig.index.albumQueue[0] || 0) === Number(libConfig.album.id);

  if (
    !force &&
    isScanStreamingMode.value &&
    isCurrentAlbumIndexing &&
    nextAlbumId > 0
  ) {
    enterScanStreamingMode(nextAlbumId);
    queueScanStreamingPull(nextAlbumId, Number(libConfig.index.discovered || 0));
    return;
  }

  // Reset temp view mode on any content update
  tempViewMode.value = 'none';
  showQuickView.value = false;
  isSlideShow.value = false;
  stopSlideShow();

  backupState.value = null;
  
  // Increment request ID to cancel any previous thumbnail generation and reset queue
  invalidateThumbnailRequests();
  const requestId = ++currentContentRequestId;
  // Leaving the folder view re-arms its sync, so coming back picks up changes that
  // leave the folder mtime untouched (e.g. OneDrive "Free up space").
  if (newIndex !== SIDEBAR.ALBUM || !libConfig.album.id || libConfig.album.selected) {
    lastSyncedAlbumFolder = '';
  }

  contentReady.value = false;
  contentCountIsAuthoritative.value = false;
  imageSearchError.value = false;
  imageSearchLanguageUnsupported.value = false;
  isCurrentFolderExcluded.value = false;
  isCurrentFolderMissing.value = false;

  if (preserveMultiSelection) {
    captureSelectionForFileListRefresh();
  } else {
    pendingSelectionRestore = null;
  }

  // Reset file list immediately to reflect UI change
  clearSelectionForFileListUpdate();
  clearContentRows();
  isLoading.value = true;

  await nextTick();
  if (updateSeq !== contentUpdateSeq) return; // superseded by a later updateContent call
  await waitForContentLoadingPaint();
  if (requestId !== currentContentRequestId) return;

  if (libConfig.activePane === 'collection') {
    const collectionId = Number(libConfig.collection.selectedId || 0);
    if (collectionId <= 0) {
      contentTitle.value = localeMsg.value.collection.title;
      showEmptyContent(requestId);
      return;
    }

    const collections = await listCollections();
    const collection = Array.isArray(collections)
      ? collections.find((item: any) => Number(item.id) === collectionId)
      : null;
    if (!collection) {
      libConfig.collection.selectedId = null;
      contentTitle.value = localeMsg.value.collection.title;
      showEmptyContent(requestId);
      return;
    }

    contentTitle.value = collection.name || localeMsg.value.collection.title;
    getCollectionFileList(collectionId, requestId);
    return;
  }

  if(newIndex === SIDEBAR.LIBRARY) {
    switch ((libConfig.library as any).item) {
      case LIB_ITEM.FAV:
        contentTitle.value = localeMsg.value.favorite.files;
        getFileList({ isFavorite: true }, requestId);
        break;
      case LIB_ITEM.TODAY:
        contentTitle.value = localeMsg.value.library.on_this_day;
        getFileList({ startDate: -1, endDate: -1, calendarSort: DATE_SORT.TAKEN_DESC }, requestId);
        break;
      case LIB_ITEM.RATINGS:
        if (libConfig.rating.item === RATE.ALL) {
          contentTitle.value = `${localeMsg.value.rating.title} > ${localeMsg.value.rating.rated}`;
          getFileList({ rating: RATE.ALL }, requestId);
        } else if (libConfig.rating.item === RATE.UNRATED) {
          contentTitle.value = `${localeMsg.value.rating.title} > ${localeMsg.value.rating.unrated}`;
          getFileList({ rating: RATE.UNRATED }, requestId);
        } else if ((libConfig.rating.item || 0) > 0) {
          const rating = Number(libConfig.rating.item || 0);
          const key = ratingLabelKey(rating);
          contentTitle.value = `${localeMsg.value.rating.title} > ${key ? localeMsg.value.rating[key] : `${rating}★`}`;
          getFileList({ rating }, requestId);
        } else {
          contentTitle.value = localeMsg.value.rating.title;
          showEmptyContent(requestId);
        }
        break;
      case LIB_ITEM.CULLING: {
        const cullingItem = libConfig.culling.item;
        const label = cullingItem === CULLING.PICK
          ? localeMsg.value.culling.picks
          : cullingItem === CULLING.REJECT
            ? localeMsg.value.culling.rejected
            : localeMsg.value.culling.unreviewed;
        contentTitle.value = `${localeMsg.value.culling.title} > ${label}`;
        const cullingFlag = cullingItem === CULLING.PICK
          ? 1
          : cullingItem === CULLING.REJECT
            ? 2
            : 0;
        getFileList({ cullingFlag }, requestId);
        break;
      }
      case LIB_ITEM.SUBJECTS: {
        const smartId = libConfig.library.smartId;
        if (!smartId) {
          contentTitle.value = localeMsg.value.subject.title;
          showEmptyContent(requestId);
          break;
        }
        const smartTag = getSmartTagById(smartId);
        if (!smartTag) {
          contentTitle.value = localeMsg.value.subject.title;
          showEmptyContent(requestId);
          break;
        }
        const smartTagLabel = localeMsg.value.subject.items?.[smartTag.id] || smartTag.id;
        contentTitle.value = `${localeMsg.value.subject.title} > ${smartTagLabel}`;
        getImageSearchFileList(
          smartTag.prompt,
          0,
          requestId,
          smartTag.threshold ?? config.smartTagSearchThreshold,
        );
        break;
      }
      default:
        contentTitle.value = localeMsg.value.library.all_files;
        getFileList({}, requestId);
        break;
    }
  }
  else if(newIndex === SIDEBAR.ALBUM) {
    if(libConfig.album.id === null) {
      contentTitle.value = "";
    } else if(libConfig.album.id === 0) {   // all files
      contentTitle.value = localeMsg.value.library.all_files;
      getFileList({}, requestId);
    } else {
      getAlbum(libConfig.album.id).then(async album => {
        if (requestId !== currentContentRequestId) return;
        if(album) {
          album.is_accessible = await checkAlbumAccessibility(album.id);
          if (requestId !== currentContentRequestId) return;
          if(libConfig.album.selected) {     
            // album is selected, show all files including subfolders
            contentTitle.value = album.name;
            if (album.is_accessible === false) {
              if (requestId !== currentContentRequestId) return;
              isCurrentFolderMissing.value = true;
            }
            getFileList({ searchAllSubfolders: album.path }, requestId);
          } else {                        
            // folder is selected, show files in the folder
            const folderPath = libConfig.album.folderPath || "";
            const folderId = Number(libConfig.album.folderId || 0);
            const folderAccessible = album.is_accessible !== false && !!folderPath && await isDirectoryAccessible(folderPath);
            if (requestId !== currentContentRequestId) return;
            setFolderAccessibility(folderPath, folderAccessible);
            if (!folderAccessible) {
              if (requestId !== currentContentRequestId) return;
              isCurrentFolderMissing.value = true;
              contentTitle.value = formatFolderBreadcrumb(folderPath, album.path);
              getFileList(config.settings.showSubfolderFiles
                ? { searchAllSubfolders: folderPath }
                : { searchFolder: folderPath }, requestId);
              return;
            }
            getFolderSearchExcluded(folderPath).then(excluded => {
              if (requestId === currentContentRequestId) isCurrentFolderExcluded.value = !!excluded;
            });
            contentTitle.value = formatFolderBreadcrumb(folderPath, album.path);
            const folderNode = await fetchFolder(folderPath, false, config.settings.folderSort);
            if (requestId !== currentContentRequestId) return;
            selectedFolderHasChildren.value = Boolean(folderNode?.children?.length);
            const folderQueryParams = () => config.settings.showSubfolderFiles
              ? { searchAllSubfolders: folderPath }
              : { searchFolder: folderPath };
            const syncKey = `${album.id}:${folderId}:${folderPath}`;
            if (folderId > 0 && folderPath && lastSyncedAlbumFolder !== syncKey) {
              lastSyncedAlbumFolder = syncKey;
              // Debounce: if a sync is already in-flight for this folder, reuse it.
              const existing = pendingFolderSyncs.get(folderId);
              const syncPromise = existing ?? syncAlbumFolderMtimes(album.id, folderId, folderPath);
              if (!existing) pendingFolderSyncs.set(folderId, syncPromise);
              syncPromise.then(syncResult => {
                if (pendingFolderSyncs.get(folderId) === syncPromise) {
                  pendingFolderSyncs.delete(folderId);
                }
                if (
                  requestId !== currentContentRequestId ||
                  config.main.sidebarIndex !== SIDEBAR.ALBUM ||
                  libConfig.album.folderId !== folderId ||
                  libConfig.album.folderPath !== folderPath
                ) return;
                if (syncResult?.current_folder_synced) {
                  void refreshFolderSidebarCounts([folderPath]);
                  console.log(
                    `folder sync: ${syncResult.new_file_count} new, ${syncResult.updated_file_count} updated, ${syncResult.deleted_file_count} deleted, ${syncResult.rename_count || 0} renamed`
                  );
                  const visibleRange = { ...lastVisibleRange };
                  const refreshRequestId = ++currentContentRequestId;
                  if (pendingInitialSelectedIndex < 0) {
                    pendingInitialSelectedIndex = selectedItemIndex.value;
                    hasRestoredInitialSelection = false;
                  }
                  getFileList(folderQueryParams(), refreshRequestId).then(() => {
                    if (
                      refreshRequestId !== currentContentRequestId ||
                      visibleRange.start < 0 ||
                      visibleRange.end <= visibleRange.start
                    ) return;
                    fetchDataRange(visibleRange.start, visibleRange.end + 1);
                  });
                }
              }).catch(error => {
                if (pendingFolderSyncs.get(folderId) === syncPromise) {
                  pendingFolderSyncs.delete(folderId);
                }
                console.error('folder sync failed:', error);
              });
            }
            getFileList(folderQueryParams(), requestId);
          }
        } else {
          contentTitle.value = "";
        }
      });
    }
  }
  else if(newIndex === SIDEBAR.SMART_ALBUM) {
    const smartAlbumType = libConfig.smartAlbum.type;
    const smartAlbumId = libConfig.smartAlbum.id;
    if (smartAlbumType === 'custom' && smartAlbumId) {
      const smartAlbum = (libConfig.smartAlbums || []).find((item: any) => item.id === smartAlbumId);
      if (smartAlbum) {
        contentTitle.value = smartAlbum.name || '';
        getSmartFileList(smartAlbum, requestId);
      } else {
        contentTitle.value = "";
        showEmptyContent(requestId);
      }
    } else {
      contentTitle.value = "";
      showEmptyContent(requestId);
    }
  }
  else if(newIndex === SIDEBAR.SEARCH) {
    if (libConfig.search.searchText) {
      contentTitle.value = localeMsg.value.search.title + ' - ' + libConfig.search.searchText;
      getUnifiedSearchFileList(libConfig.search.searchText, requestId);
    } else {
      contentTitle.value = localeMsg.value.search.title;
      showEmptyContent(requestId);
    }
  }
  else if(newIndex === SIDEBAR.CALENDAR) {
    if(libConfig.calendar.year === null) {
      contentTitle.value = "";
      showEmptyContent(requestId);
    } else {
      if (libConfig.calendar.month === -1) {          // yearly
        contentTitle.value = formatDate(libConfig.calendar.year!, 1, 1, 'year');
      } else if (libConfig.calendar.date === -1) {    // monthly
        contentTitle.value = formatDate(libConfig.calendar.year!, libConfig.calendar.month!, 1, 'month');
      } else {                                    // daily
        contentTitle.value = formatDate(libConfig.calendar.year!, libConfig.calendar.month!, libConfig.calendar.date!, 'date_long');
      }
      const [startDate, endDate] = getCalendarDateRange(libConfig.calendar.year!, libConfig.calendar.month!, libConfig.calendar.date!);
      getFileList({ startDate, endDate }, requestId);
    }
  } 
  else if(newIndex === SIDEBAR.TAG) {
    if (libConfig.tag.id === null) {
      contentTitle.value = "";
      showEmptyContent(requestId);
    } else {
      getTagName(libConfig.tag.id).then(tagName => {
        if (requestId !== currentContentRequestId) return;
        if (tagName) {
          contentTitle.value = tagName;
          getFileList({ tagId: libConfig.tag.id || 0 }, requestId);
        } else {
          contentTitle.value = "";
          showEmptyContent(requestId);
        }
      });
    }
  }
  else if(newIndex === SIDEBAR.PERSON) {
    if (libConfig.person.id === null) {
      contentTitle.value = "";
      showEmptyContent(requestId);
    } else {
      contentTitle.value = libConfig.person.name || `${localeMsg.value.sidebar.people}`;
      getFileList({ personId: libConfig.person.id }, requestId);
    }
  }
  else if(newIndex === SIDEBAR.LOCATION) {
    if(libConfig.location.cc === null && libConfig.location.admin1 === null) {
      contentTitle.value = "";
      showEmptyContent(requestId);
    } else {
      const unknownLocation = localeMsg.value.search.unknown_location;
      const locationPath = [getCountryName(libConfig.location.cc, locale.value) || unknownLocation];
      if (libConfig.location.admin1) locationPath.push(libConfig.location.admin1);
      if (libConfig.location.name) locationPath.push(libConfig.location.name);
      contentTitle.value = locationPath.join(' > ');
      getFileList({ locationDepth: libConfig.location.name !== null ? 3 : libConfig.location.admin1 !== null ? 2 : 1, locationCc: libConfig.location.cc, locationAdmin1: libConfig.location.admin1 || '', locationName: libConfig.location.name || '' }, requestId);
    }
  }
  else if(newIndex === SIDEBAR.CAMERA) {
    if (!config.camera.isCamera) {
      const lensMake = (libConfig.camera as any).lensMake;
      const lensModel = (libConfig.camera as any).lensModel;
      if (lensMake === null) {
        contentTitle.value = "";
        showEmptyContent(requestId);
      } else if (lensModel) {
        contentTitle.value = `${lensMake} > ${lensModel}`;
        getFileList({ lensMake, lensModel }, requestId);
      } else {
        contentTitle.value = `${lensMake}`;
        getFileList({ lensMake }, requestId);
      }
    } else if(libConfig.camera.make === null) {
      contentTitle.value = "";
      showEmptyContent(requestId);
    } else {
      if(libConfig.camera.model) {
        contentTitle.value = `${libConfig.camera.make} > ${libConfig.camera.model}`;
        getFileList({ make: libConfig.camera.make, model: libConfig.camera.model }, requestId);
      } else {
        contentTitle.value = `${libConfig.camera.make}`;
        getFileList({ make: libConfig.camera.make }, requestId);
      } 
    }
  } 

  if(fileList.value.length === 0) {
    isLoading.value = false;
  }
}

// --- Similar Search Mode Logic ---
function enterSimilarSearchMode(file: any) {
  if (file.file_type !== 1 && file.file_type !== 3) {
    return;
  }

  // Increment request ID to cancel any previous thumbnail generation and reset queue
  invalidateThumbnailRequests();
  // 1. Backup current state
  if (tempViewMode.value === 'none') {
    backupState.value = createViewBackup();
  }

  // 2. Set mode
  tempViewMode.value = 'similar';
  showQuickView.value = false;
  
  // 3. Update Title to indicate context
  contentTitle.value = localeMsg.value.search.similar_images + ' - ' + file.name;

  // 4. Perform Search (reusing existing API call logic)
  const requestId = ++currentContentRequestId;
  showLoadingContent(requestId);
  
  // Reset scroll and selection
  scrollPosition.value = 0;
  selectedItemIndex.value = 0;
  if (gridViewRef.value) {
    gridViewRef.value.scrollToPosition(0);
  }
  
  getImageSearchFileList("", file.id, requestId);
}

// --- Person Search Mode Logic ---
async function enterPersonSearchMode(file: any) {
  if (!config.settings.face.enabled) {
    return;
  }
  if (!file || !file.id) {
    return;
  }

  // fetch faces
  const faces = await getFacesForFile(file.id);
  if (!faces || faces.length === 0) {
     toast.info(localeMsg.value.tooltip.not_found.recognized_person || "No recognized person found");
     return;
  }

  // Find first face with person_id
  const face = faces.find((f: any) => f.person_id && f.person_id > 0);
  if (!face) {
     toast.info(localeMsg.value.tooltip.not_found.recognized_person || "No recognized person found");
     return;
  }

  await enterPersonTempView(Number(face.person_id), face.person_name || '');
}

// Open a temporary view of all photos of a specific person. Used by both
// "find this person" and clicking a person name in the file info panel.
async function enterPersonTempView(personId: number, personName: string) {
  if (!config.settings.face.enabled || !personId || personId <= 0) return;

  // Increment request ID to cancel any previous thumbnail generation and reset queue
  invalidateThumbnailRequests();
  // 1. Backup current state
  if (tempViewMode.value === 'none') {
    backupState.value = createViewBackup();
  }

  // 2. Set mode
  tempViewMode.value = 'person';
  showQuickView.value = false;

  // 3. Update libConfig.person to reflect the selected person
  suppressPersonContextRefresh = true;
  libConfig.person.id = personId;
  libConfig.person.name = personName || null;
  await nextTick();
  suppressPersonContextRefresh = false;

  // 4. Update Title to indicate context
  contentTitle.value = personName || localeMsg.value.sidebar.people;

  // 5. Perform Search
  const requestId = ++currentContentRequestId;
  showLoadingContent(requestId);

  // Reset scroll and selection
  scrollPosition.value = 0;
  selectedItemIndex.value = 0;
  if (gridViewRef.value) {
    gridViewRef.value.scrollToPosition(0);
  }

  getFileList({ personId, searchFileType: 0 }, requestId);
}

// Click a person name in the file info panel → "find this person".
function handleNavigatePerson(payload: { personId: number; personName: string }) {
  void enterPersonTempView(Number(payload?.personId || 0), payload?.personName || '');
}

function enterAlbumPreviewMode(file: any, targetFolderPath?: string) {
  if (!file.album_id) return;
  const folderPath = targetFolderPath || getFolderPath(file.file_path);
  if (!folderPath) return;
  if (tempViewMode.value === 'album' && currentQueryParams.value.searchFolder === folderPath) return;

  // 1. Backup current state
  if (tempViewMode.value === 'none') {
    backupState.value = createViewBackup();
  }
  
  // Increment request ID to cancel any previous thumbnail generation and reset queue
  invalidateThumbnailRequests();
  // 2. Set mode
  tempViewMode.value = 'album';
  showQuickView.value = false;
  
  // 3. Update Title and Fetch Files
  getAlbum(file.album_id).then((album: any) => {
    if (album) {
      if(folderPath === album.path) { // current folder is root
        contentTitle.value = album.name;
      } else {
        contentTitle.value = formatFolderBreadcrumb(folderPath || "", album.path);
      };
    }
  });

  // 4. Fetch Files
  const requestId = ++currentContentRequestId;
  
  // Reset list for loading state
  clearContentRows();
  totalFileCount.value = 0;
  totalFileSize.value = 0;
  
  // Reset scroll and selection
  scrollPosition.value = 0;
  selectedItemIndex.value = 0;
  if (gridViewRef.value) {
    gridViewRef.value.scrollToPosition(0);
  }
  
  getFileList({ searchFolder: folderPath }, requestId);
}

function exitTempViewMode() {
  if (!backupState.value) return;

  const state = backupState.value;
  
  // 1. Restore State
  clearSelectionForFileListUpdate();
  for (const file of state.fileList) {
    if (file) file.isSelected = false;
  }
  // Keep thumbnails loaded in the temporary view when restoring its source list.
  fileList.value = preserveLoadedThumbnails(state.fileList);
  groupedModeActive.value = Boolean(state.groupedModeActive);
  groupedRows.value = state.groupedRows || [];
  totalRowCount.value = Number(state.totalRowCount || 0);
  groupedTimelineGroups.value = state.groupedTimelineGroups || [];
  folderGroupRoots.value = state.folderGroupRoots || [];
  groupMetaMap.clear();
  for (const [groupId, meta] of state.groupMetaEntries || []) {
    groupMetaMap.set(groupId, meta);
  }
  fileIdToGroupId.clear();
  for (const [fileId, groupId] of state.fileIdToGroupIdEntries || []) {
    fileIdToGroupId.set(fileId, groupId);
  }
  groupSelectedCountMap.value = {};
  groupSelectedSizeMap.value = {};
  totalFileCount.value = state.totalFileCount;
  totalFileSize.value = state.totalFileSize;
  contentTitle.value = state.contentTitle;
  selectedItemIndex.value = state.selectedItemIndex;
  scrollPosition.value = state.scrollPosition;
  timelineData.value = state.timelineData;
  currentQueryParams.value = state.currentQueryParams;
  currentQuerySource.value = state.currentQuerySource || 'query';
  currentSmartQueryParams.value = state.currentSmartQueryParams || null;
  currentCollectionId.value = state.currentCollectionId || null;
  currentSearchFileIds.value = [...(state.currentSearchFileIds || [])];
  // Increment request ID to cancel any previous thumbnail generation (from temp view)
  invalidateThumbnailRequests();
  if (tempViewMode.value === 'map' && isRealFileItem(fileList.value[selectedItemIndex.value])) {
    // The restored selection can be outside the grid viewport; the old request
    // was cancelled on entering or leaving the temporary view.
    void getFileListThumb([fileList.value[selectedItemIndex.value]], { viewportBound: false });
  }

  // 2. Reset Mode
  tempViewMode.value = 'none';
  showQuickView.value = false;
  backupState.value = null;

  // 3. Restore Scroll Position (need to wait for Vue to re-render the list)
  // Using nextTick or a small timeout
  setTimeout(() => {
    if (gridViewRef.value) {
      gridViewRef.value.scrollToPosition(state.scrollTop);
    }
  }, 0);
  
  // 4. Ensure the originally selected item is highlighted/visible logic is handled by the restored index
  updateSelectedImage(selectedItemIndex.value);
}

function handleTitleClick() {
  switch (tempViewMode.value) {
    case 'similar':
    case 'camera':
    case 'lens':
    case 'location':
      exitTempViewMode();
      break;
    case 'person':
      config.main.sidebarIndex = SIDEBAR.PERSON;
      break;
    case 'album':
      config.main.sidebarIndex = SIDEBAR.ALBUM;

      // Get first file to extract album info
      const file = fileList.value[0];
      if (!file || !file.album_id || !file.folder_id) return;
      
      const folderPath = getFolderPath(file.file_path);
      
      // Set libConfig.album to select this folder in Album tab
      libConfig.album.id = file.album_id;
      libConfig.album.folderId = file.folder_id;
      libConfig.album.folderPath = folderPath;
      libConfig.album.selected = false;
      
      // Emit event to trigger album expansion in AlbumList
      tauriEmit('expand-album-folder', { albumId: file.album_id, folderPath: folderPath });
      break;
    default:
      break;
  }

  exitTempViewMode();
}

// update file state after a save from either FileInfo or EditImage
const onFileSaved = async (success: boolean, payload: SavedFilePayload = {}) => {
  if (success) {
    if (payload.saveAsNew && payload.filePath) {
      uiStore.updateFileVersion(payload.filePath);
      clearPreviewPreloadCache(payload.filePath);
      const inserted = await indexAndInsertSavedFile(payload.filePath, payload.saveAsContext || null);
      if (!inserted) {
        await updateContent();
      } else {
        getCurrentQueryTimeLine().then(data => {
          timelineData.value = data;
        });
      }
      toast.success(localeMsg.value.tooltip.save_image.save_as_success || localeMsg.value.tooltip.save_image.success);
    } else {
      const savedFile = fileList.value[selectedItemIndex.value];
      if (savedFile?.file_path) {
        uiStore.updateFileVersion(savedFile.file_path);
        clearPreviewPreloadCache(savedFile.file_path);
      }
      if (savedFile && Number(savedFile.rotate || 0) !== 0) {
        savedFile.rotate = 0;
        refreshFileGeometryLayout();
        await setFileRotate(savedFile.id, 0);
        await syncFileMetaToImageViewer(savedFile.id, { rotate: 0 });
      }
      await updateFile(fileList.value[selectedItemIndex.value]);
      toast.success(localeMsg.value.tooltip.save_image.success);
    }
  } else {
    toast.error(localeMsg.value.tooltip.save_image.failed);
  }
}

const getClipboardFilePaths = (files: any[], limit = 10) => {
  const paths: string[] = [];
  const seenPaths = new Set<string>();
  let filesOnly = false;

  for (const file of files) {
    const groupPaths = getClipboardItemPaths(file, config.settings.groupRawJpegPairs);
    const uniqueGroupPaths = groupPaths.filter(path => !seenPaths.has(path));
    if (paths.length + uniqueGroupPaths.length > limit) continue;
    if (groupPaths.length === 2) filesOnly = true;
    for (const path of uniqueGroupPaths) {
      seenPaths.add(path);
      paths.push(path);
    }
  }

  return { paths, filesOnly };
};

async function clickCopyFilePaths() {
  try {
    const files = selectMode.value
      ? await getActionableSelectedItemsForAction()
      : [fileList.value[selectedItemIndex.value]];
    if (!files) return;
    const count = await copyFilePaths(files, config.settings.groupRawJpegPairs);
    if (count > 0) {
      toast.success(t('file_info.paths_copied', { count }));
    }
  } catch (error) {
    console.error('Failed to copy file paths:', error);
    toast.error(t('file_info.copy_path_failed'));
  }
}

const clickCopyImages = async (fallbackFile?: any) => {
  if (isProcessing.value) return;
  isProcessing.value = true;

  let copiedCount = 0;
  let requestedCount = 0;
  let cancelled = false;
  let filePaths: string[] = [];
  let filesOnly = false;
  try {
    if (selectMode.value && selectedCount.value > 0) {
      requestedCount = selectedCount.value;
      const selectedItems = await getSelectedItemsForClipboard();
      if (!selectedItems) {
        cancelled = true;
        return;
      }
      if (selectedItems.some(isOriginalStorageUnavailable)) {
        cancelled = true;
        toast.warning(t('offline.requires_original'));
        return;
      }
      ({ paths: filePaths, filesOnly } = getClipboardFilePaths(selectedItems, CLIPBOARD_SELECTION_LIMIT * 2));
    } else if (fallbackFile) {
      if (isOriginalStorageUnavailable(fallbackFile)) {
        cancelled = true;
        toast.warning(t('offline.requires_original'));
        return;
      }
      ({ paths: filePaths, filesOnly } = getClipboardFilePaths([fallbackFile]));
      requestedCount = filePaths.length;
    }
    if (filePaths.length === 0) {
      cancelled = true;
      return;
    }
    const available = await Promise.all(filePaths.map(path => checkFileAccessibility(path)));
    if (available.some(value => !value)) {
      cancelled = true;
      toast.warning(t('offline.requires_original'));
      return;
    }
    copiedCount = Number(await copyImages(filePaths, filesOnly)) || 0;
  } catch (error) {
    console.error('Failed to copy files to clipboard:', error);
  } finally {
    isProcessing.value = false;
    if (cancelled) {
      return;
    } else if (copiedCount > 0) {
      toast.success(t('tooltip.copy_image.success', { count: copiedCount.toLocaleString() }));
      if (requestedCount > CLIPBOARD_SELECTION_LIMIT) {
        toast.warning(t('tooltip.copy_image.limit', { count: CLIPBOARD_SELECTION_LIMIT }));
      }
    } else {
      toast.error(localeMsg.value.tooltip.copy_image.failed);
    }
  }
}

const appPathForMediaKind = (kind: 'image' | 'video') =>
  String(config.defaultExternalApp(kind)?.path || '');

const launchInExternalApp = async (paths: string[], appPath: string) => {
  try {
    await openFilesWithApp(paths, appPath);
  } catch (error) {
    console.error('Failed to open external app:', error);
    toast.error(String(error).includes('File is online-only') ? t('offline.requires_original') : t('tooltip.open_external.failed'));
  }
};

const confirmExternalOpen = () => {
  const pending = pendingExternalOpen.value;
  showExternalOpenWarningMsgbox.value = false;
  pendingExternalOpen.value = null;
  if (pending) void launchInExternalApp(pending.paths, pending.appPath);
};

const cancelExternalOpen = () => {
  showExternalOpenWarningMsgbox.value = false;
  pendingExternalOpen.value = null;
};

const openInExternalApp = async (appId?: string) => {
  const items = selectMode.value
    ? (selectedCount.value > 0 ? await getActionableSelectedItemsForAction() : [])
    : [fileList.value[selectedItemIndex.value]].filter(Boolean);
  if (!items || items.length === 0 || !await requireOriginalFiles(items)) return;

  const kind = getMediaKind(items);
  if (kind === 'empty') return;
  if (kind === 'mixed') {
    toast.warning(t('tooltip.open_external.mixed_selection'));
    return;
  }

  const appPath = appId
    ? String(config.externalAppsFor(kind).find((app: any) => app.id === appId)?.path || '')
    : appPathForMediaKind(kind);
  if (!appPath) {
    toast.warning(t('tooltip.open_external.no_app'));
    return;
  }

  const paths = items.map((item: any) => item.file_path).filter(Boolean);
  if (paths.length === 0) return;

  if (paths.length > EXTERNAL_OPEN_WARNING_THRESHOLD) {
    pendingExternalOpen.value = { paths, appPath };
    showExternalOpenWarningMsgbox.value = true;
    return;
  }

  await launchInExternalApp(paths, appPath);
}

const onRenameFile = async (newName: string) => {
  if (!await requireCurrentOriginals()) return;
  if(selectedItemIndex.value >= 0) {
    const file = fileList.value[selectedItemIndex.value];
    const fileName = combineFileName(newName, renamingFileName.value.ext ?? '');
    if (fileName === file.name) {
      showRenameMsgbox.value = false;
      return;
    }
    let newFilePath;
    try {
      newFilePath = await renameFile(file.id, file.file_path, fileName);
    } catch (error) {
      errorMessage.value = `${localeMsg.value.msgbox.rename_file.error}: ${String(error)}`;
      return;
    }
    if(newFilePath) {
      console.log('onRenameFile:', newFilePath);
      file.name = fileName;
      file.file_path = newFilePath;
      showRenameMsgbox.value = false;
      errorMessage.value = '';
    } else {
      errorMessage.value = localeMsg.value.msgbox.rename_file.error;
    }
  }
}

const refreshAffectedAlbums = async (albumIds: Array<number | null | undefined>, refreshCounts = false) => {
  const libraryId = libConfig._libraryId;
  const uniqueAlbumIds = Array.from(
    new Set(
      albumIds
        .map((id) => Number(id || 0))
        .filter((id) => id > 0),
    ),
  );

  if (uniqueAlbumIds.length === 0) return;

  const albums = (
    await Promise.all(uniqueAlbumIds.map((albumId) => recountAlbum(albumId)))
  ).filter(Boolean);

  if (albums.length > 0 && libConfig._libraryId === libraryId) {
    await tauriEmit('albums-refreshed', { albums, refreshFolders: false, refreshCounts });
  }
};

const refreshLibraryTotalCount = async () => {
  await tauriEmit('library-total-refreshed', { source: 'content' });
};

function rebuildSelectionAfterListMutation(selectedIds: Set<number>) {
  let remainingCount = 0;
  let remainingSize = 0;
  selectedFileIds.clear();
  for (const file of fileList.value) {
    // Rows that are not loaded yet are null slots.
    if (!file) continue;
    const selected = isRealFileItem(file) && selectedIds.has(Number(file.id));
    file.isSelected = selected;
    if (selected) {
      selectedFileIds.add(Number(file.id));
      remainingCount++;
      remainingSize += getMediaItemSize(file);
    }
  }
  recomputeLoadedGroupSelectedCounts();
  selectedCount.value = remainingCount;
  selectedSize.value = remainingCount === totalFileCount.value ? totalFileSize.value : remainingSize;
  syncSelectionVersions();

  if (remainingCount === 0) {
    selectMode.value = false;
    lastSelectedIndex.value = -1;
    keyboardSelectionAnchorIndex.value = -1;
  }
}

const onMoveTo = async () => {
  if (!await requireCurrentOriginals()) return;
  const affectedAlbumIds = new Set<number>();
  const affectedFolderPaths = new Set<string>();
  const destPath = String(libConfig.destFolder.folderPath || '');
  const destAlbumId = Number(libConfig.destFolder.albumId || 0);
  const destLabel = getFolderName(destPath) || destPath;
  let successCount = 0;

  // Resolve destination folder ID: when the user selects an album root (not a
  // subfolder), destFolder.folderId is null. Ensure the root folder record
  // exists in afolders so that moved files keep a valid folder_id.
  let destFolderId = Number(libConfig.destFolder.folderId || 0);
  if (destFolderId <= 0 && destPath) {
    if (destAlbumId > 0) {
      const resolved = await selectFolder(destAlbumId, destPath);
      if (resolved?.id) {
        destFolderId = resolved.id;
      }
    }
  }

  if (selectMode.value && selectedCount.value > 0) {    // multi-select mode
    const sourceLabel = t('toolbar.filter.select_count', { count: selectedCount.value.toLocaleString() });
    const items = await getActionableSelectedItemsForAction();
    if (!items) return;
    if (!await confirmLargeBatch(items.length)) return;
    const moves = await withFileTransferBatch(async (batchId: number) => runWithKeyedConcurrency(
      items,
      item => getTransferDestinationKey(item),
      async item => {
        const movedFile = await moveFile(item.id, item.file_path, destFolderId, destPath, 'keep_both', batchId);
        return { item, movedFile };
      },
    ));
    const successfulMoves = moves.flatMap(result =>
      result.status === 'fulfilled' && result.value.movedFile ? [result.value] : [],
    );
    const successIds = successfulMoves.map(({ item }) => item.id);
    successfulMoves.forEach(({ item, movedFile }) => {
      affectedFolderPaths.add(getFolderPath(item.file_path));
      console.log('onMoveTo:', movedFile);
      affectedAlbumIds.add(Number(item.album_id || 0));
    });
    const failedCount = moves.filter(
      result => result.status === 'rejected' || !result.value.movedFile,
    ).length;
    if (successIds.length > 0) {
      successCount = successIds.length;
      const successIdSet = new Set(successIds);
      const remainingSelectedIds = new Set(
        items
          .filter(item => !successIdSet.has(item.id))
          .map(item => Number(item.id)),
      );
      const rowsBefore = fileList.value;
      const indexBefore = selectedItemIndex.value;
      fileList.value = fileList.value.filter((f) => !successIdSet.has(Number(f?.id)));
      totalFileCount.value = fileList.value.length;
      totalFileSize.value = fileList.value.reduce((total, file) => total + getMediaItemSize(file), 0);
      selectedItemIndex.value = indexAfterRemoval(rowsBefore, indexBefore, f => successIdSet.has(Number(f?.id)), fileList.value.length);
      rebuildSelectionAfterListMutation(remainingSelectedIds);
      toast.success(t('msgbox.move_to.success', { source: sourceLabel, dest: destLabel }));
    }
    if (failedCount > 0 && successCount > 0) {
      toast.error(t('msgbox.move_to.error', { source: sourceLabel, dest: destLabel }));
    }
  } 
  else if(selectedItemIndex.value >= 0) {               // single select mode
    const file = fileList.value[selectedItemIndex.value];
    const sourceLabel = file.name;
    const movedFile = await moveFile(file.id, file.file_path, destFolderId, destPath);
    if(movedFile) {
      affectedFolderPaths.add(getFolderPath(file.file_path));
      console.log('onMoveTo:', movedFile);
      affectedAlbumIds.add(Number(file.album_id || 0));
      removeFromFileList(selectedItemIndex.value);
      successCount = 1;
      toast.success(t('msgbox.move_to.success', { source: sourceLabel, dest: destLabel }));
    }
  }

  if (destAlbumId > 0) affectedAlbumIds.add(destAlbumId);
  if (successCount > 0) await refreshFolderSidebarCounts([...affectedFolderPaths, destPath]);
  await refreshAffectedAlbums(Array.from(affectedAlbumIds));
  await refreshLibraryTotalCount();
  if (successCount > 0 && (groupedModeActive.value || effectiveGroupBy.value > 0)) {
    await updateContent(true);
  }

  if (successCount === 0) {
    const sourceLabel = selectMode.value
      ? t('toolbar.filter.select_count', { count: selectedCount.value.toLocaleString() })
      : (fileList.value[selectedItemIndex.value]?.name || '');
    toast.error(t('msgbox.move_to.error', { source: sourceLabel, dest: destLabel }));
  }

  showMoveTo.value = false;
}

const selectSystemDestination = async (title: string) => {
  const destination = await openDialog({
    title,
    multiple: false,
    directory: true,
  });
  return !destination || Array.isArray(destination) ? null : String(destination);
}

const requestFileConflict = (
  name: string,
  destination: string,
  showApplyAll: boolean,
  allowReplace = true,
): Promise<{ policy: FileConflictPolicy; applyAll: boolean }> => {
  fileConflictDialog.value = { show: true, name, destination, showApplyAll, allowReplace };
  return new Promise(resolve => {
    fileConflictResolver = resolve;
  });
}

const resolveFileConflict = (result: { policy: FileConflictPolicy; applyAll: boolean }) => {
  fileConflictDialog.value.show = false;
  fileConflictResolver?.(result);
  fileConflictResolver = null;
}

const resolveConflictPolicy = async (
  sourcePath: string,
  name: string,
  destPath: string,
  applyAllPolicy: FileConflictPolicy | null,
  showApplyAll: boolean,
  sameDestinationMeansSkip: boolean,
) => {
  const destinationPath = getFullPath(destPath, name);
  const isSamePath =
    normalizePathForCompare(sourcePath) === normalizePathForCompare(destinationPath);
  if (isSamePath && sameDestinationMeansSkip) {
    toast.info(t('msgbox.file_conflict.same_folder'));
    return { policy: 'skip' as FileConflictPolicy, applyAll: false };
  }
  if (!await checkFileExists(destinationPath)) {
    return { policy: 'keep_both' as FileConflictPolicy, applyAll: false };
  }
  if (applyAllPolicy && !(isSamePath && applyAllPolicy === 'replace')) {
    return { policy: applyAllPolicy, applyAll: true };
  }
  return requestFileConflict(name, destPath, showApplyAll, !isSamePath);
}

const getFilesForFolderAction = async () => {
  if (selectMode.value) {
    return selectedCount.value > 0 ? await getActionableSelectedItemsForAction() : [];
  }
  return selectedItemIndex.value >= 0 ? [fileList.value[selectedItemIndex.value]] : [];
}

const getTransferDestinationKey = (file: any) =>
  String(file?.name || getFolderName(file?.file_path || '')).normalize('NFC').toLowerCase();

const resolveLibraryDestination = async (destPath: string) => {
  const albums = await getAllAlbums();
  const album = Array.isArray(albums)
    ? albums.find(item => isWithinRootPath(destPath, item.path))
    : null;
  if (!album) return null;

  const folder = await selectFolder(album.id, destPath);
  return folder?.id ? { albumId: Number(album.id), folderId: Number(folder.id) } : null;
}

const onMoveToFolder = async () => {
  if (!await requireCurrentOriginals()) return;
  const files = await getFilesForFolderAction();
  if (!files || files.length === 0) return;

  const destPath = await selectSystemDestination(t('msgbox.move_to_folder.title'));
  if (!destPath) return;
  if (!await confirmLargeBatch(files.length)) return;

  const sourceLabel = selectMode.value
    ? t('toolbar.filter.select_count', { count: files.length.toLocaleString() })
    : (files[0]?.name || '');
  const libraryDestination = await resolveLibraryDestination(destPath);
  if (!libraryDestination) {
    const confirmed = await ask(
      t('msgbox.move_to_folder.warning', { source: sourceLabel, dest: destPath }),
      {
        title: t('msgbox.move_to_folder.confirm_title'),
        kind: 'warning',
        okLabel: t('msgbox.move_to_folder.ok'),
        cancelLabel: t('msgbox.cancel'),
      },
    );
    if (!confirmed) return;
  }

  const affectedAlbumIds = new Set<number>();
  let applyAllPolicy: FileConflictPolicy | null = null;
  const operations: Array<{ file: any; policy: FileConflictPolicy }> = [];
  for (const file of files) {
    if (!file?.file_path) continue;
    const conflict = await resolveConflictPolicy(
      file.file_path,
      file.name,
      destPath,
      applyAllPolicy,
      files.length > 1,
      true,
    );
    if (conflict.applyAll) applyAllPolicy = conflict.policy;
    if (conflict.policy === 'skip') continue;
    operations.push({ file, policy: conflict.policy });
  }
  const moveResults = await withFileTransferBatch(async (batchId: number) => runWithKeyedConcurrency(
    operations,
    ({ file }) => getTransferDestinationKey(file),
    async ({ file, policy }) => {
      const movedFile = libraryDestination
        ? await moveFile(file.id, file.file_path, libraryDestination.folderId, destPath, policy, batchId)
        : await moveFileOutsideLibrary(file.id, file.file_path, destPath, policy, batchId);
      if (!movedFile) throw new Error(`Failed to move ${file.file_path}`);
      return { file, movedFile };
    },
  ));
  const successfulMoves = moveResults.flatMap(result =>
    result.status === 'fulfilled' ? [result.value] : [],
  );
  const successIds = successfulMoves.map(({ file }) => file.id);
  successfulMoves.forEach(({ file }) => {
    affectedAlbumIds.add(Number(file.album_id || 0));
  });
  if (libraryDestination && successfulMoves.length > 0) {
    affectedAlbumIds.add(libraryDestination.albumId);
  }

  if (successIds.length > 0) {
    const successIdSet = new Set(successIds);
    const remainingSelectedIds = new Set(
      files
        .filter(file => !successIdSet.has(file.id))
        .map(file => Number(file.id)),
    );
    fileList.value = fileList.value.filter(file => !successIdSet.has(Number(file?.id)));
    totalFileCount.value = fileList.value.length;
    totalFileSize.value = fileList.value.reduce((total, file) => total + getMediaItemSize(file), 0);
    selectedItemIndex.value = fileList.value.length > 0
      ? Math.min(selectedItemIndex.value, fileList.value.length - 1)
      : -1;
    rebuildSelectionAfterListMutation(remainingSelectedIds);
    toast.success(t('msgbox.move_to_folder.success', { source: sourceLabel, dest: getFolderName(destPath) || destPath }));
    await refreshFolderSidebarCounts([
      ...successfulMoves.map(({ file }) => getFolderPath(file.file_path)),
      ...(libraryDestination ? [destPath] : []),
    ]);
    await refreshAffectedAlbums(Array.from(affectedAlbumIds));
    await refreshLibraryTotalCount();
    // Moving a file changes its grouping key (for example, folder grouping).
    // The flat list was updated optimistically above, but grouped rows and
    // group counts must be rebuilt from the current query result.
    if (groupedModeActive.value || effectiveGroupBy.value > 0) {
      await updateContent(true);
    }
  }
  if (moveResults.some(result => result.status === 'rejected')) {
    toast.error(t('msgbox.move_to_folder.error', { source: sourceLabel, dest: getFolderName(destPath) || destPath }));
  }
}

const onCopyToFolder = async () => {
  if (!await requireCurrentOriginals()) return;
  const destPath = await selectSystemDestination(t('msgbox.copy_to_folder.title'));
  if (!destPath) return;

  const files = await getFilesForFolderAction();
  if (!files || files.length === 0) return;
  if (!await confirmLargeBatch(files.length)) return;

  const libraryDestination = await resolveLibraryDestination(destPath);
  const destLabel = getFolderName(destPath) || destPath;
  const sourceLabel = selectMode.value
    ? t('toolbar.filter.select_count', { count: files.length.toLocaleString() })
    : (files[0]?.name || '');
  let applyAllPolicy: FileConflictPolicy | null = null;
  const operations: Array<{ file: any; policy: FileConflictPolicy }> = [];

  for (const file of files) {
    if (!file?.file_path) continue;
    const conflict = await resolveConflictPolicy(
      file.file_path,
      file.name,
      destPath,
      applyAllPolicy,
      files.length > 1,
      false,
    );
    if (conflict.applyAll) applyAllPolicy = conflict.policy;
    if (conflict.policy === 'skip') continue;
    operations.push({ file, policy: conflict.policy });
  }
  const copyResults = await withFileTransferBatch(async (batchId: number) => runWithKeyedConcurrency(
    operations,
    ({ file }) => getTransferDestinationKey(file),
    async ({ file, policy }) => {
      const copiedFile = await copyFile(file.file_path, destPath, policy, batchId);
      if (!copiedFile) throw new Error(`Failed to copy ${file.file_path}`);
      if (libraryDestination) {
        const indexedFile = await addFileToDb(libraryDestination.folderId, copiedFile);
        if (!indexedFile) {
          throw new CopyIndexError(`Copied but failed to index ${copiedFile}`);
        }
      }
      return { file, copiedFile };
    },
  ));
  const successCount = copyResults.filter(result => result.status === 'fulfilled').length;
  const indexFailureCount = copyResults.filter(
    result => result.status === 'rejected' && result.reason instanceof CopyIndexError,
  ).length;
  const copyFailureCount = copyResults.filter(
    result => result.status === 'rejected' && !(result.reason instanceof CopyIndexError),
  ).length;

  if (successCount > 0) {
    toast.success(t('msgbox.copy_to_folder.success', { source: sourceLabel, dest: destLabel }));
    if (libraryDestination) {
      await refreshFolderSidebarCounts([destPath]);
      await refreshAffectedAlbums([libraryDestination.albumId]);
      await refreshLibraryTotalCount();
      await tauriEmit('refresh-content');
    }
  }
  if (copyFailureCount > 0) {
    toast.error(t('msgbox.copy_to_folder.error', { source: sourceLabel, dest: destLabel }));
  }
  if (indexFailureCount > 0) {
    toast.error(t('msgbox.copy_to_folder.index_error', {
      count: indexFailureCount.toLocaleString(),
    }));
  }
}

async function handleDropUrls(
  urls: string[],
  resolvedDestination?: { albumId: number; folderId: number; folderPath: string },
) {
  const destination = resolvedDestination || await resolveCurrentAlbumImportDestination();
  if (!destination) return;
  const { albumId, folderId, folderPath } = destination;
  let imported = 0;
  for (const url of urls) {
    try {
      const file = await importUrl(url, folderId, folderPath);
      if (file) imported++;
    } catch (e) {
      console.error('Failed to import URL:', url, e);
    }
  }
  if (imported > 0) {
    await refreshImportedFiles(albumId, folderPath);
    toast.success(t('msgbox.drop_import.success', { count: imported }));
  } else {
    toast.warning(t('msgbox.drop_import.no_files'));
  }
}

const getDeleteFilesSuccessMessage = (count: number, permanently: boolean) =>
  permanently
    ? localeMsg.value.msgbox.permanent_delete.files_success.replace('{count}', count.toLocaleString())
    : localeMsg.value.msgbox.move_to_trash.files_success.replace('{count}', count.toLocaleString());
const getDeleteSuccessMessage = (count: number, permanently: boolean, fileName = '') =>
  count === 1
    ? t(permanently ? 'msgbox.permanent_delete.file_success' : 'msgbox.move_to_trash.file_success', { file: fileName })
    : getDeleteFilesSuccessMessage(count, permanently);

const getDeleteFilesErrorMessage = (permanently: boolean) =>
  permanently
    ? localeMsg.value.msgbox.permanent_delete.files_error
    : localeMsg.value.msgbox.move_to_trash.files_error;

const onTrashAllDuplicates = async () => {
  const libraryId = libConfig._libraryId;
  try {
    const permanently = deletePermanently.value;
    const result = await dedupDelete({ deleteAll: true, permanently, planToken: dedupDeletePreview.value?.token });
    if (libConfig._libraryId !== libraryId) return;
    const deletedCount = Number(result?.deletedCount || 0);
    const failedCount = Number(result?.failedCount || 0);

    if (deletedCount > 0) {
      await refreshFolderSidebarCounts(result?.affectedFolderPaths || []);
      await updateContent(true);
      await refreshLibraryTotalCount();
      await dedupPaneRef.value?.refreshGroups();
      toast.success(getDeleteFilesSuccessMessage(deletedCount, permanently));
    }
    if (failedCount > 0) {
      toast.error(getDeleteFilesErrorMessage(permanently));
    }
    if (deletedCount === 0 && failedCount === 0) {
      toast.warning(localeMsg.value.info_panel.dedup.no_removable_files);
    }
  } catch (error) {
    console.error('Failed to delete all removable duplicates:', error);
    toast.error(getDeleteFilesErrorMessage(deletePermanently.value));
  } finally {
    closeTrashMsgbox();
  }
};

// New selected index after files were removed: the file to the right of a deleted selected one
// (the last file when the removed one was last).
function indexAfterRemoval(oldList: any[], oldIndex: number, isRemoved: (file: any) => boolean, remainingLength: number) {
  if (remainingLength <= 0) return -1;
  let idx = 0;
  for (let i = 0; i < oldIndex && i < oldList.length; i++) if (!isRemoved(oldList[i])) idx++;
  return Math.max(0, Math.min(idx, remainingLength - 1));
}

// Grouped list: the deleted photos leave the list in place (the selection stays on the photo that takes their
// place) and the groups are rebuilt without clearing the list, so an open viewer never sees an empty or reset list.
async function removeDeletedGroupedRows(deleted: Set<number>, deletedFiles: any[]) {
  if (!groupedModeActive.value || isMapView.value || isLoading.value || tempViewMode.value !== 'none') return false;
  if (config.main.sidebarIndex === SIDEBAR.SEARCH) return false;
  const previousRows = fileList.value;
  const oldIndex = selectedItemIndex.value;
  const remaining = previousRows.filter(file => !deleted.has(Number(file?.id)));
  // Unloaded positions have no file IDs and cannot be shifted safely.
  if (previousRows.length - remaining.length !== deleted.size) return false;
  for (const file of deletedFiles) clearCachedThumbnailDataUrl(file.id, config.settings.thumbnailSize);
  fileInfoRevision.value++;
  for (const id of deleted) selectedFileIds.delete(id);
  fileList.value = remaining;
  totalFileCount.value = remaining.length;
  selectedItemIndex.value = indexAfterRemoval(previousRows, oldIndex, file => deleted.has(Number(file?.id)), remaining.length);
  await refreshGroupedRowsAfterDelete([...deleted]);
  return true;
}

function removeDeletedRows(deleted: Set<number>) {
  if (groupedModeActive.value || isMapView.value || isLoading.value) return false;
  const oldIndex = selectedItemIndex.value;
  const previousRows = fileList.value;
  let index = oldIndex;
  let removedSize = 0;
  const remaining = fileList.value.filter((file, position) => {
    if (!deleted.has(file?.id)) return true;
    if (position < oldIndex) index--;
    removedSize += getMediaItemSize(file);
    return false;
  });
  // Unloaded positions have no file IDs and cannot be shifted safely.
  if (fileList.value.length - remaining.length !== deleted.size) return false;
  const selectedIds = new Set([...selectedFileIds].filter(id => !deleted.has(id)));
  if (selectMode.value && remaining.filter(file => selectedIds.has(file?.id)).length !== selectedIds.size) return false;
  invalidateThumbnailRequests();
  const request = ++currentContentRequestId;
  countedFolderRequestId.value = request;
  visibleRangeSeqId++;
  const range = lastVisibleRange;
  lastVisibleRange = { start: -1, end: -1 };
  fileList.value = remaining;
  totalFileCount.value = Math.max(0, totalFileCount.value - deleted.size);
  totalFileSize.value = Math.max(0, totalFileSize.value - removedSize);
  selectedItemIndex.value = indexAfterRemoval(previousRows, oldIndex, file => deleted.has(file?.id), remaining.length);
  if (selectMode.value) {
    rebuildSelectionAfterListMutation(selectedIds);
    lastSelectedIndex.value = -1;
    keyboardSelectionAnchorIndex.value = -1;
  }
  refreshFileGeometryLayout();
  if (selectedItemIndex.value === oldIndex && oldIndex >= 0) {
    void updateSelectedImage(oldIndex);
    if (!suppressImageViewerSync) void syncSelectionToImageViewer(oldIndex);
  }
  if (isPendingFileItem(remaining[selectedItemIndex.value])) {
    void fetchDataRange(selectedItemIndex.value, selectedItemIndex.value + 1);
  }
  if (range.start >= 0 && remaining.length) {
    handleVisibleRangeUpdate({
      startIndex: Math.min(range.start, remaining.length - 1),
      endIndex: Math.min(range.end, remaining.length - 1),
    });
  }
  markDedupSourceUpdated(request);
  if (!isSearchLikeView.value && tempViewMode.value === 'none') {
    void getCurrentQueryTimeLine().then(data => {
      if (request === currentContentRequestId) timelineData.value = data;
    }).catch(error => console.error('Failed to refresh timeline after deletion:', error));
  }
  return true;
}

let viewerDeleteFileId = 0;   // the photo whose deletion was requested in the Image Viewer

// The reloaded list moves the selection to the photo next to the deleted one (async); the viewer is told afterwards,
// so the selection does not jump under the photo it was just asked to show.
async function waitForFocusRestored(timeoutMs = 4000) {
  const startedAt = Date.now();
  while ((pendingFocusedFileId || isRestoringFocusedFile) && Date.now() - startedAt < timeoutMs) {
    await new Promise(resolve => setTimeout(resolve, 50));
  }
}

async function waitForContentLoaded(timeoutMs = 15000) {
  const startedAt = Date.now();
  while ((!contentReady.value || isLoading.value) && Date.now() - startedAt < timeoutMs) {
    await new Promise(resolve => setTimeout(resolve, 50));
  }
}

async function executeFileDeletion(plan: NonNullable<typeof fileDeletePlan.value>) {
  const { files, libraryId, requestId } = plan;
  const permanently = deletePermanently.value;
  const isCurrent = () => libraryId === libConfig._libraryId && requestId === currentContentRequestId
    && !pendingScopeSelectionChange && !contentQueryRefreshPending;
  let retryPlan: typeof fileDeletePlan.value = null;
  try {
    if (!isCurrent()) {
      toast.warning(t('info_panel.selection_load_failed'));
      return;
    }
    // where the deleted photo was in the list: an open viewer goes on with the photo that takes its place
    const deletedPosition = files.length === 1
      ? fileList.value.findIndex(item => isRealFileItem(item) && Number(item.id) === Number(files[0].id))
      : -1;
    const fromViewer = files.length === 1 && viewerDeleteFileId > 0 && Number(files[0].id) === viewerDeleteFileId;
    viewerDeleteFileId = 0;
    const index = fromViewer && deletedPosition >= 0 ? deletedPosition : selectedItemIndex.value;
    const focused = fileList.value[index];
    const nearby = [fileList.value[index + 1], fileList.value[index - 1]].filter(isRealFileItem);
    const result = await batchDeleteFiles(
      files.map(file => ({ fileId: file.id, filePath: file.file_path })),
      permanently,
      {
        libraryId,
        scope: rawPairDeleteScope.value,
        companions: files.map(file => file.companion
          ? { fileId: file.companion.id, filePath: file.companion.file_path } : null),
      },
    );
    if (libraryId !== libConfig._libraryId) return;
    const deleted = new Set<number>(result.deletedFileIds);
    const compareFileCount = deleted.size ? removeDeletedFilesFromImageViewerSession([...deleted]) : 0;
    const applyToCurrentView = isCurrent();
    let retryRequest = requestId;
    if (deleted.size) {
      try {
        const updatedFiles = files.filter(file => deleted.has(file.id) || (file.companion && deleted.has(file.companion.id)));
        if (applyToCurrentView && updatedFiles.every(file => !file.companion) && removeDeletedRows(deleted)) {
          retryRequest = currentContentRequestId;
        } else if (applyToCurrentView && updatedFiles.every(file => !file.companion) && !selectMode.value
          && await removeDeletedGroupedRows(deleted, updatedFiles)) {
          retryRequest = currentContentRequestId;
        } else if (applyToCurrentView) {
          const focusedPair = updatedFiles.find(file => file.id === focused?.id);
          const survivor = focusedPair && (deleted.has(focusedPair.id) ? focusedPair.companion?.id : focusedPair.id);
          if (!selectMode.value) {
            pendingFocusedFileId = [survivor, focused?.id, ...nearby.map(file => file.id)]
              .find(id => id && !deleted.has(id)) ?? null;
          } else {
            for (const file of updatedFiles) {
              if (deleted.has(file.id) && selectedFileIds.delete(file.id)
                && file.companion && !deleted.has(file.companion.id)) {
                selectedFileIds.add(file.companion.id);
              }
            }
          }
          for (const file of updatedFiles) clearCachedThumbnailDataUrl(file.id, config.settings.thumbnailSize);
          fileInfoRevision.value++;
          const refresh = updateContent(true);
          retryRequest = currentContentRequestId;
          await refresh;
          // updateContent returns before the list is loaded (the list is empty until then): the viewer is told the
          // count of the photos only when the reloaded list is there, else it would show "No files found".
          await waitForContentLoaded();
          await waitForFocusRestored();
        }
        await refreshFolderSidebarCounts(updatedFiles.map(file => getFolderPath(file.file_path)));
        await refreshAffectedAlbums([...new Set(updatedFiles.map(file => Number(file.album_id || 0)))]);
        await refreshLibraryTotalCount();
        if (isDedupPanelOpen.value) await dedupPaneRef.value?.refreshGroups();
      } catch (error) {
        // The files are already deleted; a refresh failure must not turn the
        // operation into a misleading delete failure.
        console.error('Failed to refresh after file deletion:', error);
      }
      const deletedItem = files.find(file => deleted.has(file.id) || (file.companion && deleted.has(file.companion.id)));
      const deletedName = deletedItem && deleted.has(deletedItem.id)
        ? deletedItem.name
        : deletedItem?.companion?.file_path.split(/[/\\]/).pop() || '';
      toast.success(getDeleteSuccessMessage(deleted.size, permanently, deletedName));
      void tauriEmit('files-deleted', {
        source: 'content', fileIds: [...deleted], compareFileCount,
        fileCount: fileList.value.length, selectedIndex: selectedItemIndex.value,
        showIndex: deletedPosition >= 0 && fileList.value.length > 0
          ? Math.min(deletedPosition, fileList.value.length - 1) : -1,
      });
    }
    const failed = new Set<number>(result.trashFailedFileIds ?? []);
    if (!permanently && failed.size && applyToCurrentView
      && libraryId === libConfig._libraryId && retryRequest === currentContentRequestId) {
      const retryFiles: FileDeleteItem[] = [];
      for (const file of files) {
        if (failed.has(file.id)) retryFiles.push({ ...file, rawPair: false, companion: undefined });
        if (file.companion && failed.has(file.companion.id)) {
          retryFiles.push({
            ...file.companion, name: file.companion.file_path.split(/[/\\]/).pop() || file.companion.file_path,
            album_id: file.album_id, rawPair: false,
          });
        }
      }
      if (retryFiles.length) retryPlan = { libraryId, requestId: retryRequest, files: retryFiles, trashUnavailable: true };
    }
    const failedCount = result.failedCount - (retryPlan ? failed.size : 0);
    if (failedCount > 0) toast.error(t('msgbox.raw_pair_delete.failed', failedCount));
  } catch (error) {
    console.error('Failed to delete files:', error);
    if (String(error).startsWith('original_unavailable:')) toast.warning(t('offline.requires_original'));
    else toast.error(getDeleteFilesErrorMessage(permanently));
  } finally {
    closeTrashMsgbox();
    if (retryPlan) {
      deletePermanently.value = true;
      rawPairDeleteScope.value = 'both';
      showFileDeleteConfirmation(retryPlan);
    }
  }
}

const handleTrashMsgboxOk = async () => {
  if (isTrashDeleting.value) return;
  if (dedupDeletePreviewContext && (
    dedupDeletePreviewContext.libraryId !== libConfig._libraryId ||
    dedupDeletePreviewContext.scanKey !== similarScanKey.value
  )) {
    closeTrashMsgbox();
    return;
  }
  isTrashDeleting.value = true;
  try {
    if (fileDeletePlan.value) {
      await executeFileDeletion(fileDeletePlan.value);
    } else if (isDedupBulkTrash.value) {
      await onTrashAllDuplicates();
    } else {
      await onTrashDedupFiles();
    }
  } finally {
    isTrashDeleting.value = false;
  }
};

const onTrashDedupFiles = async (retryToken?: string) => {
  if (!dedupDeleteFileIds.value.length) return;
  const permanently = deletePermanently.value;
  const deletedFileIds: number[] = [];
  const affectedAlbumIds = new Set<number>();
  const affectedFolderPaths = new Set<string>();
  const recordDeletedFile = (file: any) => {
    affectedAlbumIds.add(Number(file.album_id || 0));
    affectedFolderPaths.add(getFolderPath(file.file_path));
    if (selectedFileIds.delete(Number(file.id))) {
      file.isSelected = false;
      applySelectionDelta(file, -1);
    }
  };
  let failedDeleteCount = 0;
  let otherFailureCount = 0;
  pendingTrashFailedItems.value = [];
  pendingTrashFailedDedupGroupKey.value = '';
  pendingDedupRetryPreview.value = null;
  pendingTrashFailedOtherFailureCount.value = 0;
  const shouldUpdateDedup =
    isDedupPanelOpen.value &&
    !!dedupTrashGroupKey.value;
  const isSimilarDedupTrash = dedupTrashGroupKey.value.startsWith('similar:');
  const currentDedupGroupId = Number(
    isSimilarDedupTrash
      ? dedupTrashGroupKey.value.slice('similar:'.length)
      : dedupTrashGroupKey.value,
  );
  try {
    if (dedupDeleteFileIds.value.length > 0) {
      const ids = [...dedupDeleteFileIds.value];
      // Selected IDs can include virtual rows whose file metadata is not
      // loaded. Capture only those missing records before deleting them.
      const deleteRequestId = currentContentRequestId;
      const candidateIds = new Set(ids.map(Number));
      const filesToRecord = new Map(fileList.value
        .filter(file => candidateIds.has(Number(file?.id)))
        .map(file => [Number(file.id), file]));
      const missingIds = ids.filter(id => (isSimilarDedupTrash || selectedFileIds.has(Number(id))) && !filesToRecord.has(Number(id)));
      for (let i = 0; i < missingIds.length; i += 500) {
        const files = await getFilesByIds(missingIds.slice(i, i + 500));
        if (deleteRequestId !== currentContentRequestId) return;
        if (!Array.isArray(files)) throw new Error('Failed to load selected files before deletion');
        for (const file of files) filesToRecord.set(Number(file.id), file);
      }
      const result = await dedupDelete({
        fileIds: ids,
        similarGroupId: isSimilarDedupTrash ? currentDedupGroupId : null,
        permanently,
        planToken: retryToken ?? dedupDeletePreview.value?.token,
      });
      if (result !== undefined) {
        for (const path of result?.affectedFolderPaths || []) affectedFolderPaths.add(path);
        const resultDeletedIds = Array.isArray(result?.deletedFileIds)
          ? result.deletedFileIds.map((id: any) => Number(id)).filter((id: number) => id > 0)
          : [];
        const trashFailedIdSet = new Set(
          Array.isArray(result?.trashFailedFileIds)
            ? result.trashFailedFileIds.map((id: any) => Number(id)).filter((id: number) => id > 0)
            : [],
        );
        deletedFileIds.push(...resultDeletedIds);
        const deletedIdSet = new Set(deletedFileIds);
        for (const id of deletedIdSet) {
          const file = filesToRecord.get(id);
          if (file) recordDeletedFile(file);
        }
        failedDeleteCount = Number(result?.failedCount || 0);
        if (trashFailedIdSet.size > 0) {
          const retryItems = isSimilarDedupTrash ? [...filesToRecord.values()] : getFileItemsByIds(ids);
          const failedItems = retryItems.filter(item => trashFailedIdSet.has(Number(item.id)));
          if (failedItems.length > 0) {
            try {
              const retry = await dedupDelete({
                fileIds: failedItems.map(item => Number(item.id)),
                similarGroupId: isSimilarDedupTrash ? currentDedupGroupId : null,
                preview: true,
              });
              if (retry?.preview?.itemCount === failedItems.length) {
                pendingDedupRetryPreview.value = retry.preview;
                pendingTrashFailedDedupGroupKey.value = dedupTrashGroupKey.value;
                pendingTrashFailedItems.value = failedItems;
                otherFailureCount = Math.max(0, failedDeleteCount - failedItems.length);
                pendingTrashFailedOtherFailureCount.value = otherFailureCount;
              }
            } catch (error) {
              console.error('Failed to preview dedup deletion retry:', error);
            }
          }
        }
        if (deletedFileIds.length === 0) {
          failedDeleteCount = Math.max(1, failedDeleteCount);
        }
      } else {
        throw new Error(`Failed to ${permanently ? 'permanently delete' : 'trash'} dedup files`);
      }

      if (failedDeleteCount > 0 && deletedFileIds.length === 0 && pendingTrashFailedItems.value.length === 0) {
        throw new Error(`Failed to ${permanently ? 'permanently delete' : 'trash'} dedup files`);
      }

      const deletedIdSet = new Set(deletedFileIds);
      const rowsBefore = fileList.value;
      const indexBefore = selectedItemIndex.value;
      fileList.value = fileList.value.filter((f) => !deletedIdSet.has(Number(f?.id)));
      totalFileCount.value = fileList.value.length;
      totalFileSize.value = fileList.value.reduce((total, file) => total + getMediaItemSize(file), 0);
      selectedItemIndex.value = indexAfterRemoval(rowsBefore, indexBefore, f => deletedIdSet.has(Number(f?.id)), fileList.value.length);
    }
    await refreshGroupedRowsAfterDelete(deletedFileIds);
    await refreshFolderSidebarCounts([...affectedFolderPaths]);
    await refreshAffectedAlbums(Array.from(affectedAlbumIds));
    await refreshLibraryTotalCount();

    // Search results keep their relevance order and never use date groups.
    if (isSearchLikeView.value || tempViewMode.value === 'similar') {
      timelineData.value = [];
    } else {
      getCurrentQueryTimeLine().then(data => {
        timelineData.value = data;
      });
    }

    if (deletedFileIds.length > 0) {
      const compareFileCount = removeDeletedFilesFromImageViewerSession(deletedFileIds);
      tauriEmit('files-deleted', {
        source: 'content',
        fileIds: deletedFileIds,
        fileCount: fileList.value.length,
        compareFileCount,
        selectedIndex: selectedItemIndex.value,
      });
    }

    if ((selectMode.value || isDedupTrash.value) && deletedFileIds.length > 0) {
      toast.success(
        getDeleteFilesSuccessMessage(deletedFileIds.length, permanently)
      );
    }

    if (failedDeleteCount > 0) {
      if (!permanently && pendingTrashFailedItems.value.length > 0) {
        if (pendingTrashFailedOtherFailureCount.value > 0) {
          toast.error(getDeleteFilesErrorMessage(permanently));
        }
        showTrashFailedMsgbox.value = true;
      } else {
        toast.error(getDeleteFilesErrorMessage(permanently));
      }
    }

    closeTrashMsgbox();
    updateSelectedImage(selectedItemIndex.value);

    if (shouldUpdateDedup && deletedFileIds.length > 0) {
      if (isSimilarDedupTrash) {
        dedupPaneRef.value?.applyDeletedSimilarFiles(currentDedupGroupId, deletedFileIds);
      } else {
        dedupPaneRef.value?.applyDeletedFiles(currentDedupGroupId, deletedFileIds);
      }
    }
  } catch (error) {
    console.error(`Failed to ${permanently ? 'permanently delete' : 'trash'} file(s):`, error);
    if (String(error).startsWith('dedup_plan_changed:')) {
      closeTrashMsgbox();
      toast.error(getDeleteFilesErrorMessage(permanently));
      return;
    }
    if (String(error).startsWith('original_unavailable:')) {
      closeTrashMsgbox();
      toast.warning(t('offline.requires_original'));
      return;
    }
    if (!permanently && pendingTrashFailedItems.value.length > 0) {
      if (pendingTrashFailedOtherFailureCount.value > 0) {
        toast.error(getDeleteFilesErrorMessage(permanently));
      }
      showTrashMsgbox.value = false;
      showTrashFailedMsgbox.value = true;
      return;
    }
    toast.error(getDeleteFilesErrorMessage(permanently));
  }
}

// remove an file item from the list and update the selected item index
function removeFromFileList(index: number = 0) {
  // remove file from list
  fileList.value.splice(index, 1);
  
  // update total file count and size
  totalFileCount.value = fileList.value.length;
  totalFileSize.value = fileList.value.reduce((total, file) => total + getMediaItemSize(file), 0);
  
  // update selected item index (ensure it's always a valid number)
  if (fileList.value.length > 0) {
    // after deleting, select the file to the right of the removed one
    selectedItemIndex.value = Math.max(0, Math.min(index, fileList.value.length - 1));
  } else {
    selectedItemIndex.value = -1;
  }
}

async function refreshGroupedRowsAfterDelete(fileIds: number[]) {
  if (!groupedModeActive.value || fileIds.length === 0) return;

  // Search builds its filename and visual-match groups client-side. The generic
  // grouping query deliberately excludes Search, so rebuild the unified result
  // after a deletion instead of resetting those groups.
  if (config.main.sidebarIndex === SIDEBAR.SEARCH && libConfig.search.searchText) {
    await getUnifiedSearchFileList(libConfig.search.searchText, currentContentRequestId);
    return;
  }

  pendingRestoreScrollTop.value = gridViewRef.value?.getScrollTop() ?? null;
  await initializeGroupedFileList(currentContentRequestId);
}

const changeVideoThumbnailFromPanel = async (file: any) => {
  if (!await requireOriginalFiles([file])) return;
  const libraryId = libConfig._libraryId;
  const thumb = await changeVideoThumbnail(libraryId, file.id, getNextVideoThumbnailRefreshPercent(file));
  if (libraryId !== libConfig._libraryId) return;
  if (!thumb || thumb.error_code !== 0) throw new Error('Thumbnail generation failed');
  clearCachedThumbnailDataUrl(file.id, config.settings.thumbnailSize);
  const target = fileList.value.find(item => item.id === file.id) || file;
  target.thumbnail = getThumbnailDataUrl(thumb, thumbnailPlaceholder, true, config.settings.thumbnailSize, Number(file.modified_at || 0));
};

// Refresh panel data without reloading whichever image is selected after the await.
const refreshFileInfoFromPanel = async (file: any) => {
  const libraryId = libConfig._libraryId;
  const fileId = Number(file.id);
  const result = await refreshFileInfo(libraryId, fileId);
  if (libraryId !== libConfig._libraryId || Number(file.id) !== fileId) return;
  if (!result?.file) throw new Error('File info refresh failed');
  Object.assign(file, result.file);
  refreshFileGeometryLayout();
  const message = [result.warning, result.error].filter(Boolean).join('; ');
  if (result.error) toast.error(message);
  else if (result.warning) toast.warning(message);
  fileInfoRevision.value++;
  void tauriEmit('tags-changed');
  if (!result.skipped) await getFileListThumb([file], { bustCache: true, viewportBound: false });
};

// update the file info from the file; isRefresh = "Refresh file info" menu action
const updateFile = async (file: any, isRefresh = false) => {
  if (!file || (!isRefresh && !await requireOriginalFiles([file]))) return;
  try {
    // The refresh command leaves an unchanged cloud-only file unread, so skip
    // the forced thumbnail and image reload that would download it.
    const refreshed = isRefresh ? await refreshFileInfo(libConfig._libraryId, file.id) : null;
    const refreshMessage = [refreshed?.warning, refreshed?.error].filter(Boolean).join('; ');
    if (refreshed?.skipped) {
      if (refreshed.file) Object.assign(file, refreshed.file);
      refreshFileGeometryLayout();
      fileInfoRevision.value++;
      void tauriEmit('tags-changed');
      if (refreshed?.error) toast.error(refreshMessage);
      else if (refreshed?.warning) toast.warning(refreshMessage);
      else toast.success(localeMsg.value.tooltip.update_image.success);
      return;
    }
    const updatedFile = isRefresh ? refreshed?.file : await updateFileInfo(file.id, file.file_path);
    if (updatedFile) {
      Object.assign(file, updatedFile);
      refreshFileGeometryLayout();
      if (isRefresh) { fileInfoRevision.value++; void tauriEmit('tags-changed'); }
      if (isRefresh) await getFileListThumb([file], { bustCache: true, viewportBound: false });
      else await updateThumbForFile(file);
      await updateSelectedImage(selectedItemIndex.value);

      // Force Image.vue to reload the saved image by briefly nullifying file_path
      // to trigger its filePath watcher (since the path itself hasn't changed, only the version)
      const savedPath = file.file_path;
      file.file_path = '';
      await nextTick();
      file.file_path = savedPath;

      // Clear CSS filter adjustments after image reload is triggered
      uiStore.clearActiveAdjustments();

      if (isRefresh) {
        if (refreshed?.error) toast.error(refreshMessage);
        else if (refreshed?.warning) toast.warning(refreshMessage);
        else toast.success(localeMsg.value.tooltip.update_image.success);
      }
    } else if (isRefresh) {
      toast.error(localeMsg.value.tooltip.update_image.failed);
    }
  } catch (err) {
    console.error('Failed to update file info:', err);
    if (isRefresh) {
      toast.error(localeMsg.value.tooltip.update_image.failed);
    }
  }
}

// force-update the thumbnail for the file
const VIDEO_THUMB_REFRESH_PERCENTS = [50, 90, 10];
const videoThumbRefreshIndex = new Map<number, number>();
const VIDEO_THUMB_REFRESH_MAP_MAX = 1000;

function getNextVideoThumbnailRefreshPercent(file: any) {
  if (file?.file_type !== 2 || !file?.id) return null;
  const fileId = Number(file.id);
  const currentIndex = videoThumbRefreshIndex.get(fileId) ?? 0;
  const percent = VIDEO_THUMB_REFRESH_PERCENTS[currentIndex % VIDEO_THUMB_REFRESH_PERCENTS.length];
  videoThumbRefreshIndex.set(fileId, (currentIndex + 1) % VIDEO_THUMB_REFRESH_PERCENTS.length);
  // Evict oldest entries when the map grows too large
  if (videoThumbRefreshIndex.size > VIDEO_THUMB_REFRESH_MAP_MAX) {
    const first = videoThumbRefreshIndex.keys().next().value;
    if (first !== undefined) videoThumbRefreshIndex.delete(first);
  }
  return percent;
}

const updateThumbForFile = async (file: any) => {
  file.rawThumbnailStale = true;
  clearCachedThumbnailDataUrl(file.id, config.settings.thumbnailSize);
  const thumb = await getFileThumb(
    file.id,
    file.file_path,
    file.file_type,
    file.e_orientation || 0,
    config.settings.thumbnailSize,
    true,
    getNextVideoThumbnailRefreshPercent(file),
    file.album_id || 0,
  );
  if (thumb) {
    if (thumb.error_code === 0) {
      file.thumbnail = getThumbnailDataUrl(thumb, thumbnailPlaceholder, true, config.settings.thumbnailSize, Number(file.modified_at || 0));
      file.rawThumbnailStale = false;
    } else if (thumb.error_code === 1) {
      file.rawThumbnailStale = false;
      file.thumbnail = thumbnailPlaceholder;
    }
  }
}

const syncFileMetaToImageViewer = async (fileId: number, changes: Record<string, any>) => {
  if (!fileId || !changes || Object.keys(changes).length === 0) return;
  tauriEmit('message-from-content', {
    message: 'update-file-meta',
    fileId,
    changes,
  });
};

function handleDedupCullingStatusUpdated(fileId: number, cullingFlag: number) {
  const file = fileList.value.find(item => Number(item.id) === Number(fileId));
  if (file) file.culling_flag = cullingFlag;
  void syncFileMetaToImageViewer(fileId, { culling_flag: cullingFlag });
  void tauriEmit('culling-status-updated', { fileIds: [fileId], cullingFlag });
}

type SavedFilePayload = {
  saveAsNew?: boolean;
  filePath?: string;
  saveAsContext?: SaveAsContext | null;
};

const insertIndexedFileIntoList = async (indexedFile: any) => {
  if (groupedModeActive.value) return false;
  const position = await getCurrentQueryFilePosition(indexedFile.id);
  if (position === null || position < 0) {
    return false;
  }

  const nextFile = {
    ...indexedFile,
    isSelected: false,
    rotate: indexedFile.rotate || 0,
  };

  const existingIndex = fileList.value.findIndex((file: any) => {
    const sameId = Number(file?.id || 0) === Number(indexedFile.id || 0);
    const samePath = file?.file_path && indexedFile.file_path && file.file_path === indexedFile.file_path;
    return sameId || samePath;
  });

  if (existingIndex >= 0) {
    const previousSize = getMediaItemSize(fileList.value[existingIndex]);
    fileList.value.splice(existingIndex, 1, nextFile);
    totalFileSize.value += getMediaItemSize(nextFile) - previousSize;
    selectedItemIndex.value = existingIndex;
    markDedupSourceUpdated(currentContentRequestId);

    await nextTick();
    const updatedFile = fileList.value[existingIndex];
    if (!updatedFile) {
      return false;
    }
    await updateThumbForFile(updatedFile);
    updateSelectedImage(existingIndex);
    openImageViewer(existingIndex, false, false);
    return true;
  }

  totalFileCount.value += 1;
  totalFileSize.value += getMediaItemSize(nextFile);
  fileList.value.splice(position, 0, nextFile);
  selectedItemIndex.value = position;
  markDedupSourceUpdated(currentContentRequestId);

  await nextTick();
  const insertedFile = fileList.value[position];
  if (!insertedFile) {
    return false;
  }
  await updateThumbForFile(insertedFile);
  updateSelectedImage(position);
  openImageViewer(position, false, false);
  return true;
};

const indexAndInsertSavedFile = async (filePath: string, saveAsContext: SaveAsContext | null = null) => {
  const currentFile = fileList.value[selectedItemIndex.value];
  const folderId = Number(saveAsContext?.folderId || currentFile?.folder_id || 0);
  if (folderId <= 0) return false;

  const indexedFile = await addFileToDb(folderId, filePath);
  if (!indexedFile) return false;

  const fileId = Number(indexedFile.id || 0);
  if (fileId > 0 && saveAsContext?.collectionId) {
    try {
      await addFilesToCollection(saveAsContext.collectionId, [fileId]);
    } catch (error) {
      console.error('Failed to add saved file to collection:', error);
    }
  } else if (fileId > 0 && saveAsContext?.tagId) {
    const result = await addTagToFile(fileId, saveAsContext.tagId);
    if (result === null) {
      console.error('Failed to add saved file tag:', saveAsContext.tagId);
    }
  }

  return insertIndexedFileIntoList(indexedFile);
};

function advanceAfterMetadataShortcut(fileId: number, requestId: number) {
  if (!selectMode.value && requestId === currentContentRequestId
      && fileList.value[selectedItemIndex.value]?.id === fileId) {
    performNavigate('next');
  }
}

// toggle the selected file's favorite status (selectMode = false)
const toggleFavorite = async (advance = false) => {
  const requestId = currentContentRequestId;
  if (selectedItemIndex.value >= 0) {
    const item = fileList.value[selectedItemIndex.value];
    const previous = item.is_favorite;
    item.is_favorite = !previous;
    // update the favorite status in the database
    if (await setFileFavorite(item.id, item.is_favorite) === null) {
      item.is_favorite = previous;
      return;
    }
    syncFileMetaToImageViewer(item.id, { is_favorite: item.is_favorite });
    if (advance) advanceAfterMetadataShortcut(item.id, requestId);
  }
};

// set selected files' favorite status (selectMode = true)
const selectModeSetFavorites = async (isFavorite: boolean) => {
  if (selectMode.value && selectedCount.value > 0) {
    const items = await getActionableSelectedItemsForAction();
    if (!items) return;
    if (!await confirmLargeBatch(items.length)) return;
    const result = await batchUpdateFileMetadata({
      fileIds: items.map(item => item.id),
      isFavorite,
    });
    if (result === null) return;
    items.forEach(item => {
      item.is_favorite = isFavorite;
    });
    const activeItem = fileList.value[selectedItemIndex.value];
    if (activeItem?.isSelected) {
      syncFileMetaToImageViewer(activeItem.id, { is_favorite: isFavorite });
    }
  }
}

const toggleSelectModeFavorite = async () => {
  if (!selectMode.value || selectedCount.value === 0) return;
  const selectedItems = await getActionableSelectedItemsForAction();
  if (!selectedItems || selectedItems.length === 0) return;
  const shouldFavorite = !Boolean(selectedItems[0].is_favorite);
  await selectModeSetFavorites(shouldFavorite);
};

// ---- A photo got an upscaled result while the list is filtered or grouped by "upscaled" ----
let upscaledFlagCount = -1;               // photos of the view with a result, as of the last read of the list
let upscaleRefreshTimer: any = null;
let upscaleRefreshPending = false;

async function refreshForUpscaledChange() {
  upscaleRefreshTimer = null;
  const params = currentQueryParams.value as any;
  if (!params || (params.upscaled === -1 && effectiveGroupBy.value !== GROUP.UPSCALED)) return;
  if (isLoading.value || isMapView.value) return;
  if (isImageViewerWindowOpen.value) { upscaleRefreshPending = true; return; }   // the viewer keeps the list it was opened from
  upscaleRefreshPending = false;
  const viewKey = [libConfig._libraryId, libConfig.album.id, libConfig.album.folderPath, libConfig.album.selected].join('|');
  const flagged = await syncUpscaledFlagsCount(params);
  if (flagged === null) return;
  const before = upscaledFlagCount;
  upscaledFlagCount = flagged;
  if (before < 0 || before === flagged) return;
  if (viewKey !== [libConfig._libraryId, libConfig.album.id, libConfig.album.folderPath, libConfig.album.selected].join('|')) return;
  // read the list again; the focused photo is found again by its id (also in a grouped list, where it may have moved to
  // another group) and scrolled into view, like after a conversion
  rememberFocusedFileForPresentationRefresh();
  await updateContent(true);
}

// ---- A photo whose rating no longer fits the rating filter of the list leaves the list (with Undo) ----
// Rating the list asks for: RATE.ALL (any stars), RATE.UNRATED, 1-5; null when the list is not filtered by rating.
function viewRatingFilter(): number | null {
  if (currentQuerySource.value !== 'query' || tempViewMode.value !== 'none' || libConfig.activePane === 'collection') return null;
  if (config.main.sidebarIndex === SIDEBAR.LIBRARY) {
    if (libConfig.library.item !== LIB_ITEM.RATINGS) return null;
    const item = Number(libConfig.rating.item);
    return item === RATE.ALL || item === RATE.UNRATED || (item >= 1 && item <= 5) ? item : null;
  }
  const filter = activeRatingFilter.value;
  return filter === RATE.NONE ? null : filter;
}

function ratingFitsFilter(rating: number, filter: number): boolean {
  const value = Number(rating || 0);
  if (filter === RATE.ALL) return value > 0;
  if (filter === RATE.UNRATED) return value === 0;
  return value === filter;
}

function ratingViewKey(): string {
  return [libConfig._libraryId, config.main.sidebarIndex, libConfig.library.item, libConfig.rating.item,
    libConfig.album.id, libConfig.album.folderPath, libConfig.album.selected, activeRatingFilter.value].join('|');
}

// Files rated in this list since the last check: id -> rating before the change (for Undo).
const ratingTouched = new Map<number, number>();
let ratingTouchedKey = '';
// The last removal that can still be undone (Undo button of the toast or Ctrl+Z).
let ratingUndo: { entries: { id: number; previous: number }[]; viewKey: string; timer: any } | null = null;

// Remember rating changes; the files that no longer fit the filter leave the list now (or when the image viewer closes).
// Returns true when the list changed.
async function noteRatingChanges(changes: { id: number; previous: number }[]): Promise<boolean> {
  if (viewRatingFilter() === null) return false;
  const key = ratingViewKey();
  if (key !== ratingTouchedKey) { ratingTouched.clear(); ratingTouchedKey = key; }
  for (const change of changes) {
    if (change.id > 0 && !ratingTouched.has(change.id)) ratingTouched.set(change.id, change.previous);
  }
  if (isImageViewerWindowOpen.value) return false;   // the viewer shows the list it was opened from: applied when it closes
  return dropRatingMismatches();
}

// After a grouped list was rebuilt in place: load the row under the cursor and refresh the preview / info of it
// (the index often stays the same while another photo has moved there).
async function showSelectedGroupedFile() {
  const requestId = currentContentRequestId;
  const index = selectedItemIndex.value;
  if (index < 0) return;
  if (isPendingFileItem(fileList.value[index])) {
    const row = getGroupedRowIndexForFileIndex(index);
    if (row >= 0) await fetchGroupedRowsRange(row, row + 1);
    if (requestId !== currentContentRequestId || selectedItemIndex.value !== index) return;
  }
  void updateSelectedImage(index);
}

async function dropRatingMismatches(): Promise<boolean> {
  const filter = viewRatingFilter();
  if (filter === null || ratingTouched.size === 0 || ratingTouchedKey !== ratingViewKey()) {
    ratingTouched.clear();
    return false;
  }
  const byId = new Map<number, any>();
  for (const file of fileList.value) if (file?.id) byId.set(Number(file.id), file);
  const gone: { id: number; previous: number }[] = [];
  for (const [id, previous] of ratingTouched) {
    const file = byId.get(id);
    if (file && !ratingFitsFilter(file.rating, filter)) gone.push({ id, previous });
  }
  ratingTouched.clear();
  if (gone.length === 0) return false;
  const viewKey = ratingViewKey();
  const goneIds = new Set(gone.map(item => item.id));
  if (!removeDeletedRows(goneIds)) {
    // The photo to the right of the removed one gets the cursor (to the left when there is none).
    const rows = fileList.value;
    const cursor = selectedItemIndex.value;
    const stays = (file: any) => isRealFileItem(file) && !goneIds.has(Number(file.id));
    const next = rows.slice(Math.max(0, cursor)).find(stays) ?? rows.slice(0, Math.max(0, cursor)).reverse().find(stays);
    if (!selectMode.value && await removeDeletedGroupedRows(goneIds, [])) {
      await showSelectedGroupedFile();
    } else {
      // not fully loaded list / selection mode: reload it and find the focused photo again
      rememberFocusedFileForPresentationRefresh();
      if (next) pendingFocusedFileId = Number(next.id);
      await updateContent(true);
    }
  }
  void refreshLibraryTotalCount();
  offerRatingUndo(gone, viewKey);
  return true;
}

const RATING_UNDO_MS = 8000;
function offerRatingUndo(entries: { id: number; previous: number }[], viewKey: string) {
  if (config.settings.ratingRemovalNotice === false) return;   // switched off in Settings: no notice, no Undo
  if (ratingUndo) clearTimeout(ratingUndo.timer);
  const undo = { entries, viewKey, timer: setTimeout(() => { if (ratingUndo === undo) ratingUndo = null; }, RATING_UNDO_MS) };
  ratingUndo = undo;
  toast.info(t('rating.removed_from_list', { count: entries.length }), {
    duration: RATING_UNDO_MS,
    actionLabel: t('rating.undo'),
    onAction: () => { void undoRatingRemoval(); },
  });
}

// Put the ratings back and bring the photos back to their places in the list.
async function undoRatingRemoval() {
  const undo = ratingUndo;
  if (!undo) return;
  clearTimeout(undo.timer);
  ratingUndo = null;
  const groups = new Map<number, number[]>();
  for (const { id, previous } of undo.entries) groups.set(previous, [...(groups.get(previous) || []), id]);
  for (const [rating, ids] of groups) {
    const ok = ids.length === 1 ? await setFileRating(ids[0], rating) !== null : await batchUpdateFileMetadata({ fileIds: ids, rating }) !== null;
    if (!ok) return;
  }
  for (const { id, previous } of undo.entries) {
    syncFileMetaToImageViewer(id, { rating: previous });
  }
  if (ratingViewKey() !== undo.viewKey) return;   // another list is shown now: it is read from the database anyway
  let inserted = !groupedModeActive.value && !isMapView.value && !isLoading.value;
  if (inserted) {
    const positions: { id: number; info: any; position: number }[] = [];
    for (const { id } of undo.entries) {
      if (fileList.value.some((f: any) => Number(f?.id) === id)) continue;
      const info: any = await getFileInfo(id);
      const position = info ? await getCurrentQueryFilePosition(id) : null;
      if (!info || position === null || position < 0) { inserted = false; break; }
      positions.push({ id, info, position });
    }
    if (inserted) {
      positions.sort((a, b) => a.position - b.position);
      for (const { info, position } of positions) {
        const nextFile = { ...info, isSelected: false, rotate: info.rotate || 0 };
        const at = Math.min(position, fileList.value.length);
        fileList.value.splice(at, 0, nextFile);
        totalFileCount.value += 1;
        totalFileSize.value += getMediaItemSize(nextFile);
        if (selectedItemIndex.value >= at) selectedItemIndex.value += 1;
      }
      await nextTick();
      refreshFileGeometryLayout();
      for (const { position } of positions) {
        const file = fileList.value[Math.min(position, fileList.value.length - 1)];
        if (file) void updateThumbForFile(file);
      }
    }
  }
  if (!inserted) {
    rememberFocusedFileForPresentationRefresh();
    await updateContent(true);
  }
  void refreshLibraryTotalCount();
}

const setSelectedFileRating = async (rating: number, advance = false) => {
  const requestId = currentContentRequestId;
  if (selectedItemIndex.value >= 0) {
    const item = fileList.value[selectedItemIndex.value];
    const previous = item.rating;
    const normalized = Math.max(0, Math.min(5, rating));
    item.rating = normalized;
    if (await setFileRating(item.id, normalized) === null) {
      item.rating = previous;
      return;
    }
    syncFileMetaToImageViewer(item.id, { rating: normalized });
    // a photo that leaves the list (rating filter) already moved the cursor to the next photo
    const removed = await noteRatingChanges([{ id: Number(item.id), previous: Number(previous || 0) }]);
    if (advance && !removed) advanceAfterMetadataShortcut(item.id, requestId);
  }
};

const selectModeSetRatings = async (rating: number) => {
  if (selectMode.value && selectedCount.value > 0) {
    const normalized = Math.max(0, Math.min(5, rating));
    const items = await getActionableSelectedItemsForAction();
    if (!items) return;
    if (!await confirmLargeBatch(items.length)) return;
    const before = items.map(item => ({ id: Number(item.id), previous: Number(item.rating || 0) }));
    const result = await batchUpdateFileMetadata({
      fileIds: items.map(item => item.id),
      rating: normalized,
    });
    if (result === null) return;
    items.forEach(item => {
      item.rating = normalized;
    });
    const activeItem = fileList.value[selectedItemIndex.value];
    if (activeItem?.isSelected) {
      syncFileMetaToImageViewer(activeItem.id, { rating: normalized });
    }
    await noteRatingChanges(before);
  }
}

// With `toggle`, pressing the same flag again clears it (Picks / Rejected shortcuts).
const setSelectedFileCullingFlag = async (cullingFlag: number, advance = false, toggle = false) => {
  const requestId = currentContentRequestId;
  if (selectedItemIndex.value < 0) return;
  const item = fileList.value[selectedItemIndex.value];
  if (!item) return;
  const previous = Number(item.culling_flag ?? item.cullingFlag ?? 0);
  const normalized = toggle && previous === cullingFlag ? 0 : Math.max(0, Math.min(2, cullingFlag));
  item.culling_flag = normalized;
  const result = await setFileCullingFlag(item.id, normalized);
  if (result === null) {
    item.culling_flag = previous;
    return;
  }
  syncFileMetaToImageViewer(item.id, { culling_flag: normalized });
  void tauriEmit('culling-status-updated', { fileIds: [item.id], cullingFlag: normalized });
  if (advance) advanceAfterMetadataShortcut(item.id, requestId);
};

const selectModeSetCullingFlags = async (cullingFlag: number, toggle = false) => {
  if (!selectMode.value || selectedCount.value === 0) return;
  const items = await getActionableSelectedItemsForAction();
  if (!items) return;
  if (!await confirmLargeBatch(items.length)) return;
  const allHaveFlag = items.every(item => Number(item.culling_flag ?? item.cullingFlag ?? 0) === cullingFlag);
  const normalized = toggle && allHaveFlag ? 0 : Math.max(0, Math.min(2, cullingFlag));
  const result = await batchUpdateFileMetadata({
    fileIds: items.map(item => item.id),
    cullingFlag: normalized,
  });
  if (result === null) return;
  items.forEach(item => {
    item.culling_flag = normalized;
  });
  const activeItem = fileList.value[selectedItemIndex.value];
  if (activeItem?.isSelected) {
    syncFileMetaToImageViewer(activeItem.id, { culling_flag: normalized });
  }
  void tauriEmit('culling-status-updated', { fileIds: items.map(item => item.id), cullingFlag: normalized });
};

// slide show
let slideShowIntervalId: NodeJS.Timeout | null = null;

function toggleSlideShow() {
  isSlideShow.value = !isSlideShow.value;
  if (isSlideShow.value) {
    startSlideShow();
  } else {
    stopSlideShow();
  }
}

function clearSlideShowTimer() {
  if (slideShowIntervalId) {
    clearInterval(slideShowIntervalId);
    slideShowIntervalId = null;
  }
}

// Check if current file is a video
function isCurrentFileVideo() {
  const currentFile = fileList.value[selectedItemIndex.value];
  return currentFile?.file_type === 2;
}

// Advance to next slide (handles looping)
function advanceSlideShow() {
  if (fileList.value.length === 0) return;
  
  if (selectedItemIndex.value >= fileList.value.length - 1) {
    selectedItemIndex.value = 0; // Loop
  } else {
    selectedItemIndex.value++;
  }
  
  // Schedule next advance based on file type
  scheduleNextSlide();
}

// Schedule the next slide transition
function scheduleNextSlide() {
  clearSlideShowTimer();
  
  if (!isSlideShow.value) return;
  
  // If current file is video, don't set timer - video's ended event will trigger next
  if (isCurrentFileVideo() && !isOriginalUnavailable(fileList.value[selectedItemIndex.value])) {
    return;
  }
  
  // For images, use the configured interval
  const interval = getSlideShowInterval(config.settings.slideShowInterval) * 1000;
  slideShowIntervalId = setTimeout(() => {
    advanceSlideShow();
  }, interval);
}

watch(() => isOriginalUnavailable(fileList.value[selectedItemIndex.value]), () => {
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

watch(() => config.settings.slideShowInterval, () => {
  if (isSlideShow.value && !isCurrentFileVideo()) {
    scheduleNextSlide();
  }
});

// set file rotate
const clickRotate = () => rotateSelected(90);

const rotateSelected = async (rotateDelta: number, singleFile = false) => {
  if (singleFile !== true && selectMode.value && selectedCount.value === 0) return;
  if (singleFile !== true && selectMode.value && selectedCount.value > 0) {
    const items = await getActionableSelectedItemsForAction();
    if (!items) return;
    if (!await confirmLargeBatch(items.length)) return;
    const result = await batchUpdateFileMetadata({
      fileIds: items.map(item => item.id),
      rotateDelta,
    });
    if (result === null) return;
    items.forEach(item => {
      item.rotate = (Number(item.rotate) || 0) + rotateDelta;
    });
    refreshFileGeometryLayout();
    const activeItem = fileList.value[selectedItemIndex.value];
    if (activeItem?.isSelected) {
      tauriEmit('message-from-content', { message: 'rotate', fileId: activeItem.id, rotateDelta });
      syncFileMetaToImageViewer(activeItem.id, { rotate: activeItem.rotate });
    }
    return;
  }

  if (selectedItemIndex.value >= 0) {
    fileList.value[selectedItemIndex.value].rotate = (Number(fileList.value[selectedItemIndex.value].rotate) || 0) + rotateDelta;
    refreshFileGeometryLayout();

    // notify the image viewer
    tauriEmit('message-from-content', { message: 'rotate', fileId: fileList.value[selectedItemIndex.value].id, rotateDelta });

    // update the rotate status in the database
    setFileRotate(fileList.value[selectedItemIndex.value].id, fileList.value[selectedItemIndex.value].rotate);
    syncFileMetaToImageViewer(fileList.value[selectedItemIndex.value].id, {
      rotate: fileList.value[selectedItemIndex.value].rotate,
    });
  }
};

// set file tag
const clickTag = async (singleFile = false) => {
  console.log('clickTag');
  if (singleFile !== true && selectMode.value && selectedCount.value === 0) return;
  if (singleFile !== true && selectMode.value) {
    const items = await getActionableSelectedItemsForAction();
    if (!items) return;
    const fileIds = items.map(file => file.id);
    if (!await confirmLargeBatch(fileIds.length)) return;
    fileIdsToTag.value = fileIds;
  } else if (selectedItemIndex.value >= 0) {
    fileIdsToTag.value = [fileList.value[selectedItemIndex.value].id];
  } else {
    fileIdsToTag.value = [];
  }
  showTaggingDialog.value = true;
}

const clickAddToCollection = async (singleFile = false) => {
  if (singleFile !== true && selectMode.value && selectedCount.value === 0) return;
  if (singleFile !== true && selectMode.value) {
    const items = await getActionableSelectedItemsForAction();
    if (!items) return;
    if (!await confirmLargeBatch(items.length)) return;
    fileIdsToAddToCollection.value = items.map(file => Number(file.id)).filter(id => id > 0);
  } else if (selectedItemIndex.value >= 0) {
    fileIdsToAddToCollection.value = [Number(fileList.value[selectedItemIndex.value]?.id || 0)].filter(id => id > 0);
  } else {
    fileIdsToAddToCollection.value = [];
  }
  showAddToCollectionDialog.value = fileIdsToAddToCollection.value.length > 0;
};

function onMetadataSaved(files: any[], changes: Record<string, string>) {
  const byId = new Set(files.map(file => file.id));
  for (const file of files) Object.assign(file, changes);
  for (const file of fileList.value) if (byId.has(file.id)) Object.assign(file, changes);
  const active = fileList.value[selectedItemIndex.value];
  if (active && byId.has(active.id)) void syncFileMetaToImageViewer(active.id, changes);
  showCommentMsgbox.value = false;
}

async function openCommentEditor(singleFile = false, field = 'comments') {
  if (showCommentMsgbox.value || !getVisibleEditableMetadataFields(config.infoPanel.fields).length) return;
  const file = fileList.value[selectedItemIndex.value];
  const files = !singleFile && selectMode.value ? await getActionableSelectedItemsForAction() : file ? [file] : [];
  if (!files?.length || (files.length > 1 && !await confirmLargeBatch(files.length))) return;
  metadataFiles.value = files;
  metadataFocus.value = field;
  showCommentMsgbox.value = true;
}

const selectAllInCurrentList = async () => {
  if (groupedModeActive.value) {
    const nextCounts: Record<string, number> = {};
    const nextSizes: Record<string, number> = {};
    const ids = await getCurrentQueryFileIds();
    if (!Array.isArray(ids)) {
      toast.error(t('info_panel.selection_load_failed'));
      return;
    }

    selectedFileIds.clear();
    for (const id of Array.isArray(ids) ? ids : []) {
      const fileId = Number(id);
      if (Number.isFinite(fileId) && fileId > 0) selectedFileIds.add(fileId);
    }

    for (const groupId of groupMetaMap.keys()) {
      const meta = groupMetaMap.get(groupId);
      nextCounts[groupId] = Number(meta?.count || 0);
      nextSizes[groupId] = Number(meta?.size || 0);
    }

    for (const file of fileList.value) {
      if (isRealFileItem(file)) file.isSelected = true;
    }
    groupSelectedCountMap.value = nextCounts;
    groupSelectedSizeMap.value = nextSizes;
    selectedCount.value = selectedFileIds.size;
    selectedSize.value = selectedFileIds.size === totalFileCount.value ? totalFileSize.value : Object.values(nextSizes)
      .reduce((total, size) => total + Number(size || 0), 0);
    syncSelectionVersions();
    selectMode.value = true;
    return;
  }

  const hasPlaceholders = fileList.value.some(isPendingFileItem);
  selectedFileIds.clear();
  if (hasPlaceholders) {
    const ids = await getCurrentQueryFileIds();
    if (!Array.isArray(ids)) {
      toast.error(t('info_panel.selection_load_failed'));
      return;
    }
    for (const id of ids) {
      const fileId = Number(id);
      if (Number.isFinite(fileId) && fileId > 0) selectedFileIds.add(fileId);
    }
  }

  let nextSize = 0;
  for (const file of fileList.value) {
    if (!file) continue;
    if (isRealFileItem(file)) {
      file.isSelected = true;
      selectedFileIds.add(Number(file.id));
      nextSize += getMediaItemSize(file);
    } else {
      file.isSelected = false;
    }
  }
  recomputeLoadedGroupSelectedCounts();
  selectedCount.value = selectedFileIds.size;
  selectedSize.value = selectedFileIds.size === totalFileCount.value ? totalFileSize.value : nextSize;
  syncSelectionVersions();
  selectMode.value = true;
};

const selectNoneInCurrentList = () => {
  clearLoadedSelectionFlags();
  resetSelectionSummary();
  groupSelectedCountMap.value = {};
  groupSelectedSizeMap.value = {};
  selectMode.value = true;
};

const invertSelectionInCurrentList = async () => {
  selectedFileIds.clear();
  let nextCount = 0;
  let nextSize = 0;
  for (let i = 0; i < fileList.value.length; i++) {
    const file = fileList.value[i];
    if (!file) continue;
    if (!isRealFileItem(file)) {
      file.isSelected = false;
      continue;
    }
    file.isSelected = !file.isSelected;
    if (file.isSelected) {
      selectedFileIds.add(Number(file.id));
      nextCount++;
      nextSize += getMediaItemSize(file);
    }
  }
  recomputeLoadedGroupSelectedCounts();
  selectedCount.value = nextCount;
  selectedSize.value = nextCount === totalFileCount.value ? totalFileSize.value : nextSize;
  syncSelectionVersions();
  selectMode.value = true;
};

const handleSelectMode = (value: any) => {
  if (isScanStreamingMode.value) return;
  selectMode.value = value;
  if(!selectMode.value) {
    clearLoadedSelectionFlags();
    resetSelectionSummary();
    groupSelectedCountMap.value = {};
    groupSelectedSizeMap.value = {};
  } else {
    showQuickView.value = false;
    stopSlideShow();
  }
};

function toggleSelectMode() {
  if (isScanStreamingMode.value || isMapVisible.value) return;
  checkUnsavedChanges(() => {
    const open = !selectionPanelOpen.value;
    if (selectionPanelOpen.value) config.rightPanel.show = false;
    handleSelectMode(open);
    selectionPanelOpen.value = open;
  });
}

function openSelectionPanel() {
  if (isScanStreamingMode.value || isMapVisible.value) return;
  checkUnsavedChanges(() => {
    if (!selectMode.value) handleSelectMode(true);
    selectionPanelOpen.value = true;
  });
}

watch(isMapView, (active) => {
  if (!active) return;
  stopSlideShow();
  if (selectMode.value) handleSelectMode(false);
});

const handleInfoNavigateFolder = (folderPath: string) => {
  const targetFile = fileList.value[selectedItemIndex.value];
  if (!folderPath || !targetFile?.album_id) return;
  enterAlbumPreviewMode(targetFile, folderPath);
};

const FILE_TYPE_IMAGE = 1;
const FILE_TYPE_VIDEO = 2;
const FILE_TYPE_RAW = 4;
const FILE_TYPE_ALL_MASK = FILE_TYPE_IMAGE | FILE_TYPE_VIDEO | FILE_TYPE_RAW;

function hasNonLatinLetters(text: string): boolean {
  return Array.from(text).some(char => /\p{L}/u.test(char) && !/\p{Script=Latin}/u.test(char));
}

function normalizeFileTypeMask(mask: number): number {
  if (!Number.isFinite(mask) || mask <= 0) return 0;
  const normalized = mask & FILE_TYPE_ALL_MASK;
  return normalized === 0 || normalized === FILE_TYPE_ALL_MASK ? 0 : normalized;
}

const emptyFilesMessage = computed(() => {
  if (isCurrentFolderMissing.value) return localeMsg.value.album.folder_unavailable.title;
  if (imageSearchError.value) return localeMsg.value.tooltip.not_found.image_search_failed;
  if (imageSearchLanguageUnsupported.value) return localeMsg.value.tooltip.not_found.image_search_language_unsupported;
  // if (currentQuerySource.value === 'collection') {
  //   return `${localeMsg.value.collection.empty_content}`;
  // }
  const notFound = localeMsg.value.tooltip.not_found;
  const mask = normalizeFileTypeMask(Number(config.search.fileType || 0));
  const messageKey = {
    [FILE_TYPE_IMAGE]: 'image_files',
    [FILE_TYPE_VIDEO]: 'video_files',
    [FILE_TYPE_RAW]: 'raw_files',
    [FILE_TYPE_IMAGE | FILE_TYPE_VIDEO]: 'image_video_files',
    [FILE_TYPE_IMAGE | FILE_TYPE_RAW]: 'image_raw_files',
    [FILE_TYPE_VIDEO | FILE_TYPE_RAW]: 'raw_video_files',
  }[mask];

  return (messageKey && notFound[messageKey]) || notFound.files;
});

const emptyFilesHint = computed(() => {
  if (isCurrentFolderMissing.value) return localeMsg.value.album.folder_unavailable.description;
  if (imageSearchError.value) return localeMsg.value.tooltip.not_found.image_search_failed_hint;
  if (imageSearchLanguageUnsupported.value) return localeMsg.value.tooltip.not_found.image_search_language_unsupported_hint;
  if (!showFolderFiles.value) return '';
  const notFound = localeMsg.value.tooltip.not_found;
  if (isCurrentFolderExcluded.value) return notFound.folder_excluded_hint || '';
  if (!config.settings.showSubfolderFiles) return notFound.folder_files_hint || '';
  return '';
});

const statusBarEmptyMessage = computed(() => (
  contentReady.value
  && !isLoading.value
  && !showWelcomeContent.value
  && fileList.value.length === 0
  && totalFileCount.value === 0
    ? localeMsg.value.tooltip.not_found.files
    : ''
));

const activeFileTypeMask = computed(() =>
  (tempViewMode.value === 'person' || tempViewMode.value === 'similar')
    ? 0
    : Number(config.search.fileType || 0)
);

const isFavoritesFilterDisabled = computed(() => tempViewMode.value === 'person'
  || tempViewMode.value === 'similar' || tempViewMode.value === 'album' || isScanStreamingMode.value);
// The Library filters by favorites / rating in its sidebar, so the toolbar's Favorites / rating filter is neither offered nor applied there.
const isLibrarySidebar = computed(() => config.main.sidebarIndex === SIDEBAR.LIBRARY);
const activeFavoritesOnly = computed(() => Boolean(config.search.favoritesOnly) && !isFavoritesFilterDisabled.value && !isLibrarySidebar.value);

// Rating filter of the Albums view, remembered per album (key 0: all files):
// RATE.ALL (-2) shows files with any star rating, 1-5 exactly that many stars, -1 no filter.
function currentRatingFilter(): number {
  if (config.main.sidebarIndex !== SIDEBAR.ALBUM) return RATE.NONE;
  const stored = Number(((config.main as any).albumRatingFilters || {})[String(libConfig.album.id || 0)]);
  return stored === RATE.ALL || (stored >= 1 && stored <= 5) ? stored : RATE.NONE;
}

const activeRatingFilter = computed(() => isFavoritesFilterDisabled.value ? RATE.NONE : currentRatingFilter());
// Any rating filter is on (counts of the sidebar are then not the real ones).
const activeRatedOnly = computed(() => activeRatingFilter.value !== RATE.NONE);

const ratingFilterOptions = [5, 4, 3, 2, 1];

function setRatingFilter(value: number) {
  if (isFavoritesFilterDisabled.value) return;
  rememberFocusedFileForPresentationRefresh();
  const key = String(libConfig.album.id || 0);
  const map: Record<string, number> = { ...((config.main as any).albumRatingFilters || {}) };
  if (currentRatingFilter() === value) delete map[key]; // click again: filter off
  else map[key] = value;
  (config.main as any).albumRatingFilters = map;
}

function toggleFavoritesFilter() {
  if (isFavoritesFilterDisabled.value) return;
  rememberFocusedFileForPresentationRefresh();
  config.search.favoritesOnly = !config.search.favoritesOnly;
}

const fileTypeSelectedIndex = computed(() => {
  const mask = normalizeFileTypeMask(activeFileTypeMask.value);
  return Math.max(0, fileTypeOptions.value.findIndex(option => option.value === mask));
});

// File format filter (several formats at once) of the toolbar; it applies to plain query views only.
const formatFilterAvailable = computed(() =>
  !isFavoritesFilterDisabled.value && currentQuerySource.value === 'query'
);
const activeFormats = computed<string[]>(() =>
  formatFilterAvailable.value && Array.isArray(config.search.formats) ? config.search.formats : []
);

// Find file (Ctrl+F): a text box in the toolbar; the list narrows to the files whose name contains the text.
// It lives only as long as the current view (tab, album, Library item) and is not remembered.

function applyNameFilter(value: string) {
  const next = value.trim();
  if (next === appliedNameFilter.value) return;
  rememberFocusedFileForPresentationRefresh();
  appliedNameFilter.value = next;
}

function focusNameFilter() {
  void nextTick(() => {
    nameFilterInputRef.value?.focus();
    nameFilterInputRef.value?.select();
  });
}

function openNameFilter() {
  if (!formatFilterAvailable.value || isScanStreamingMode.value) return;
  nameFilterOpen.value = true;
  focusNameFilter();
}

function closeNameFilter() {
  if (nameFilterTimer) clearTimeout(nameFilterTimer);
  nameFilterTimer = null;
  const hadFilter = appliedNameFilter.value !== '';
  nameFilterOpen.value = false;
  nameFilterInput.value = '';
  appliedNameFilter.value = '';
  if (hadFilter) activateContentPane();
}

// Enter applies the text at once and hands the keyboard back to the grid.
function finishNameFilterTyping() {
  if (nameFilterTimer) clearTimeout(nameFilterTimer);
  nameFilterTimer = null;
  applyNameFilter(nameFilterInput.value);
  nameFilterInputRef.value?.blur();
  activateContentPane();
}

watch(nameFilterInput, (value) => {
  if (nameFilterTimer) clearTimeout(nameFilterTimer);
  nameFilterTimer = setTimeout(() => {
    nameFilterTimer = null;
    applyNameFilter(value);
  }, 250);
});

// A different tab, album or Library item starts without the text; this sync watcher runs before the
// content refresh watcher, so the refresh already sees the cleared filter.
watch(
  () => [
    config.main.sidebarIndex, libConfig.album.id, libConfig.album.folderId, libConfig.album.folderPath,
    libConfig.album.selected, (libConfig.library as any).item, libConfig.rating.item,
  ],
  () => { if (nameFilterOpen.value || appliedNameFilter.value) closeNameFilter(); },
  { flush: 'sync' },
);

const sizePresets = [
  { label: '< 1 MB', min: 0, max: 1 },
  { label: '1 – 10 MB', min: 1, max: 10 },
  { label: '10 – 50 MB', min: 10, max: 50 },
  { label: '50 – 200 MB', min: 50, max: 200 },
  { label: '> 200 MB', min: 200, max: 0 },
];
const mpPresets = [
  { label: '< 2 MP', min: 0, max: 2 },
  { label: '2 – 8 MP', min: 2, max: 8 },
  { label: '8 – 24 MP', min: 8, max: 24 },
  { label: '> 24 MP', min: 24, max: 0 },
];
const activeSizeRange = computed<[number, number]>(() =>
  formatFilterAvailable.value ? [Number(config.search.sizeMin) || 0, Number(config.search.sizeMax) || 0] : [0, 0]
);
const activeMpRange = computed<[number, number]>(() =>
  formatFilterAvailable.value ? [Number(config.search.mpMin) || 0, Number(config.search.mpMax) || 0] : [0, 0]
);
// Upscaled filter (1 = only photos with an upscaled result, 0 = only those without, -1 = all); it needs the
// configured upscaler and applies to plain query views only.
const upscaledFilterAvailable = computed(() => formatFilterAvailable.value && upscalerConfigured(config.settings as any));
const activeUpscaledFilter = computed(() => {
  if (!upscaledFilterAvailable.value) return -1;
  const value = Number(config.search.upscaled ?? -1);
  return value === 0 || value === 1 ? value : -1;
});
function setUpscaledFilter(value: number) {
  if (isScanStreamingMode.value) return;
  rememberFocusedFileForPresentationRefresh();
  config.search.upscaled = activeUpscaledFilter.value === value ? -1 : value;
}

// Any of the extra toolbar filters (format, size, resolution, upscaled) narrows the view.
const hasExtraToolbarFilters = computed(() =>
  activeUpscaledFilter.value !== -1
  || activeFormats.value.length > 0
  || (formatFilterAvailable.value && appliedNameFilter.value !== '')
  || activeSizeRange.value[0] > 0 || activeSizeRange.value[1] > 0
  || activeMpRange.value[0] > 0 || activeMpRange.value[1] > 0
);

function setSizeFilter(min: number, max: number) {
  if (isScanStreamingMode.value) return;
  rememberFocusedFileForPresentationRefresh();
  config.search.sizeMin = min;
  config.search.sizeMax = max;
}

function setMpFilter(min: number, max: number) {
  if (isScanStreamingMode.value) return;
  rememberFocusedFileForPresentationRefresh();
  config.search.mpMin = min;
  config.search.mpMax = max;
}

function setFormatFilter(formats: string[]) {
  if (isScanStreamingMode.value) return;
  rememberFocusedFileForPresentationRefresh();
  config.search.formats = [...formats];
}

const handleFileTypeSelect = (index: number) => {
  if (isScanStreamingMode.value) return;
  const mask = fileTypeOptions.value[index]?.value ?? 0;
  if (normalizeFileTypeMask(activeFileTypeMask.value) === normalizeFileTypeMask(mask)) return;
  rememberFocusedFileForPresentationRefresh();
  config.search.fileType = normalizeFileTypeMask(mask);
};

const handleSortTypeSelect = (option: any, extendOption: any) => {
  if (isScanStreamingMode.value) return;
  rememberFocusedFileForPresentationRefresh();
  // The dropdown reports the position in the menu; the sort type is the option's value.
  const sortValue = Number(toolbarSortOptions.value[Number(option)]?.value ?? option);
  if (isSmartAlbumView.value) {
    const album = getActiveCustomSmartAlbum();
    if (album) {
      album.sort.type = sortValue;
      album.sort.order = extendOption;
    }
  } else {
    config.search.sortType = sortValue === CUSTOM_SORT_MENU_INDEX ? CUSTOM_SORT : sortValue;
    config.search.sortOrder = extendOption;
  }
};

const handleGroupSelect = (optionIndex: any) => {
  if (isScanStreamingMode.value) return;
  rememberFocusedFileForPresentationRefresh();
  const nextGroupBy = Number(groupOptions.value[Number(optionIndex)]?.value ?? GROUP.NONE);
  if (isSmartAlbumView.value) {
    const album = getActiveCustomSmartAlbum();
    if (album) album.group = { ...(album.group || {}), type: nextGroupBy };
  } else {
    config.search.groupBy = nextGroupBy;
  }
};

// Image Info in its own window (Alt+I); the toolbar button still toggles the side panel.
const currentInfoFile = () => {
  const f = fileList.value[selectedItemIndex.value];
  return isRealFileItem(f) ? JSON.parse(JSON.stringify(f)) : null;
};
const pushInfoWindowFile = async () => {
  const w = await WebviewWindow.getByLabel('info');
  if (w) await w.emit('info-window-file', { file: currentInfoFile() });
};
// Follow the open folder for new files when the user turned that on for it (folder context menu).
watch(
  () => [libConfig.album.id, libConfig.album.folderPath, ((config.main as any).watchedFolders || []).join('|')],
  () => {
    const path = String(libConfig.album.folderPath || '');
    const enabled = Number(libConfig.album.id) > 0 && !!path && isWatchedFolder(path);
    void invoke('watch_folder', { albumId: Number(libConfig.album.id) || 0, folderPath: path, enabled }).catch(() => {});
  },
  { immediate: true },
);

const toggleInfoWindow = async () => {
  const existing = await WebviewWindow.getByLabel('info');
  if (existing) {
    await existing.close();
    return;
  }
  const infoWindow = new WebviewWindow('info', {
    url: '/info-window',
    title: 'Info',
    width: 460,
    height: 760,
    minWidth: 360,
    minHeight: 400,
    resizable: true,
    visible: false,
    transparent: true,
    decorations: isMac,
    ...(isMac && { titleBarStyle: 'overlay', hiddenTitle: true }),
  });
  infoWindow.once('tauri://error', (e) => console.error('Error creating Info window:', e));
};
watch(() => [selectedItemIndex.value, fileList.value[selectedItemIndex.value]], () => { void pushInfoWindowFile(); });

const toggleInfoPanel = () => {
  checkUnsavedChanges(async () => {
    const preview = getActivePreviewMediaRef();
    const wasPreviewFullScreen = !!preview?.isFullScreen;
    if (wasPreviewFullScreen) {
      await preview.exitPreviewFullScreen();
      // A pending transition or failed window restore must not open a hidden panel.
      if (preview.isFullScreen) return;
    }
    const wasInfoPanelOpen = isInfoPanelOpen.value;
    if (wasInfoPanelOpen && !wasPreviewFullScreen) {
      config.rightPanel.show = false;
      return;
    }
    selectionPanelOpen.value = false;
    config.rightPanel.mode = 'info';
    config.rightPanel.show = true;
  });
};

const toggleDedupPanel = () => {
  if (isScanStreamingMode.value) return;
  checkUnsavedChanges(() => {
    const wasDedupPanelOpen = isDedupPanelOpen.value;
    if (wasDedupPanelOpen) {
      config.rightPanel.show = false;
      return;
    }
    void openDedupPanel();
  });
};

async function openDedupPanel() {
  selectionPanelOpen.value = false;
  disablePreviewModes();
  config.rightPanel.mode = 'dedup';
  config.rightPanel.show = true;
}

let dedupNavigationRequestId = 0;

async function resolveGroupedFileIndex(fileId: number): Promise<number | null> {
  if (currentQuerySource.value === 'query') {
    const position = await getGroupedFilePosition(getGroupingQueryParams(), fileId);
    if (position === undefined) return null;
    return Number.isInteger(position) && Number(position) >= 0 ? Number(position) : -1;
  }

  let fileIndexCursor = 0;
  for (const group of groupedTimelineGroups.value) {
    const groupId = String(group.groupId || '');
    const groupCount = Number(group.count || 0);
    if (!groupId || groupCount <= 0) {
      fileIndexCursor += Math.max(0, groupCount);
      continue;
    }
    const ids = await getCachedGroupFileIds(groupId);
    if (!Array.isArray(ids)) return null;
    const groupFileIndex = ids.findIndex((id: number) => Number(id) === Number(fileId));
    if (groupFileIndex >= 0) return fileIndexCursor + groupFileIndex;
    fileIndexCursor += groupCount;
  }
  return -1;
}

async function resolveFileIndexForDedup(fileId: number, rawPrimaryId?: number): Promise<number> {
  const loadedIndex = fileList.value.findIndex(file => Number(file?.id) === Number(fileId));
  if (loadedIndex !== -1) return loadedIndex;

  const position = groupedModeActive.value
    ? await resolveGroupedFileIndex(fileId)
    : await getCurrentQueryFilePosition(fileId);
  if (typeof position !== 'number' || position < 0 || position >= totalFileCount.value) {
    return config.settings.groupRawJpegPairs && rawPrimaryId && rawPrimaryId !== fileId
      ? resolveFileIndexForDedup(rawPrimaryId) : -1;
  }

  const buffer = 200;
  if (groupedModeActive.value) {
    const rowIndex = getGroupedRowIndexForFileIndex(position);
    if (rowIndex < 0) return -1;
    await fetchGroupedRowsRange(rowIndex - buffer, rowIndex + buffer);
    if (!ensureGroupedFileAtIndex(position)) return -1;
  } else {
    await fetchDataRange(position - buffer, position + buffer);
  }

  return isRealFileItem(fileList.value[position]) ? position : -1;
}

const handleDedupSelectFile = (fileId: number, rawPrimaryId?: number) => {
  const requestId = ++dedupNavigationRequestId;
  checkUnsavedChanges(async () => {
    const index = await resolveFileIndexForDedup(fileId, rawPrimaryId);
    if (requestId !== dedupNavigationRequestId) return;
    if (index === -1) return;
    selectedItemIndex.value = index;
    updateSelectedImage(index);
  });
};

const handleDedupPreviewFile = (fileId: number, rawPrimaryId?: number) => {
  const requestId = ++dedupNavigationRequestId;
  checkUnsavedChanges(async () => {
    const index = await resolveFileIndexForDedup(fileId, rawPrimaryId);
    if (requestId !== dedupNavigationRequestId) return;
    if (index === -1) return;
    selectedItemIndex.value = index;
    handleItemDblClicked(index);
  });
};

const handleDedupTrashSelectedDuplicates = (groupKey: string, fileIds: number[]) => {
  if (!groupKey || !fileIds || fileIds.length === 0) return;
  void openDedupTrashMsgbox(groupKey, fileIds);
};

const handleDedupTrashAllDuplicates = () => {
  void openDedupTrashMsgbox('all');
};

const handleDedupTrashSelectedSimilar = (groupKey: string, fileIds: number[]) => {
  if (!groupKey || !fileIds || fileIds.length === 0) return;
  void openDedupTrashMsgbox(`similar:${groupKey}`, fileIds);
};

const handleDedupCompareSelectedPhotos = (files: any[]) => {
  const photos = files.filter(file => file?.file_type === 1 || file?.file_type === 3);
  if (photos.length < 2) return;
  void openImageViewer(0, true, false, {
    files: photos,
    forceSplitCount: photos.length === 2 ? 2 : 4,
  });
};

// file type options
const fileTypeOptions = computed(() => {
  const options = localeMsg.value.toolbar.filter?.file_type_options || [];
  return [
    { label: options[0] || 'All', value: 0 },
    { label: options[1] || 'Images', value: FILE_TYPE_IMAGE | FILE_TYPE_RAW },
    { label: options[2] || 'RAW only', value: FILE_TYPE_RAW },
    { label: options[3] || 'Video', value: FILE_TYPE_VIDEO },
  ];
});

// sort type options
const customOrderAvailable = computed(() =>
  !isSmartAlbumView.value
  && (Number(config.search.sortType) === CUSTOM_SORT
    || (config.main.sidebarIndex === SIDEBAR.ALBUM && !config.main.diskTreeActive)
    || libraryOrderListId.value > 0)
);

const sortOptions = computed(() => {
  const currentSortValue = isCustomSort.value ? CUSTOM_SORT_MENU_INDEX : Number(config.search.sortType || 0);
  // Duration and Random are no longer offered (kept only while one of them is still the active sort).
  const options = getSelectOptions(localeMsg.value.toolbar.filter?.sort_type_options)
    .filter(option => ![DURATION_SORT, RANDOM_SORT].includes(Number(option.value)) || Number(option.value) === currentSortValue);
  // Name goes first in the menu; each option keeps its own sort type in `value`.
  const nameAt = options.findIndex(option => option.value === NAME_SORT);
  if (nameAt > 0) options.unshift(...options.splice(nameAt, 1));
  if (customOrderAvailable.value) {
    options.push({
      label: localeMsg.value.toolbar.filter?.custom_order || 'Custom order',
      value: CUSTOM_SORT_MENU_INDEX,
    });
  }
  return options;
});

const fixedAiSortOptions = computed(() => [{
  label: localeMsg.value.toolbar.filter?.similarity || 'Similarity',
  value: 0,
}]);

const toolbarSortOptions = computed(() =>
  isSimilaritySortedResultView.value ? fixedAiSortOptions.value : sortOptions.value
);

// sort extend options
const sortExtendOptions = computed(() => {
  return getSelectOptions(localeMsg.value.toolbar.filter?.sort_order_options);
});

const toolbarSortExtendOptions = computed(() =>
  isSimilaritySortedResultView.value ? [] : sortExtendOptions.value
);

const groupTypeLabels = computed(() =>
  localeMsg.value.toolbar.filter?.group_type_options || []
);

const groupOptions = computed(() => {
  const options = [{
    label: groupTypeLabels.value[GROUP.NONE] || 'None',
    value: GROUP.NONE,
  }];

  return [
    ...options,
    ...[GROUP.FOLDER, GROUP.ALBUM, GROUP.FILE_TYPE, GROUP.DAY, GROUP.MONTH, GROUP.YEAR, GROUP.RATING, GROUP.CULLING, GROUP.UPSCALED, GROUP.LOCATION, GROUP.CAMERA, GROUP.LENS]
      .filter(value => value !== GROUP.ALBUM || config.main.sidebarIndex === SIDEBAR.LIBRARY)
      // Upscaled grouping needs the configured upscaler and a plain query view (not a smart album).
      .filter(value => value !== GROUP.UPSCALED || Number(config.search.groupBy) === GROUP.UPSCALED
        || (upscalerConfigured(config.settings as any) && !isSmartAlbumView.value && currentQuerySource.value === 'query'))
      // Location is no longer offered (kept only while it is still the active grouping).
      .filter(value => value !== GROUP.LOCATION || Number(config.search.groupBy) === GROUP.LOCATION)
      .map(value => ({ label: groupTypeLabels.value[value] || (value === GROUP.UPSCALED ? t('toolbar.filter.group_upscaled') : ''), value }))
      .filter(option => option.label),
  ];
});

const fixedAiGroupOptions = computed(() => [{
  label: isSubjectGroupingView.value || tempViewMode.value === 'similar' || tempViewMode.value === 'person'
    ? (groupTypeLabels.value[GROUP.NONE] || 'None')
    : (localeMsg.value.search.matches || 'Matches'),
  value: GROUP.NONE,
}]);

const toolbarGroupOptions = computed(() =>
  isFixedAiResultView.value ? fixedAiGroupOptions.value : groupOptions.value
);

const toolbarGroupIndex = computed(() => {
  if (isFixedAiResultView.value) return 0;
  const value = effectiveGroupBy.value;
  return Math.max(0, toolbarGroupOptions.value.findIndex(option => Number(option.value) === value));
});

const toolbarSortType = computed(() => {
  if (isSimilaritySortedResultView.value) return 0;
  const sortValue = isSmartAlbumView.value
    ? Number(getActiveCustomSmartAlbum()?.sort?.type ?? 0)
    : (isCustomSort.value ? CUSTOM_SORT_MENU_INDEX : Number(config.search.sortType || 0));
  // Menu position of the option with this sort type.
  return Math.max(0, toolbarSortOptions.value.findIndex(option => Number(option.value) === sortValue));
});

const toolbarSortOrder = computed(() => (
  isSmartAlbumView.value
    ? Number(getActiveCustomSmartAlbum()?.sort?.order ?? 1)
    : Number(config.search.sortOrder || 0)
));

const isSearchLikeView = computed(() => {
  return !isCollectionPane.value && (
    config.main.sidebarIndex === SIDEBAR.SMART_ALBUM ||
    config.main.sidebarIndex === SIDEBAR.SEARCH ||
    (config.main.sidebarIndex === SIDEBAR.LIBRARY && libConfig.library.item === LIB_ITEM.SUBJECTS)
  );
});

const isAiSearchMode = computed(() =>
  config.main.sidebarIndex === SIDEBAR.SEARCH ||
  (config.main.sidebarIndex === SIDEBAR.LIBRARY && libConfig.library.item === LIB_ITEM.SUBJECTS)
);

const isFixedAiResultView = computed(() =>
  tempViewMode.value === 'person' ||
  isSimilaritySortedResultView.value
);

const isSimilaritySortedResultView = computed(() =>
  tempViewMode.value === 'similar' ||
  (libConfig.activePane !== 'collection' && isAiSearchMode.value)
);

const isSortControlDisabled = computed(() =>
  isFixedAiResultView.value ||
  tempViewMode.value === 'album' ||
  isScanStreamingMode.value
);

const isGroupControlDisabled = computed(() =>
  isFixedAiResultView.value ||
  isGroupingBlockedBySort.value ||
  !isGroupingControlAvailable.value ||
  isScanStreamingMode.value
);

const isSmartAlbumView = computed(() =>
  !isCollectionPane.value && config.main.sidebarIndex === SIDEBAR.SMART_ALBUM
);

const isSmartAlbumSortOverride = computed(() => {
  if (!isSmartAlbumView.value) return false;
  const sort = getActiveCustomSmartAlbum()?.sort;
  return !!sort && (
    Number(sort.type) !== Number(config.search.sortType || 0) ||
    Number(sort.order) !== Number(config.search.sortOrder || 0)
  );
});

const isSmartAlbumGroupOverride = computed(() => {
  if (!isSmartAlbumView.value || isFixedOrderSort.value) return false;
  const group = getActiveCustomSmartAlbum()?.group;
  return !!group && Number(group.type) !== Number(config.search.groupBy ?? GROUP.NONE);
});

// update image when the select file is changed
async function updateSelectedImage(index: number) {
  if(index < 0 || index >= fileList.value.length) return;

  const file = fileList.value[index];
  if (!isRealFileItem(file) || !isInfoPanelOpen.value || !file.has_tags) return;

  // Keep a stable reference because virtual-list slots can be replaced while
  // the tag query is in flight.
  const tags = await getTagsForFile(file.id);
  if (fileList.value[index] === file) {
    file.tags = tags;
  }
}

type TagFileState = { file_id: number; has_tags: boolean };
type TagRemovalContext = { library: string; tagId: number; branch: Set<number> };

function isTagRemovalView({ library, tagId }: TagRemovalContext) {
  return library === libConfig._libraryId && config.main.sidebarIndex === SIDEBAR.TAG
    && currentQuerySource.value === 'query' && Number(currentQueryParams.value.tagId) === tagId
    && Number(libConfig.tag.id) === tagId;
}

async function updateFileHasTags(fileStates: TagFileState[], removal?: TagRemovalContext | null) {
  const version = ++tagRemovalRestoreVersion;
  pendingTagRemovalAnchor = null;
  let patched = false;
  try {
    await syncTagStates(fileStates);
    if (removal && version === tagRemovalRestoreVersion) {
      patched = await patchTagRemoval(fileStates, removal, version);
      if (!patched && version === tagRemovalRestoreVersion && isTagRemovalView(removal) && !pendingScopeSelectionChange
        && !contentQueryRefreshPending && selectedItemIndex.value >= 0) {
        const index = selectedItemIndex.value;
        const ids = [...fileList.value.slice(index, index + 8),
          ...fileList.value.slice(Math.max(0, index - 4), index).reverse()]
          .filter(isRealFileItem).map(file => Number(file.id));
        pendingTagRemovalAnchor = {
          library: removal.library, tagId: removal.tagId, request: currentContentRequestId,
          index, ids, scrollTop: gridViewRef.value?.getScrollTop() ?? null,
        };
      }
    }
  } finally {
    showTaggingDialog.value = false;
    void tauriEmit('tags-changed', patched && removal ? { library: removal.library, patchedTagId: removal.tagId } : undefined);
  }
}

async function patchTagRemoval(fileStates: TagFileState[], removal: TagRemovalContext, version: number) {
  const request = currentContentRequestId;
  const isCurrent = () => request === currentContentRequestId && version === tagRemovalRestoreVersion && isTagRemovalView(removal)
    && !groupedModeActive.value && !isMapView.value
    && !isLoading.value && !pendingScopeSelectionChange && !contentQueryRefreshPending
    && tempViewMode.value === 'none';
  if (!isCurrent()) return false;
  const states = new Map(fileStates.map(state => [Number(state.file_id), state]));
  const affected = fileList.value.filter(file => isRealFileItem(file) && states.has(file.id));
  // Unknown slots may contain an affected file. Let the query refresh those views.
  if (affected.length !== states.size) return false;
  // Bound the serial membership lookups for large selections.
  if (fileStates.filter(state => state.has_tags).length > 24) return false;
  const removed = new Set<number>();
  for (const file of affected) {
    const tags = states.get(file.id)?.has_tags ? await getTagsForFile(file.id) : [];
    if (!Array.isArray(tags) || !isCurrent()) return false;
    if (!tags.some(tag => removal.branch.has(Number(tag.id)))) removed.add(file.id);
  }
  if (!removed.size) return true;
  const oldIndex = selectedItemIndex.value;
  let nextIndex = oldIndex;
  let removedSize = 0;
  const remaining = fileList.value.filter((file, index) => {
    if (!removed.has(file?.id)) return true;
    if (index < oldIndex) nextIndex--;
    removedSize += getMediaItemSize(file);
    return false;
  });

  // Offset-based requests started before the removal can no longer fill these slots.
  const nextRequest = ++currentContentRequestId;
  countedFolderRequestId.value = nextRequest;
  visibleRangeSeqId++;
  const range = lastVisibleRange;
  lastVisibleRange = { start: -1, end: -1 };
  fileList.value = remaining;
  totalFileCount.value = Math.max(0, totalFileCount.value - removed.size);
  totalFileSize.value = Math.max(0, totalFileSize.value - removedSize);
  selectedItemIndex.value = Math.min(nextIndex, remaining.length - 1);
  if (selectMode.value) {
    for (const file of affected) {
      if (removed.has(file.id) && selectedFileIds.delete(file.id)) applySelectionDelta(file, -1);
    }
    lastSelectedIndex.value = -1;
    keyboardSelectionAnchorIndex.value = -1;
    if (selectedCount.value === 0) selectMode.value = false;
  }
  refreshFileGeometryLayout();
  if (selectedItemIndex.value === oldIndex && oldIndex >= 0) {
    void updateSelectedImage(oldIndex);
    if (!suppressImageViewerSync) void syncSelectionToImageViewer(oldIndex);
  }
  if (isPendingFileItem(fileList.value[selectedItemIndex.value])) {
    void fetchDataRange(selectedItemIndex.value, selectedItemIndex.value + 1);
  }
  markDedupSourceUpdated(nextRequest);
  void getCurrentQueryTimeLine().then(data => {
    if (currentContentRequestId === nextRequest) timelineData.value = data;
  });
  if (range.start >= 0 && fileList.value.length) {
    handleVisibleRangeUpdate({ startIndex: Math.min(range.start, fileList.value.length - 1),
      endIndex: Math.min(range.end, fileList.value.length - 1) });
  }
  return true;
}

async function syncTagStates(fileStates: TagFileState[]) {
  const filesById = new Map(
    fileList.value
      .filter(file => isRealFileItem(file))
      .map(file => [Number(file.id), file]),
  );
  for (const state of fileStates) {
    const file = filesById.get(Number(state.file_id));
    if (!file) continue;
    file.has_tags = Boolean(state.has_tags);
    file.tags = undefined;
  }

  const activeFile = fileList.value[selectedItemIndex.value];
  const activeState = fileStates.find(state => Number(state.file_id) === Number(activeFile?.id));
  if (activeFile && activeState) {
    activeFile.tags = activeState.has_tags ? ((await getTagsForFile(activeFile.id)) || []) : [];
    syncFileMetaToImageViewer(activeFile.id, {
      has_tags: activeFile.has_tags,
      tags: activeFile.tags,
    });
  }
}

async function handleCollectionsAdded({ fileIds = [], results, removedCollectionIds = [], failed = 0 }: { fileIds?: number[]; results: any[]; removedCollectionIds?: number[]; failed?: number }) {
  showAddToCollectionDialog.value = false;
  const addedFileIds = new Set(results.flatMap(result => result?.addedFileIds || []).map(Number));
  const skippedFileIds = new Set(results.flatMap(result => result?.skippedFileIds || []).map(Number));
  addedFileIds.forEach(fileId => skippedFileIds.delete(fileId));
  if (addedFileIds.size > 0) toast.success(t('collection.added_toast', { count: addedFileIds.size }));
  if (skippedFileIds.size > 0) toast.info(t('collection.already_exists_toast', { count: skippedFileIds.size }));
  if (addedFileIds.size > 0) {
    fileList.value.forEach(file => {
      if (!addedFileIds.has(Number(file?.id))) return;
      file.has_collections = true;
      file.collectionVersion = Number(file.collectionVersion || 0) + 1;
    });
    void tauriEmit('collection-files-dropped', { fileIds: [...addedFileIds] });
  }
  if (removedCollectionIds.length > 0) {
    const removedFileIds = fileIds.map(Number).filter((id: number) => id > 0 && !addedFileIds.has(id));
    for (const fileId of removedFileIds) {
      const collections = await getFileCollections(fileId);
      const hasCollections = Array.isArray(collections) && collections.length > 0;
      const file = fileList.value.find(f => Number(f?.id) === fileId);
      if (!file) continue;
      file.has_collections = hasCollections;
      // Bump even when still in another collection so FileInfo re-fetches the
      // now-shrunk membership list, not just when the badge flips on/off.
      file.collectionVersion = Number(file.collectionVersion || 0) + 1;
    }
  }
  if (currentQuerySource.value === 'collection' && removedCollectionIds.includes(Number(currentCollectionId.value))) {
    const removedIds = new Set(fileIds.map(Number));
    if (groupedModeActive.value) {
      void updateContent(true);
    } else {
      fileList.value = fileList.value.filter(file => !removedIds.has(Number(file?.id)));
      totalFileCount.value = fileList.value.length;
      totalFileSize.value = fileList.value.reduce((total, file) => total + getMediaItemSize(file), 0);
      selectedItemIndex.value = fileList.value.length > 0 ? Math.min(selectedItemIndex.value, fileList.value.length - 1) : -1;
    }
    void tauriEmit('collection-files-dropped', { collectionId: currentCollectionId.value });
  }
  if (failed > 0) toast.error(t('collection.add_failed_toast', { count: failed }));
}

function handleCollectionDeleted(collectionId: number) {
  if (Number(currentCollectionId.value) === Number(collectionId)) {
    libConfig.activePane = 'main';
    libConfig.collection.selectedId = null;
    config.main.sidebarIndex = SIDEBAR.LIBRARY;
    libConfig.library.item = LIB_ITEM.ALL;
  }
  // Deleting a collection changes has_collections for every file in it, so
  // refresh the file list to clear stale collection badges / membership.
  void tauriEmit('refresh-content');
}

// Track current thumbnail request to enable cancellation when switching folders
let currentThumbRequestId = 0;
let thumbnailRefreshVersion = 0;
let thumbnailPriorities = new Map<number, number>();
const checkedThumbnailFiles = new Set<number>();
// Files whose thumbnails were preloaded in the background; they stay "checked" outside the viewport.
const backgroundLoadedThumbnails = new Set<number>();
let rawThumbnailPolicyRevision = 0;
const appliedRawThumbnailPolicies = new Set<string>();

function invalidateRawThumbnailPolicy() {
  rawThumbnailPolicyRevision++;
  appliedRawThumbnailPolicies.clear();
  invalidateThumbnailRequests();
}
const thumbnailScheduler = createThumbnailScheduler({
  // Cache-read IPC has a separate budget from backend background generation.
  priority: (task: any) => task.requestId !== currentThumbRequestId ? null
    : thumbnailPriorities.get(Number(task.file.id)) ?? (task.viewportBound ? null : 2),
  loadBatch: (tasks: any[]) => getFileThumbs(tasks.map(({ file }) => ({ fileId: file.id })), tasks[0].thumbnailSize, tasks[0].forceRegenerate),
});

function invalidateThumbnailRequests() {
  currentThumbRequestId++;
  thumbnailPriorities.clear();
  checkedThumbnailFiles.clear();
  backgroundLoadedThumbnails.clear();
  thumbnailScheduler.refresh();
}

// How many items above and below the viewport get their thumbnails preloaded (a few screens,
// so that scrolling quickly meets already cached thumbnails).
function thumbnailPrefetchBuffer() {
  return Math.max(120, Math.min(visibleItemCount.value * 4, 400));
}

function refreshThumbnailViewport() {
  const start = Math.max(0, lastVisibleRange.start);
  const end = lastVisibleRange.end >= start ? lastVisibleRange.end
    : start + Math.max(1, visibleItemCount.value) - 1;
  const buffer = thumbnailPrefetchBuffer();
  const rows = gridRows.value;
  const priorities = new Map<number, number>();
  for (let index = Math.max(0, start - buffer); index <= Math.min(rows.length - 1, end + buffer); index++) {
    const row = rows[index];
    const file = isItemRow(row) ? row.file : row;
    if (isRealFileItem(file)) priorities.set(Number(file.id), index >= start && index <= end ? 0 : 1);
  }
  for (const id of checkedThumbnailFiles) { if (!priorities.has(id) && !backgroundLoadedThumbnails.has(id)) checkedThumbnailFiles.delete(id); }
  thumbnailPriorities = priorities;
  thumbnailScheduler.refresh();
}

onBeforeUnmount(() => {
  currentThumbRequestId++;
  thumbnailScheduler.dispose();
});
function preserveLoadedThumbnails(files: any[]) {
  const thumbnailsById = new Map<number, string>();
  for (const file of fileList.value || []) {
    const fileId = Number(file?.id || 0);
    if (fileId > 0 && file?.thumbnail) {
      thumbnailsById.set(fileId, file.thumbnail);
    }
  }

  return (files || []).map((file: any) => {
    const fileId = Number(file?.id || 0);
    if (!file?.thumbnail && fileId > 0) {
      const thumbnail = thumbnailsById.get(fileId);
      if (thumbnail) return { ...file, thumbnail };
    }
    return file;
  });
}

// All grid loads share one queue with centrally capped batch size and concurrency.
async function getFileListThumb(files: any[], { bustCache = false, viewportBound = true, batch = 0 } = {}) {
  const requestId = currentThumbRequestId;
  const thumbnailSize = config.settings.thumbnailSize;
  const refreshVersion = bustCache ? ++thumbnailRefreshVersion : 0;
  const group = `${requestId}:${thumbnailSize}:${refreshVersion}`;
  refreshThumbnailViewport();

  const candidates = files.filter((file: any) => isRealFileItem(file)
    && (bustCache || !file.thumbnail || file.rawThumbnailStale || !checkedThumbnailFiles.has(Number(file.id)))
    && (!viewportBound || thumbnailPriorities.has(Number(file.id))));
  const load = async (file: any) => {
    // Explicit setting changes survive file-object replacement and album switches.
    const policyKey = Number(file.file_type) === 3 && rawThumbnailPolicyRevision > 0
      ? `${rawThumbnailPolicyRevision}:${libConfig._libraryId}:${file.id}` : '';
    const forceRegenerate = !!policyKey && !appliedRawThumbnailPolicies.has(policyKey);
    const cached = getCachedThumbnailDataUrl(file.id, thumbnailSize);
    if (!bustCache && !forceRegenerate && cached && checkedThumbnailFiles.has(Number(file.id))) {
      file.thumbnail = cached;
      file.rawThumbnailStale = false;
      return;
    }
    try {
      // group includes the refresh version, keeping forced refreshes independent.
      const batchGroup = forceRegenerate ? `${group}:raw-policy` : group;
      const key = `${batchGroup}:${file.id}:${file.modified_at || 0}`;
      checkedThumbnailFiles.add(Number(file.id));
      if (forceRegenerate) appliedRawThumbnailPolicies.add(policyKey);
      const thumb = await thumbnailScheduler.request(key, batchGroup, {
        file, requestId, thumbnailSize, viewportBound, forceRegenerate,
      });
      if (forceRegenerate && thumb === undefined) appliedRawThumbnailPolicies.delete(policyKey);
      if (!thumb || requestId !== currentThumbRequestId) return;
      if (thumb.error_code === 0) {
        file.thumbnail = getThumbnailDataUrl(thumb, thumbnailPlaceholder, bustCache, thumbnailSize, Number(file.modified_at || 0));
        file.rawThumbnailStale = false;
      } else if (thumb.error_code === 1) {
        file.rawThumbnailStale = false;
        file.thumbnail = thumbnailPlaceholder;
      }
    } catch (error) {
      if (forceRegenerate) appliedRawThumbnailPolicies.delete(policyKey);
      checkedThumbnailFiles.delete(Number(file.id));
      console.log('Error fetching thumbnail:', error);
    }
  };
  // Large explicit refreshes retain offscreen demand, but enqueue just one batch
  // at a time. Visible work can take priority before the next batch is submitted.
  const windowSize = viewportBound ? Math.max(1, candidates.length) : (batch > 0 ? batch : 4);
  for (let start = 0; start < candidates.length; start += windowSize) {
    if (requestId !== currentThumbRequestId) return;
    await Promise.all(candidates.slice(start, start + windowSize).map(load));
  }
}

// Open the image viewer window
async function openImageViewer(
  index: number,
  newViewer = false,
  syncFromFileListChange = false,
  options: { rightIndex?: number; forceSplitCount?: 2 | 4; files?: any[] } = {}
) {

  const webViewLabel = 'imageviewer';

  const isCompareRequest = Array.isArray(options.files);
  // Content refreshes are for the normal viewer only. Preserve an active
  // comparison session until the user explicitly opens a normal viewer again.
  if (!isCompareRequest && imageViewerSession.value.mode === 'compare' && !newViewer) return;
  // A viewer that was left with its list is not changed by what the main window does (list or selection changes).
  if (!isCompareRequest && !newViewer && isViewerDetached(webViewLabel)) return;

  if (isCompareRequest) {
    imageViewerSession.value = {
      mode: 'compare',
      files: options.files!,
    };
  } else {
    imageViewerSession.value = { mode: 'normal' };
  }

  const viewerFiles = isCompareRequest ? options.files! : fileList.value;
  const fileCount = viewerFiles.length;
  const isRealFile = (item: any) => !!item && !item.isPlaceholder && typeof item.id === 'number';
  const getRealFileAt = (targetIndex: number) => {
    if (targetIndex < 0 || targetIndex >= fileCount) return null;
    const file = viewerFiles[targetIndex];
    return isRealFile(file) ? file : null;
  };
  const getNextImageFilePath = (targetIndex: number) => {
    const file = getRealFileAt(targetIndex + 1);
    return file?.file_type === 1 ? file.file_path : '';
  };

  let leftIndex = index;
  let rightIndex = -1;

  if (syncFromFileListChange) {
    if (fileCount === 0) {
      leftIndex = -1;
      rightIndex = -1;
    } else if (fileCount === 1) {
      leftIndex = 0;
      rightIndex = 0;
    } else {
      leftIndex = 0;
      rightIndex = 1;
    }
  }
  if (typeof options.rightIndex === 'number') {
    rightIndex = options.rightIndex;
  }
  const compareSplitCount = options.forceSplitCount;
  const compareMode = typeof compareSplitCount === 'number';
  if (compareSplitCount) {
    if (rightIndex < 0 && fileCount > 0) {
      rightIndex = Math.min(leftIndex + 1, fileCount - 1);
    }
  }

  const leftFile = getRealFileAt(leftIndex);
  const rightFile = getRealFileAt(rightIndex);
  const leftFileId = leftFile ? leftFile.id : 0;
  const rightFileId = rightFile ? rightFile.id : 0;
  const leftNextFilePath = getNextImageFilePath(leftIndex);
  const rightNextFilePath = getNextImageFilePath(rightIndex);
  
  // create a new window if it doesn't exist
  let imageWindow = await WebviewWindow.getByLabel(webViewLabel);
  let windowLabel = webViewLabel;
  if (!newViewer && config.settings.multipleImageViewers && imageWindow && await imageWindow.isMinimized()) return;
  if (newViewer && !isCompareRequest && config.settings.multipleImageViewers && imageWindow) {
    // Several viewers allowed: reuse one that is not minimized, otherwise open another.
    const viewers = (await getAllWebviewWindows()).filter((w) => w.label.startsWith('imageviewer'));
    let usable: WebviewWindow | null = null;
    for (const w of viewers) {
      if (!(await w.isMinimized())) { usable = w; break; }
    }
    if (usable) {
      imageWindow = usable;
    } else {
      imageWindow = null;
      windowLabel = `imageviewer-${Date.now()}`;
    }
  }
  const viewerLabel = imageWindow ? imageWindow.label : windowLabel;
  if (isCompareRequest) viewerBindings.delete(viewerLabel);
  else if (newViewer) bindViewerList(viewerLabel);
  if (!isCompareRequest && (imageWindow || newViewer)) noteViewerShows(viewerLabel, leftFileId, leftIndex);
  if (!imageWindow) {
    if (newViewer) {
      const forceSplitParam = compareSplitCount || 0;
      const compareModeParam = compareMode ? 1 : 0;
      imageWindow = new WebviewWindow(windowLabel, {
        url: `/image-viewer?fileId=${leftFileId}&fileIndex=${leftIndex}&fileCount=${fileCount}&rightFileId=${rightFileId}&rightFileIndex=${rightIndex}&forceSplitCount=${forceSplitParam}&compareFileCount=${compareMode ? fileCount : 0}&compareMode=${compareModeParam}&nextFilePath=${encodeURIComponent(leftNextFilePath)}&neighborFilePaths=${encodeURIComponent(JSON.stringify(getNeighborImagePaths(leftIndex, viewerFiles)))}&rightNextFilePath=${encodeURIComponent(rightNextFilePath)}`,
        title: 'Lap Image Viewer',
        width: 1200,
        height: 800,
        minWidth: 800,
        minHeight: 600,
        resizable: true,
        visible: false, // Start hidden, will show after mount
        transparent: true, // Prevent white flash on show (Tauri 2.x workaround)
        decorations: isMac,
        zoomHotkeysEnabled: true, // Windows WebView2: needed for touchpad pinch-to-zoom
        ...(isMac && {
          titleBarStyle: 'overlay',
          hiddenTitle: true,
          minimizable: true,
        }),
      });

      imageWindow.once('tauri://created', () => {
        isImageViewerWindowOpen.value = true;
        console.log('ImageViewer window created');
        videoRef.value?.pause();  // pause video playing in preview pane
      });

      imageWindow.once('tauri://close-requested', () => {
        if (windowLabel === 'imageviewer') isImageViewerWindowOpen.value = false;
        viewerBindings.delete(windowLabel);
        imageWindow?.close();
      });

      imageWindow.once('tauri://error', (e) => {
        console.error('Error creating ImageViewer window:', e);
      });
    }
  } else {    // update the existing window
    isImageViewerWindowOpen.value = true;
    await imageWindow.emit('update-img', { 
      targetLabel: imageWindow.label,
      fileId: leftFileId, 
      fileIndex: leftIndex,   // selected file index
      fileCount: fileCount, // total files length
      nextFilePath: leftNextFilePath,
      neighborFilePaths: getNeighborImagePaths(leftIndex, viewerFiles),
      pane: 'left',
      resetSplit: newViewer,
      compareMode: newViewer ? compareMode : undefined,
      compareFileCount: compareMode ? fileCount : undefined,
      forceSplitCount: compareSplitCount,
      // filePath: encodedFilePath, 
      // nextFilePath: nextEncodedFilePath,
    });

    if (syncFromFileListChange || rightIndex >= 0) {
      await imageWindow.emit('update-img', {
        targetLabel: imageWindow.label,
        fileId: rightFileId,
        fileIndex: rightIndex,
        fileCount: fileCount,
        nextFilePath: rightNextFilePath,
        pane: 'right',
      });
    }

    if (compareMode && compareSplitCount === 4) {
      const emitComparisonPane = async (pane: 'bottomLeft' | 'bottomRight', paneIndex: number) => {
        const paneFile = getRealFileAt(paneIndex);
        await imageWindow.emit('update-img', {
          targetLabel: imageWindow.label,
          fileId: paneFile?.id || 0,
          fileIndex: paneFile ? paneIndex : -1,
          fileCount,
          nextFilePath: paneFile ? getNextImageFilePath(paneIndex) : '',
          pane,
        });
      };
      await emitComparisonPane('bottomLeft', 2);
      // A three-image comparison intentionally leaves the fourth pane blank.
      await emitComparisonPane('bottomRight', 3);
    }

    if(newViewer) {
      imageWindow.show();
    }
    videoRef.value?.pause();  // pause video playing in preview pane
  }
}

// The main window shows the list of a viewer again: the viewer follows it again (it ignores the deletions of other
// lists while it keeps its own).
watch(() => currentListKey(), (key) => {
  for (const [label, binding] of viewerBindings) {
    if (binding.key !== key || !binding.ids) continue;
    binding.ids = null;
    binding.idsPromise = null;
    binding.items.clear();
    binding.verified = false;
    void WebviewWindow.getByLabel(label).then(win => win?.emit('viewer-list-attached', { targetLabel: win.label }));
  }
});

// Push the main-window selection to an open (normal-mode) image viewer, reusing
// the existing update-img channel. Gated on isImageViewerWindowOpen so a
// selection change does no async window lookup when no viewer is open, and it
// re-checks the selection after the await so the latest index wins when the
// user navigates rapidly (out-of-order getByLabel resolutions cannot regress
// the viewer to a stale image).
async function syncSelectionToImageViewer(index: number) {
  if (!isImageViewerWindowOpen.value) return;
  if (imageViewerSession.value.mode !== 'normal') return;
  if (!isRealFileItem(fileList.value[index])) return;
  if (isViewerDetached('imageviewer')) return;          // the viewer keeps the list it was opened from
  const imageWindow = await WebviewWindow.getByLabel('imageviewer');
  if (!imageWindow || selectedItemIndex.value !== index) return;
  // With several viewers allowed, a minimized viewer keeps its photo.
  if (config.settings.multipleImageViewers && await imageWindow.isMinimized()) return;
  const file = fileList.value[index];
  const next = fileList.value[index + 1];
  noteViewerShows(imageWindow.label, file.id, index);
  imageWindow.emit('update-img', {
    targetLabel: imageWindow.label,
    fileId: file.id,
    fileIndex: index,
    fileCount: fileList.value.length,
    nextFilePath: next && !next.isPlaceholder && next.file_type === 1 ? next.file_path : '',
    neighborFilePaths: getNeighborImagePaths(index),
    pane: 'left',
  });
}

let montageSaveAsContext: SaveAsContext | null = null;
let montageSourceFolder = '';

// selected images, including the ones not loaded in the view yet
async function getMontageImages() {
  return ((await getActionableSelectedItemsForAction()) || []).filter((item: any) => item.file_type !== 2);
}

let montageOpening = false;

async function openMontage() {
  if (!await requireCurrentOriginals()) return;
  // one montage at a time: bring the open one to the front
  if (montageOpening) return;
  const openWindow = await WebviewWindow.getByLabel('montage');
  if (openWindow) {
    await openWindow.unminimize();
    await openWindow.setFocus();
    return;
  }
  montageOpening = true;
  try {
    await createMontageWindow();
  } finally {
    montageOpening = false;
  }
}

async function createMontageWindow() {
  const images = await getMontageImages();
  const imageIds = images.map((item: any) => Number(item.id));
  if (imageIds.length < 2) {
    toast.warning(t('msgbox.montage.not_enough_photos'));
    return;
  }
  if (imageIds.length > MONTAGE_MAX_PHOTOS) {
    toast.warning(t('msgbox.montage.too_many_photos', { count: MONTAGE_MAX_PHOTOS }));
  }

  // the save dialog proposes the first photo's folder, like the image editor's "save as new"
  montageSaveAsContext = getCurrentSaveAsContext(images[0]);
  montageSourceFolder = getFolderPath(images[0].file_path);

  const parentWindow = getCurrentWebviewWindow();
  const [size, position, scaleFactor] = await Promise.all([
    parentWindow.innerSize(), parentWindow.outerPosition(), parentWindow.scaleFactor(),
  ]);
  const { width, height } = size.toLogical(scaleFactor);
  const { x, y } = position.toLogical(scaleFactor);

  const newWindow = new WebviewWindow('montage', {
    url: `/montage?fileIds=${imageIds.slice(0, MONTAGE_MAX_PHOTOS).join(',')}`,
    title: 'Montage',
    width,
    height,
    x,
    y,
    minWidth: 800,
    minHeight: 500,
    resizable: true,
    maximizable: false,
    visible: false,
    transparent: true,
    decorations: isMac,
    ...(isMac && {
      titleBarStyle: 'overlay',
      hiddenTitle: true,
      minimizable: false,
    }),
  });

  // wait until the window exists, so a second click finds it
  await new Promise<void>(resolve => {
    newWindow.once('tauri://created', () => {
      newWindow.show();
      resolve();
    });
    newWindow.once('tauri://error', () => resolve());
  });
}

async function openImageEditor(index: number) {
  const file = fileList.value[index];
  if (!file || ![1, 3].includes(Number(file.file_type)) || isPreviewOnlyDocument(file.file_path)) return;
  if (!await requireOriginalFiles([file])) return;
  const fileId = Number(file.id || 0);
  if (fileId <= 0) return;

  imageEditorSaveAsContexts.set(fileId, getCurrentSaveAsContext(file));

  const webViewLabel = 'imageeditor';
  const imageWindow = await WebviewWindow.getByLabel(webViewLabel);
  if (imageWindow) {
    await imageWindow.emit('update-file', { fileId });
    imageWindow.show();
    imageWindow.setFocus();
    return;
  }

  const newWindow = new WebviewWindow(webViewLabel, {
    url: `/image-editor?fileId=${fileId}`,
    title: 'Image Editor',
    width: 1100,
    height: 700,
    minWidth: 800,
    minHeight: 500,
    resizable: true,
    maximizable: false,
    visible: false,
    transparent: true,
    decorations: isMac,
    ...(isMac && {
      titleBarStyle: 'overlay',
      hiddenTitle: true,
      minimizable: false,
    }),
  });

  newWindow.once('tauri://created', () => {
    newWindow?.show();
  });

}

const printImageView = ref<InstanceType<typeof PrintImage> | null>(null);

async function printImage(index: number) {
  const selectedFile = fileList.value[index];
  if (!selectedFile?.file_path || !await requireOriginalFiles([selectedFile])) return;

  const fileId = Number(selectedFile.id || 0);
  const fileType = Number(selectedFile.file_type || 1);

  try {
    const source = shouldUseBackendPreview(selectedFile.file_path, fileType)
      ? getPreviewUrl(
        fileId,
        selectedFile.file_path,
        false,
        Number(selectedFile.modified_at || 0),
      )
      : getAssetSrc(selectedFile.file_path, Number(selectedFile.modified_at || 0));
    await printImageView.value?.print(source);
  } catch (error) {
    console.error('Failed to prepare image for printing:', error);
  }
}

/// Dragging the film strip view splitter
// function startDraggingfilmStripView(event: MouseEvent) {
//   isDraggingFilmStripView.value = true;
//   document.addEventListener('mousemove', handleMouseMove);
//   document.addEventListener('mouseup', stopDragging);
// }

/// Dragging the info panel splitter
function startDraggingInfoPanelSplitter(event: MouseEvent) {
  isDraggingInfoPanel.value = true;
  rightPanelDragStartX.value = event.clientX;
  rightPanelDragStartWidth.value = Number(config.rightPanel.width || 360);
  document.addEventListener('mousemove', handleMouseMove);
  document.addEventListener('mouseup', stopDragging);
}

/// handle mouse move event
function handleMouseMove(event: MouseEvent) {
  if (isDraggingInfoPanel.value) {
    const deltaX = rightPanelDragStartX.value - event.clientX;
    const newWidth = rightPanelDragStartWidth.value + deltaX;
    config.rightPanel.width = clampRightPanelWidth(newWidth);
  }
}

function stopDragging() {
  // isDraggingFilmStripView.value = false;
  isDraggingInfoPanel.value = false;
  rightPanelDragStartX.value = 0;
  rightPanelDragStartWidth.value = 0;
  document.removeEventListener('mousemove', handleMouseMove);
  document.removeEventListener('mouseup', stopDragging);
}

const emit = defineEmits<{ startupReady: []; showInAlbum: [file: any] }>();
let startupReadyEmitted = false;
watch([contentReady, showWelcomeContent], ([ready, welcome]) => {
  if (startupReadyEmitted || (!ready && !welcome)) return;
  startupReadyEmitted = true;
  void nextTick(() => requestAnimationFrame(() => requestAnimationFrame(() => emit('startupReady'))));
}, { immediate: true });

defineExpose({
  focusContent: activateContentPane,
  refreshCenteredGridLayout: refreshGridLayoutPreservingScroll,
  selectAll: selectAllInCurrentList,
  getFocusedFileId,
  getFocusedFile,
  isViewSettled,
  isQuickViewOpen: () => showQuickView.value,
  requestFocusFile,
});
</script>

<style scoped>
.selection-bar-enter-active,
.selection-bar-leave-active {
  transition: opacity 0.2s ease-out, transform 0.2s ease-out;
}

.selection-bar-enter-from,
.selection-bar-leave-to {
  opacity: 0;
  transform: translateY(4px);
}

.selection-bar-leave-active {
  pointer-events: none;
}

@media (prefers-reduced-motion: reduce) {
  .selection-bar-enter-active,
  .selection-bar-leave-active { transition: none; }
}

.drop-overlay {
  position: absolute;
  inset: 0;
  z-index: 100;
  display: flex;
  align-items: center;
  justify-content: center;
  background: rgba(59, 130, 246, 0.12);
  border: 3px dashed rgba(59, 130, 246, 0.5);
  border-radius: 8px;
  pointer-events: none;
  backdrop-filter: blur(2px);
}

.drop-overlay-content {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
  color: rgba(59, 130, 246, 0.9);
  font-size: 1.1rem;
  font-weight: 500;
}
</style>
