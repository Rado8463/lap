<template>
  <div class="w-screen h-screen flex flex-col bg-base-300 text-base-content/70 overflow-hidden">
    <!-- Title Bar -->
    <TitleBar :titlebar="$t('sidebar.settings')" :resizable="false" viewName="Settings" class="shrink-0 z-50" />

    <div class="flex flex-1 overflow-hidden relative">
      <!-- Sidebar -->
      <div class="w-40 m-1 p-2 bg-base-200/30 flex flex-col rounded-box overflow-y-auto narrow-scrollbar shrink-0 select-none">
        <div
          v-for="tab in settingsTabs"
          :key="tab.id"
          :class="[
            'px-3 py-2 rounded-box cursor-pointer transition-colors duration-200 font-medium flex items-center',
            config.settings.tabIndex === tab.id
              ? 'bg-base-100 text-primary' 
              : 'hover:text-base-content hover:bg-base-100/30'
          ]"
          @click="config.settings.tabIndex = tab.id"
        >
          {{ $t(tab.label) }}
        </div>
      </div>

      <!-- Main Content -->
      <div class="p-2 mr-1 mb-2 flex-1 overflow-y-auto narrow-scrollbar bg-base-300 cursor-default select-none">
          
        <!-- General Tab -->
        <div v-if="config.settings.tabIndex === SETTINGS_TAB.GENERAL" class="flex flex-col space-y-2">
          
          <!-- languange -->
          <div class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.general.section_language') }}</span>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.general.select_language') }}</div>
                <div v-if="config.settings.language !== 'en'" class="text-xs text-base-content/30">Select language</div>
              </div>
              <select class="select  select-bordered select-sm min-w-32" :value="config.settings.language" @change="changeLanguage(($event.target as HTMLSelectElement).value)">
                <option v-for="(lang, index) in languages" :key="index" :value="lang.value">{{ lang.label }}</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.general.date_time_format') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-40" v-model="config.settings.dateTimeFormat">
                <option v-for="option in dateTimeFormatOptions" :key="option.value" :value="option.value">{{ option.label }}</option>
              </select>
            </div>
          </div>

          <!-- appearance -->
          <div class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.general.section_appearance') }}</span>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.general.appearance') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model="config.settings.appearance">
                <option v-for="(item, index) in appearanceOptions" :key="index" :value="item.value">{{ item.label }}</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.general.theme') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model="currentTheme">
                <option v-for="(option, index) in themeOptions" :key="index" :value="option.value">{{ option.label }}</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.general.accent_color') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.general.accent_color_hint') }}</div>
              </div>
              <div class="flex items-center gap-2">
                <input type="color" class="h-8 w-12 cursor-pointer rounded-box border border-base-content/20 bg-transparent p-0.5"
                  :value="config.settings.accentColor || '#3b82f6'"
                  @input="config.settings.accentColor = $event.target.value" />
                <button class="btn btn-ghost btn-sm" :disabled="!config.settings.accentColor" @click="config.settings.accentColor = ''">
                  {{ $t('settings.general.accent_color_reset') }}
                </button>
              </div>
            </div>
            <div v-for="item in sidebarToggleItems" :key="item.key" class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ item.label }}</div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" :checked="config.settings[item.key] === true" @change="config.settings[item.key] = $event.target.checked" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.general.font_size') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model="config.settings.scale">
                <option v-for="(option, index) in scaleOptions" :key="index" :value="option.value">{{ option.label }}</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.general.tree_font_size') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.general.tree_font_size_hint') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-32" :value="Number(config.settings.treeFontScale || 100)" @change="config.settings.treeFontScale = Number($event.target.value)">
                <option v-for="pct in [80, 85, 90, 95, 100, 110]" :key="pct" :value="pct">{{ pct }} %</option>
              </select>
            </div>
          </div>

          <!-- display -->
          <div class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.general.section_interface') }}</span>
            </div>
            <div v-if="isWin || isLinux" class="flex items-center justify-between p-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.general.hide_title_bar') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.general.hide_title_bar_hint') }}</div>
              </div>
              <input type="checkbox" class="toggle toggle-primary toggle-sm" :checked="config.settings.titleBarHidden !== false" @change="config.settings.titleBarHidden = $event.target.checked" />
            </div>
            <div class="flex items-center justify-between p-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.general.show_tool_tip') }}</div>
              </div>
              <input type="checkbox" class="toggle toggle-primary toggle-sm" v-model="config.settings.showToolTip" />
            </div>
            <div class="flex items-center justify-between p-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.general.show_status_bar') }}</div>
              </div>
              <div class="flex shrink-0 items-center gap-2">
                <button
                  :disabled="!config.settings.showStatusBar"
                  class="btn btn-sm btn-ghost rounded-box bg-base-100 border border-base-content/30 text-base-content/70 hover:text-base-content"
                  @click="showStatusBarFieldsDialog = true"
                >
                  {{ $t('statusbar.customize') }}
                </button>
                <input
                  v-model="config.settings.showStatusBar"
                  type="checkbox"
                  class="toggle toggle-primary toggle-sm"
                  :aria-label="$t('settings.general.show_status_bar')"
                />
              </div>
            </div>
            <div class="flex items-center justify-between p-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.general.auto_hide_bars') }}</div>
              </div>
              <input type="checkbox" class="toggle toggle-primary toggle-sm" v-model="config.settings.autoHideBars" />
            </div>
            <div class="flex items-center justify-between p-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.general.activate_main_on_viewer_close') }}</div>
              </div>
              <input type="checkbox" class="toggle toggle-primary toggle-sm" v-model="config.settings.activateMainOnViewerClose" />
            </div>
            <div class="flex items-center justify-between p-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.general.multiple_image_viewers') }}</div>
              </div>
              <input type="checkbox" class="toggle toggle-primary toggle-sm" v-model="config.settings.multipleImageViewers" />
            </div>
            <div v-if="isWin" class="flex items-center justify-between p-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.general.prepared_viewer') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.general.prepared_viewer_hint') }}</div>
              </div>
              <input type="checkbox" class="toggle toggle-primary toggle-sm" v-model="config.settings.preparedViewer" />
            </div>
            <div class="flex items-center justify-between p-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.general.sync_log') }}</div>
                <div v-if="syncLogPath" class="text-xs text-base-content/50 break-all select-text">{{ syncLogPath }}</div>
              </div>
              <input type="checkbox" class="toggle toggle-primary toggle-sm" v-model="config.settings.syncLog" />
            </div>
          </div>

        </div>

        <!-- Grid Tab -->
        <div v-else-if="config.settings.tabIndex === SETTINGS_TAB.GRID" class="flex flex-col space-y-2">

          <!-- grid view -->
          <div class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.grid.section_grid') }}</span>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.highlight_current') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.grid.highlight_current_hint') }}</div>
              </div>
              <div class="flex items-center gap-2">
                <template v-if="config.settings.thumbHighlightEnabled">
                  <input type="color" class="h-8 w-12 cursor-pointer rounded bg-transparent" v-model="config.settings.thumbHighlightColor" />
                </template>
                <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.thumbHighlightEnabled" />
              </div>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.scrollbar_narrow') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.grid.scrollbar_narrow_hint') }}</div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.scrollbarNarrow" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.album_cover_icons') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.grid.album_cover_icons_hint') }}</div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" :checked="config.settings.albumCoverIcons !== false" @change="config.settings.albumCoverIcons = $event.target.checked" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.highlight_bar') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.grid.highlight_bar_hint') }}</div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.thumbHighlightBar" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.style') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model="config.settings.grid.style">
                <option v-for="(option, index) in gridStyleOptions" :key="index" :value="option.value">{{ option.label }}</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.scaling') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model="config.settings.grid.scaling" :disabled="config.settings.grid.style !== 0 && config.settings.grid.style !== 1">
                <option v-for="(option, index) in gridScalingOptions" :key="index" :value="option.value">{{ option.label }}</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.thumbnail_corners') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model="config.settings.grid.thumbnailCorners">
                <option v-for="option in thumbnailCornerOptions" :key="option.value" :value="option.value">{{ option.label }}</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.inner_zoom') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.grid.inner_zoom_hint') }}</div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" :checked="config.settings.thumbInnerZoom !== false" @change="config.settings.thumbInnerZoom = $event.target.checked" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.enlarge_selected') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.grid.enlarge_selected_hint') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model.number="config.settings.thumbEnlargePct">
                <option :value="100">{{ $t('settings.grid.enlarge_off') }}</option>
                <option v-for="pct in [110, 115, 120, 125, 130, 140]" :key="pct" :value="pct">{{ pct }} %</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.enlarge_hover') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.grid.enlarge_hover_hint') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model.number="config.settings.thumbHoverEnlargePct">
                <option :value="100">{{ $t('settings.grid.enlarge_off') }}</option>
                <option v-for="pct in [110, 115, 120, 125, 130, 140]" :key="pct" :value="pct">{{ pct }} %</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.show_thumbnail_badges') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model="config.settings.grid.thumbnailBadge">
                <option v-for="option in thumbnailBadgeOptions" :key="option.value" :value="option.value">{{ option.label }}</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.justified_last_row_match') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.grid.justified_last_row_match_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.grid.justifiedLastRowMatch" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.size_per_folder') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.grid.size_per_folder_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.grid.sizePerFolder" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.sort_per_folder') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.grid.sort_per_folder_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.grid.sortPerFolder" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.filter_per_folder') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.grid.filter_per_folder_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.grid.filterPerFolder" />
            </div>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.library_album_link') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.grid.library_album_link_hint') }}
                </div>
              </div>
              <select class="select select-bordered select-sm min-w-32 shrink-0" v-model="config.settings.grid.libraryAlbumLink">
                <option value="select">{{ $t('settings.grid.library_album_link_select') }}</option>
                <option value="album">{{ $t('settings.grid.library_album_link_album') }}</option>
                <option value="off">{{ $t('settings.grid.library_album_link_off') }}</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.show_viewport_badges') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.grid.show_viewport_badges_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.grid.viewportBadges" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.show_upscale_badges') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.grid.show_upscale_badges_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.grid.upscaleBadges" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.label_primary') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model="config.settings.grid.labelPrimary" :disabled="config.settings.grid.style !== 0">
                  <option v-for="(option, index) in gridLabelOptions" :key="index" :value="option.value">{{ option.label }}</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.label_secondary') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model="config.settings.grid.labelSecondary" :disabled="config.settings.grid.style !== 0">
                  <option v-for="(option, index) in gridLabelOptions" :key="index" :value="option.value">{{ option.label }}</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.card_bg') }}</div>
              </div>
              <div class="flex items-center gap-2">
                <input type="color" class="w-8 h-6 p-0 border-0 bg-transparent cursor-pointer" v-model="config.settings.grid.cardBgColor" :disabled="config.settings.grid.style !== 0 || !config.settings.grid.cardBgEnabled" />
                <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.grid.cardBgEnabled" :disabled="config.settings.grid.style !== 0" />
              </div>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.card_aspect') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model="config.settings.grid.cardAspect" :disabled="config.settings.grid.style !== 0">
                <option v-for="option in cardAspectOptions" :key="option.label" :value="option.value">{{ option.label }}</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.label_lines') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model="config.settings.grid.labelLines" :disabled="config.settings.grid.style !== 0">
                <option v-for="n in [1, 2, 3]" :key="n" :value="n">{{ n }}</option>
              </select>
            </div>
          </div>

          <!-- filmstrip -->
          <div class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.grid.filmstrip_view.title') }}</span>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.filmstrip_view.preview_position') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model="config.settings.grid.previewPosition">
                <option v-for="(option, index) in filmStripViewPreviewPositionOptions" :key="index" :value="option.value">{{ option.label }}</option>
              </select>
            </div>
          </div>

          <!-- map -->
          <div class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.grid.section_map') }}</span>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.grid.map_marker_size') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model="config.settings.mapMarkerSize">
                <option v-for="(option, index) in mapMarkerSizeOptions" :key="index" :value="option.value">{{ option.label }}</option>
              </select>
            </div>
          </div>

        </div>

        <!-- Viewer Tab -->
        <div v-else-if="config.settings.tabIndex === SETTINGS_TAB.IMAGE_VIEW" class="flex flex-col space-y-2">

          <!-- navigation -->
          <div class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.image_view.section_navigation') }}</span>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.mouse_wheel') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model="config.settings.mouseWheelMode">
                <option v-for="(item, index) in wheelOptions" :key="index" :value="item.value">
                  {{ item.label }}
                </option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.navigator_view') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model="config.settings.navigatorViewMode">
                  <option v-for="(option, index) in navigatorViewModeOptions" :key="index" :value="option.value">{{ option.label }}</option>
              </select>
            </div>
            <div v-if="config.settings.navigatorViewMode === 5" class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.navigator_zoom_threshold') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.image_view.navigator_zoom_threshold_hint') }}</div>
              </div>
              <div class="flex shrink-0 items-center gap-2">
                <input type="number" min="1" max="10000" step="1" class="input input-bordered input-sm w-20 text-right" v-model.number="config.settings.navigatorZoomThreshold" />
                <span class="text-sm text-base-content/50">%</span>
              </div>
            </div>
            <div v-if="config.settings.navigatorViewMode === 5" class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.navigator_portrait_threshold') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.image_view.navigator_portrait_threshold_hint') }}</div>
              </div>
              <div class="flex shrink-0 items-center gap-2">
                <input type="number" min="1" max="100" step="1" class="input input-bordered input-sm w-20 text-right" v-model.number="config.settings.navigatorPortraitVisibleThreshold" />
                <span class="text-sm text-base-content/50">%</span>
              </div>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.navigator_view__size') }}</div>
              </div>
                <select class="select select-bordered select-sm min-w-32" v-model="config.settings.navigatorViewSize">
                  <option v-for="(option, index) in navigatorViewSizeOptions" :key="index" :value="option.value">{{ option.label }}</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.navigator_adaptive_size') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.navigator_adaptive_size_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.navigatorAdaptiveSize" />
            </div>
            <label class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <span class="flex flex-col gap-0.5 text-sm leading-5">
                <span>{{ $t('image_viewer.sharpness_grid') }}</span>
                <span class="text-xs text-base-content/30">{{ $t('image_viewer.sharpness_grid_hint') }}</span>
              </span>
              <input type="checkbox" class="toggle toggle-primary toggle-sm" v-model="config.settings.navigatorSharpnessGrid" />
            </label>
          </div>

          <!-- view -->
          <div class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.image_view.section_view') }}</span>
            </div>
            <div v-if="!standaloneProcess" class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.view_background') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.view_background_hint') }}
                </div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model="config.settings.viewBackground">
                <option v-for="option in viewBackgroundOptions" :key="option.value" :value="option.value">{{ option.label }}</option>
              </select>
            </div>
            <div v-if="standaloneProcess" class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.general.show_status_bar') }}</div>
              </div>
              <button
                class="btn btn-sm btn-ghost rounded-box bg-base-100 border border-base-content/30 text-base-content/70 hover:text-base-content"
                @click="showStatusBarFieldsDialog = true"
              >
                {{ $t('statusbar.customize') }}
              </button>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.fit_no_upscale') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.fit_no_upscale_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.fitNoUpscale" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.pan_beyond_edges') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.pan_beyond_edges_hint') }}
                </div>
              </div>
              <select class="select select-bordered select-sm min-w-40" v-model.number="panBeyondEdgesMode">
                <option :value="0">{{ $t('image_viewer.pan_mode_off') }}</option>
                <option :value="1">{{ $t('image_viewer.pan_mode_vertical') }}</option>
                <option :value="2">{{ $t('image_viewer.pan_mode_free') }}</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.flick_pan') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.flick_pan_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" :checked="config.settings.flickPan !== false" @change="config.settings.flickPan = $event.target.checked" />
            </div>
            <div v-if="config.settings.flickPan !== false" class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.flick_strength') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model.number="config.settings.flickStrengthPct">
                <option v-for="pct in [25, 30, 35, 40, 45, 50, 55, 60, 65, 70, 75, 100]" :key="pct" :value="pct">{{ pct }} %</option>
              </select>
            </div>
            <div v-if="config.settings.flickPan !== false" class="flex flex-col gap-1 px-1">
              <div v-for="row in flickParamRows" :key="row.key" class="flex items-center justify-between rounded-box hover:bg-base-100/10 transition-colors duration-200">
                <div class="flex flex-col gap-0.5 text-sm leading-5">
                  <div>{{ $t(`settings.image_view.flick_${row.label}`) }}</div>
                  <div class="text-xs text-base-content/30">{{ $t(`settings.image_view.flick_${row.label}_hint`) }}</div>
                </div>
                <input type="number" class="input input-bordered input-sm w-24" :min="row.min" :max="row.max" :step="row.step" v-model.number="config.settings[row.key]" />
              </div>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.loading_background') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.loading_background_hint') }}
                </div>
              </div>
              <div class="flex items-center gap-2">
                <input type="color" class="h-8 w-12 cursor-pointer rounded bg-transparent" v-model="config.settings.loadingBackgroundColor" />
                <button class="btn btn-ghost btn-sm" @click="config.settings.loadingBackgroundColor = '#000000'">{{ $t('settings.image_view.transparency_color_reset') }}</button>
              </div>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.transparency_color') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.transparency_color_hint') }}
                </div>
              </div>
              <div class="flex items-center gap-2">
                <input type="color" class="h-8 w-12 cursor-pointer rounded bg-transparent" v-model="config.settings.transparencyColor" />
                <button class="btn btn-ghost btn-sm" @click="config.settings.transparencyColor = '#5a5a5a'">{{ $t('settings.image_view.transparency_color_reset') }}</button>
              </div>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.transparency_checker') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.transparency_checker_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.transparencyChecker" />
            </div>
            <div v-if="config.settings.transparencyChecker" class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="text-sm leading-5">{{ $t('settings.image_view.transparency_checker_colors') }}</div>
              <div class="flex items-center gap-2">
                <input type="color" class="h-8 w-12 cursor-pointer rounded bg-transparent" v-model="config.settings.transparencyCheckerA" />
                <input type="color" class="h-8 w-12 cursor-pointer rounded bg-transparent" v-model="config.settings.transparencyCheckerB" />
                <select class="select select-bordered select-sm" v-model.number="config.settings.transparencyCheckerSize">
                  <option v-for="n in [4, 8, 12, 16, 24, 32]" :key="n" :value="n">{{ n }} px</option>
                </select>
              </div>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.zoom_step_cursor') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.zoom_step_cursor_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" :checked="config.settings.zoomStepAtCursor !== false" @change="config.settings.zoomStepAtCursor = $event.target.checked" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.click_to_zoom') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.click_to_zoom_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.clickToZoom" />
            </div>
            <div v-if="config.settings.clickToZoom" class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.click_to_zoom_delay') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.click_to_zoom_delay_hint') }}
                </div>
              </div>
              <input type="number" min="0" max="1000" step="10" class="input input-bordered input-sm w-24 text-right" v-model.number="config.settings.clickToZoomDelayMs" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.pan_key_step') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.pan_key_step_hint') }}
                </div>
              </div>
              <input type="number" min="0.5" max="25" step="0.5" class="input input-bordered input-sm w-24 text-right" v-model.number="config.settings.panKeyStepPct" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.viewport_lock_mode') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.viewport_lock_mode_hint') }}
                </div>
              </div>
              <select class="select select-bordered select-sm min-w-40" v-model.number="config.settings.viewportLockMode">
                <option :value="0">{{ $t('settings.image_view.viewport_lock_mode_block') }}</option>
                <option :value="1">{{ $t('settings.image_view.viewport_lock_mode_free') }}</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.viewport_lock_carry') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.viewport_lock_carry_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.viewportLockCarry" />
            </div>
            <div v-if="!standaloneProcess" class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.shift_advance_metadata') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.shift_advance_metadata_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.shiftAdvanceMetadata" />
            </div>
            <div v-if="!standaloneProcess" class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.rating_removal_notice') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.rating_removal_notice_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.ratingRemovalNotice" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.viewer_title_info') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.viewer_title_info_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.viewerTitleInfo" />
            </div>
            <div v-if="!standaloneProcess" class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.dbl_click_new_window') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.dbl_click_new_window_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.dblClickNewWindow" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.slide_show_transition') }}</div>
              </div>
                <select class="select select-bordered select-sm min-w-32" v-model="config.settings.slideShowTransition">
                  <option v-for="(option, index) in slideShowTransitionOptions" :key="index" :value="option.value">{{ option.label }}</option>
              </select>
            </div>
          </div>

          <!-- tooltips -->
          <div class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.image_view.section_tooltips') }}</span>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.show_load_timing') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.show_load_timing_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.showLoadTiming" />
            </div>
            <div v-if="config.settings.showLoadTiming" class="flex flex-col gap-1 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="text-sm leading-5">{{ $t('settings.image_view.load_timing_fields') }}</div>
              <div class="flex flex-wrap gap-x-4 gap-y-1">
                <label v-for="field in loadTimingFieldList" :key="`lt-${field}`" class="flex items-center gap-1.5 text-xs cursor-pointer">
                  <input type="checkbox" class="checkbox checkbox-xs" :checked="loadTimingHas(field)" @change="toggleLoadTimingField(field, ($event.target as HTMLInputElement).checked)" />
                  {{ $t(`settings.image_view.load_timing_field_${field}`) }}
                </label>
              </div>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.info_tip') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.info_tip_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" :checked="config.settings.infoTipEnabled !== false" @change="config.settings.infoTipEnabled = $event.target.checked" />
            </div>
            <template v-if="config.settings.infoTipEnabled !== false">
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.info_tip_separate_boxes') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.info_tip_separate_boxes_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.infoTipSeparateBoxes" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.info_tip_zoom_decimal') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.info_tip_zoom_decimal_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.infoTipZoomDecimal" />
            </div>
            <div v-for="line in [1, 2, 3]" :key="`infotip-${line}`" class="flex flex-col gap-1 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="text-sm leading-5">{{ $t(`settings.image_view.info_tip_line${line}`) }}</div>
              <div class="flex flex-wrap gap-x-4 gap-y-1">
                <label v-for="field in infoTipFieldList" :key="`${line}-${field}`" class="flex items-center gap-1.5 text-xs cursor-pointer">
                  <input type="checkbox" class="checkbox checkbox-xs" :checked="infoTipHas(line as 1 | 2 | 3, field)" @change="toggleInfoTipField(line as 1 | 2 | 3, field, ($event.target as HTMLInputElement).checked)" />
                  {{ $t(`settings.image_view.info_tip_field_${field}`) }}
                </label>
              </div>
            </div>
            </template>
          </div>

          <!-- image processing -->
          <div class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.image_view.section_processing') }}</span>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.hybrid_preview') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.hybrid_preview_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" :checked="config.settings.hybridPreview !== false" @change="config.settings.hybridPreview = $event.target.checked" />
            </div>
            <div v-if="!standaloneProcess" class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.hybrid_disk_cache') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.hybrid_disk_cache_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" :checked="config.settings.hybridDiskCache !== false" @change="config.settings.hybridDiskCache = $event.target.checked" />
            </div>
            <div v-if="!standaloneProcess && config.settings.hybridDiskCache !== false" class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.hybrid_disk_cache_albums_only') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.hybrid_disk_cache_albums_only_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" :checked="config.settings.hybridDiskCacheAlbumsOnly !== false" @change="config.settings.hybridDiskCacheAlbumsOnly = $event.target.checked" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.hybrid_filter') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.hybrid_filter_hint') }}
                </div>
              </div>
              <select class="select select-bordered select-sm min-w-40" v-model.number="config.settings.hybridFilter">
                <option :value="0">Lanczos</option>
                <option :value="1">{{ $t('settings.image_view.hybrid_filter_cubic') }}</option>
                <option :value="2">Mitchell</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.hybrid_sharpness') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.hybrid_sharpness_hint') }}
                </div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model.number="config.settings.hybridSharpness">
                <option :value="0">0 ({{ $t('settings.image_view.hybrid_sharpness_soft') }})</option>
                <option :value="20">20</option>
                <option :value="40">40</option>
                <option :value="60">60</option>
                <option :value="80">80</option>
                <option :value="100">100 ({{ $t('settings.image_view.hybrid_sharpness_sharp') }})</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.hybrid_tile_sharpness') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.hybrid_tile_sharpness_hint') }}
                </div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model.number="config.settings.hybridTileSharpness">
                <option :value="0">0 ({{ $t('settings.image_view.hybrid_sharpness_soft') }})</option>
                <option :value="10">10</option>
                <option :value="20">20</option>
                <option :value="30">30</option>
                <option :value="40">40</option>
                <option :value="60">60</option>
                <option :value="80">80</option>
                <option :value="100">100 ({{ $t('settings.image_view.hybrid_sharpness_sharp') }})</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.zoom_pixelated') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.zoom_pixelated_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.zoomPixelated" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.hide_cursor_idle') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.hide_cursor_idle_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.hideCursorIdle" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.hybrid_tiles') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.hybrid_tiles_hint') }}
                </div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model.number="config.settings.hybridTileMegapixels">
                <option :value="0">{{ $t('settings.image_view.hybrid_tiles_off') }}</option>
                <option :value="24">24 MP</option>
                <option :value="36">36 MP</option>
                <option :value="60">60 MP</option>
                <option :value="100">100 MP</option>
                <option :value="150">150 MP</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.hybrid_tile_prefetch') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.hybrid_tile_prefetch_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" :checked="config.settings.hybridTilePrefetch !== false" @change="config.settings.hybridTilePrefetch = $event.target.checked" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.hybrid_tile_progressive') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.hybrid_tile_progressive_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" :checked="config.settings.hybridTileProgressive !== false" @change="config.settings.hybridTileProgressive = $event.target.checked" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.hybrid_tile_quality') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.hybrid_tile_quality_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" :checked="config.settings.hybridTileQuality !== false" @change="config.settings.hybridTileQuality = $event.target.checked" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.jpeg_ram') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.jpeg_ram_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" :checked="config.settings.jpegRam !== false" @change="config.settings.jpegRam = $event.target.checked" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.jpeg_ram_max_mp') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.jpeg_ram_max_mp_hint') }}
                </div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model.number="config.settings.jpegRamMaxMp" :disabled="config.settings.jpegRam === false">
                <option :value="0">{{ $t('settings.image_view.jpeg_ram_no_limit') }}</option>
                <option :value="100">100 MP</option>
                <option :value="200">200 MP</option>
                <option :value="400">400 MP</option>
                <option :value="800">800 MP</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.jpeg_ram_budget') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.jpeg_ram_budget_hint') }}
                </div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model.number="config.settings.jpegRamBudgetMb" :disabled="config.settings.jpegRam === false">
                <option :value="0">{{ $t('settings.image_view.jpeg_ram_no_limit') }}</option>
                <option :value="1024">1 GB</option>
                <option :value="2048">2 GB</option>
                <option :value="4096">4 GB</option>
                <option :value="8192">8 GB</option>
                <option :value="16384">16 GB</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.hybrid_tile_center') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.hybrid_tile_center_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" :checked="config.settings.hybridTileCenter === true" @change="config.settings.hybridTileCenter = $event.target.checked" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.hybrid_tile_hover') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.hybrid_tile_hover_hint') }}
                </div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model.number="config.settings.hybridTileHoverMs">
                <option :value="0">{{ $t('settings.image_view.hybrid_tiles_off') }}</option>
                <option :value="500">0.5 s</option>
                <option :value="1000">1 s</option>
                <option :value="1500">1.5 s</option>
                <option :value="2000">2 s</option>
                <option :value="3000">3 s</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.hybrid_tile_hover_radius') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.hybrid_tile_hover_radius_hint') }}
                </div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model.number="config.settings.hybridTileHoverRadius">
                <option :value="10">10 px</option>
                <option :value="20">20 px</option>
                <option :value="30">30 px</option>
                <option :value="50">50 px</option>
                <option :value="100">100 px</option>
              </select>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.png_backend_preview') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.png_backend_preview_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" :checked="config.settings.pngBackendPreview !== false" @change="config.settings.pngBackendPreview = $event.target.checked" />
            </div>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.png_backend_min_mp') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.image_view.png_backend_min_mp_hint') }}</div>
              </div>
              <div class="flex shrink-0 items-center gap-2">
                <input type="number" min="0.5" max="100" step="0.5" class="input input-bordered input-sm w-20 text-right" :disabled="config.settings.pngBackendPreview === false" v-model.number="config.settings.pngBackendMinMp" />
                <span class="text-sm text-base-content/50">MP</span>
              </div>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.raster_warm') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.raster_warm_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.rasterWarm" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.stage_before_show') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.stage_before_show_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.stageBeforeShow" />
            </div>
          </div>

          <!-- top toolbar of the Image Viewer -->
          <div class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.image_view.section_toolbar') }}</span>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.toolbar_hide_on_loupe') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.toolbar_hide_on_loupe_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.toolbarHideOnLoupe" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.toolbar_icons_only') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.toolbar_icons_only_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.toolbarIconsOnlyPinned" />
            </div>
            <div v-if="config.settings.toolbarIconsOnlyPinned !== false" class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.toolbar_icons_adaptive') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.toolbar_icons_adaptive_hint') }}
                </div>
              </div>
              <select class="select select-bordered select-sm min-w-40" v-model="config.settings.toolbarIconsAdaptive">
                <option value="perIcon">{{ $t('settings.image_view.toolbar_icons_adaptive_per_icon') }}</option>
                <option value="all">{{ $t('settings.image_view.toolbar_icons_adaptive_all') }}</option>
                <option value="off">{{ $t('settings.image_view.toolbar_icons_adaptive_off') }}</option>
              </select>
            </div>
            <div v-if="config.settings.toolbarIconsOnlyPinned !== false && config.settings.toolbarIconsAdaptive !== 'off'" class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.toolbar_tone_theme_below') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.toolbar_tone_theme_below_hint') }}
                </div>
              </div>
              <div class="flex items-center gap-2">
                <span class="w-5 h-5 rounded border border-base-content/20" :style="{ backgroundColor: `rgb(${config.settings.toolbarToneThemeBelow},${config.settings.toolbarToneThemeBelow},${config.settings.toolbarToneThemeBelow})` }"></span>
                <input type="number" min="0" max="255" step="1" class="input input-bordered input-sm w-20" v-model.number="config.settings.toolbarToneThemeBelow" />
              </div>
            </div>
            <div v-if="config.settings.toolbarIconsOnlyPinned !== false && config.settings.toolbarIconsAdaptive !== 'off'" class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.toolbar_tone_black_from') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.toolbar_tone_black_from_hint') }}
                </div>
              </div>
              <div class="flex items-center gap-2">
                <span class="w-5 h-5 rounded border border-base-content/20" :style="{ backgroundColor: `rgb(${config.settings.toolbarToneBlackFrom},${config.settings.toolbarToneBlackFrom},${config.settings.toolbarToneBlackFrom})` }"></span>
                <input type="number" min="0" max="255" step="1" class="input input-bordered input-sm w-20" v-model.number="config.settings.toolbarToneBlackFrom" />
              </div>
            </div>
            <div v-if="config.settings.toolbarIconsOnlyPinned !== false && config.settings.toolbarIconsAdaptive !== 'off'" class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.toolbar_tone_darkgrey_from') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.toolbar_tone_darkgrey_from_hint') }}
                </div>
              </div>
              <div class="flex items-center gap-2">
                <span class="w-5 h-5 rounded border border-base-content/20" :style="{ backgroundColor: `rgb(${config.settings.toolbarToneDarkGreyFrom},${config.settings.toolbarToneDarkGreyFrom},${config.settings.toolbarToneDarkGreyFrom})` }"></span>
                <input type="number" min="0" max="256" step="1" class="input input-bordered input-sm w-20" v-model.number="config.settings.toolbarToneDarkGreyFrom" />
              </div>
            </div>
            <div v-if="config.settings.toolbarIconsOnlyPinned !== false && config.settings.toolbarIconsAdaptive !== 'off'" class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.toolbar_tone_darkgrey_color') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.toolbar_tone_darkgrey_color_hint') }}
                </div>
              </div>
              <div class="flex items-center gap-2">
                <span class="w-5 h-5 rounded border border-base-content/20" :style="{ backgroundColor: `rgb(${config.settings.toolbarToneDarkGreyColor},${config.settings.toolbarToneDarkGreyColor},${config.settings.toolbarToneDarkGreyColor})` }"></span>
                <input type="number" min="0" max="255" step="1" class="input input-bordered input-sm w-20" v-model.number="config.settings.toolbarToneDarkGreyColor" />
              </div>
            </div>
            <div v-if="config.settings.toolbarIconsOnlyPinned !== false" class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.toolbar_selected_plain') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.toolbar_selected_plain_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.toolbarSelectedNoBackground" />
            </div>
            <div v-if="config.settings.toolbarIconsOnlyPinned !== false" class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.toolbar_icons_shadow') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.toolbar_icons_shadow_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.toolbarIconsShadow" />
            </div>
          </div>

          <!-- video -->
          <div class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.image_view.section_video') }}</span>
            </div>
            <div class="flex items-center justify-between px-1 h-8 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.auto_play_video') }}</div>
              </div>
              <input type="checkbox" class="toggle toggle-primary toggle-sm" v-model="config.settings.autoPlayVideo" />
            </div>
            <div class="flex items-center justify-between px-1 h-8 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.loop_video') }}</div>
              </div>
              <input type="checkbox" class="toggle toggle-primary toggle-sm" v-model="config.settings.loopVideo" />
            </div>
          </div>

          <!-- external editor (Ctrl+Shift+X): the standalone viewer has no Advanced tab -->
          <section v-if="standaloneProcess" class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm" aria-labelledby="standalone-external-apps-settings">
            <h2 id="standalone-external-apps-settings" class="font-bold uppercase text-[10px] tracking-widest text-base-content/30">{{ $t('settings.advanced.external_app.section_external_apps') }}</h2>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="min-w-0 flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.advanced.external_app.manage_external_apps') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.advanced.external_app.manage_hint') }}</div>
              </div>
              <button class="btn btn-sm shrink-0" @click="showExternalAppsDialog = true">{{ $t('settings.advanced.external_app.choose_app') }}</button>
            </div>
          </section>

        </div>

        <!-- Upscaling Tab -->
        <div v-else-if="config.settings.tabIndex === SETTINGS_TAB.UPSCALER" class="flex flex-col space-y-2">
          <div class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.upscaler.section_upscaling') }}</span>
            </div>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.upscaler_auto') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.upscaler_auto_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.upscalerAuto" />
            </div>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.upscaler_program') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.upscaler_program_hint') }}
                </div>
              </div>
              <div class="flex items-center gap-1">
                <input type="text" class="input input-bordered input-sm w-72" spellcheck="false" v-model.lazy="config.settings.upscalerProgram" placeholder="C:\Tools\realesrgan-ncnn-vulkan.exe" />
                <button class="btn btn-sm" @click="browseUpscalerProgram">{{ $t('settings.image_view.upscaler_browse') }}</button>
              </div>
            </div>
            <div class="flex flex-col gap-2 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.upscaler_args') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.upscaler_args_hint') }}
                </div>
              </div>
              <input type="text" class="input input-bordered input-sm w-full font-mono text-xs" spellcheck="false" v-model.lazy="config.settings.upscalerArgs" :placeholder="UPSCALER_DEFAULT_ARGS" />
            </div>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.upscaler_model') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.upscaler_model_hint') }}
                </div>
              </div>
              <input type="text" class="input input-bordered input-sm w-72" spellcheck="false" v-model.lazy="config.settings.upscalerModel" :placeholder="UPSCALER_DEFAULT_MODEL" />
            </div>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.upscaler_model_manual') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.upscaler_model_manual_hint') }}
                </div>
              </div>
              <input type="text" class="input input-bordered input-sm w-72" spellcheck="false" v-model.lazy="config.settings.upscalerModelManual" :placeholder="$t('settings.image_view.upscaler_model_manual_placeholder')" />
            </div>
            <div class="flex flex-col gap-2 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.upscaler_model_manual2') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.upscaler_model_manual2_hint') }}
                </div>
                <div class="text-xs text-base-content/30 whitespace-pre-line">
                  {{ $t('settings.image_view.upscaler_model_manual2_options') }}
                </div>
              </div>
              <input type="text" class="input input-bordered input-sm w-full" spellcheck="false" v-model.lazy="config.settings.upscalerModelManual2" :placeholder="$t('settings.image_view.upscaler_model_manual2_placeholder')" />
            </div>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.upscaler_model_dir') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.upscaler_model_dir_hint') }}
                </div>
              </div>
              <div class="flex items-center gap-1">
                <input type="text" class="input input-bordered input-sm w-72" spellcheck="false" v-model.lazy="config.settings.upscalerModelDir" />
                <button class="btn btn-sm" @click="browseUpscalerModelDir">{{ $t('settings.image_view.upscaler_browse') }}</button>
              </div>
            </div>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.upscaler_gpu') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.upscaler_gpu_hint') }}
                </div>
              </div>
              <input type="text" class="input input-bordered input-sm w-24" spellcheck="false" v-model.lazy="config.settings.upscalerGpu" />
            </div>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.upscaler_scale') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.upscaler_scale_hint') }}
                </div>
              </div>
              <select class="select select-bordered select-sm min-w-24" v-model.number="config.settings.upscalerScale">
                <option :value="2">2×</option>
                <option :value="3">3×</option>
                <option :value="4">4×</option>
              </select>
            </div>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.upscaler_server') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.upscaler_server_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.upscalerServer" />
            </div>
            <div v-if="config.settings.upscalerServer !== false" class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.upscaler_idle') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.upscaler_idle_hint') }}
                </div>
              </div>
              <input type="number" min="0" max="1440" step="1" class="input input-bordered input-sm w-24" v-model.number="config.settings.upscalerIdleMinutes" />
            </div>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.upscale_studio_out_dir') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.upscale_studio_out_dir_hint') }}
                </div>
              </div>
              <div class="flex items-center gap-1">
                <input type="text" class="input input-bordered input-sm w-72" spellcheck="false" v-model.lazy="config.settings.upscaleStudioOutDir" />
                <button class="btn btn-sm" @click="browseStudioOutDir">{{ $t('settings.image_view.upscaler_browse') }}</button>
              </div>
            </div>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.upscale_supir_dir') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.upscale_supir_dir_hint') }}
                </div>
              </div>
              <div class="flex items-center gap-1">
                <input type="text" class="input input-bordered input-sm w-72" spellcheck="false" v-model.lazy="config.settings.upscaleSupirDir" />
                <button class="btn btn-sm" @click="browseSupirDir">{{ $t('settings.image_view.upscaler_browse') }}</button>
              </div>
            </div>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.upscale_cycle_notice') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.upscale_cycle_notice_hint') }}
                </div>
              </div>
              <select class="select select-bordered select-sm min-w-40" v-model="config.settings.upscaleCycleNotice">
                <option value="always">{{ $t('settings.image_view.upscale_cycle_notice_always') }}</option>
                <option value="noTooltip">{{ $t('settings.image_view.upscale_cycle_notice_no_tooltip') }}</option>
                <option value="never">{{ $t('settings.image_view.upscale_cycle_notice_never') }}</option>
              </select>
            </div>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.upscaler_cache') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.upscaler_cache_hint') }}
                </div>
              </div>
              <button class="btn btn-sm" @click="clearUpscalerCache">{{ $t('settings.image_view.upscaler_cache_clear') }}</button>
            </div>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.upscale_next_to_photos') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.upscale_next_to_photos_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.upscaleStoreNextToPhotos" />
            </div>
            <div v-if="config.settings.upscaleStoreNextToPhotos !== false" class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.upscale_move_to_photos') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.upscale_move_to_photos_hint') }}
                </div>
              </div>
              <button class="btn btn-sm" :disabled="upscaleMoving" @click="moveUpscaledToPhotos">{{ $t('settings.image_view.upscale_move_to_photos_button') }}</button>
            </div>
          </div>
        </div>

        <!-- RAW Tab -->
        <div v-else-if="config.settings.tabIndex === SETTINGS_TAB.RAW" class="flex flex-col space-y-2">
          <div class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.raw.section_pairs') }}</span>
            </div>
            <div class="flex items-center justify-between gap-3 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <label for="raw-group-pairs" class="min-w-0 flex flex-col gap-0.5 text-sm leading-5">
                <span>{{ $t('settings.browse.group_raw_jpeg_pairs') }}</span>
                <span class="text-xs text-base-content/30">{{ $t('settings.browse.group_raw_jpeg_pairs_hint') }}</span>
              </label>
              <input id="raw-group-pairs" type="checkbox" class="toggle toggle-primary toggle-sm shrink-0" v-model="config.settings.groupRawJpegPairs" />
            </div>
            <div v-if="config.settings.groupRawJpegPairs" class="flex items-center justify-between gap-3 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <label for="raw-pair-source" class="min-w-0 flex flex-col gap-0.5 text-sm leading-5">
                <span>{{ $t('settings.raw.pair_source') }}</span>
                <span class="text-xs text-base-content/30">{{ $t('settings.raw.pair_source_hint') }}</span>
              </label>
              <select id="raw-pair-source" class="select select-bordered select-sm w-40 shrink-0 max-w-full" v-model="config.settings.rawPairDisplaySource">
                <option value="jpeg">{{ $t('settings.raw.pair_jpeg') }}</option>
                <option value="raw">RAW</option>
              </select>
            </div>
          </div>
          <div class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span id="raw-preview-heading" class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.raw.preview_mode') }}</span>
            </div>
            <div v-for="field in rawPreviewFields" :key="field.key" class="flex items-center justify-between gap-3 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <label :for="field.key" class="min-w-0 flex flex-col gap-0.5 text-sm leading-5">
                <span>{{ $t('settings.raw.' + field.key) }}</span>
                <span v-if="field.hint" class="text-xs text-base-content/30">{{ $t('settings.raw.' + field.hint) }}</span>
              </label>
              <select :id="field.key" class="select select-bordered select-sm w-48 shrink-0 max-w-full" v-model="config.settings[field.key]">
                <option v-for="option in field.options" :key="option" :value="option">{{ $t('settings.raw.option_' + option) }}</option>
              </select>
            </div>
          </div>
        </div>

        <!-- Metadata Tab -->
        <SettingsMetadata v-else-if="config.settings.tabIndex === SETTINGS_TAB.METADATA" />

        <!-- Search Tab -->
        <div v-else-if="config.settings.tabIndex === SETTINGS_TAB.IMAGE_SEARCH" class="flex flex-col overflow-hidden space-y-2">

          <!-- image search -->
          <div v-if="false" class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.image_search.search_image') }}</span>
            </div>
            <div class="flex items-start justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="min-w-0 flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_search.search_model') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ imageSearchModelHint }}
                </div>
              </div>
              <select
                class="select select-bordered select-sm min-w-36 shrink-0"
                :value="config.settings.imageSearch.model"
                :disabled="isDownloadingMultilingualModel"
                @change="onImageSearchModelChange"
              >
                <option
                  v-for="option in imageSearchModelOptions"
                  :key="option.value"
                  :value="option.value"
                >
                  {{ option.label }}
                </option>
              </select>
            </div>
            <div v-if="isDownloadingMultilingualModel" class="px-1 pt-1 space-y-1">
              <div class="flex items-center justify-between text-xs text-base-content/30">
                <span>{{ $t('settings.image_search.downloading_multilingual_model') }}</span>
                <span>{{ multilingualModelDownloadSizeText }}</span>
              </div>
              <div class="flex items-center gap-2">
                <progress
                  class="progress progress-primary h-1.5 flex-1"
                  :value="multilingualModelDownloadProgress"
                  max="100"
                ></progress>
                <button
                  class="btn btn-ghost btn-xs h-6 min-h-0 w-6 p-0 text-base-content/30 hover:text-base-content"
                  :title="$t('image_viewer.toolbar.pause')"
                  :aria-label="$t('image_viewer.toolbar.pause')"
                  @click="cancelMultilingualModelDownload"
                >
                  <IconClose class="w-3.5 h-3.5" />
                </button>
              </div>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_search.similarity') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.image_search.similarity_hint') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-32" v-model="config.settings.imageSearch.thresholdIndex">
                <option v-for="(option, index) in similarityOptions" :key="index" :value="option.value">{{ option.label }}</option>
              </select>
            </div>
          </div>

          <!-- similar photos -->
          <div v-if="false" class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.similar_photos.title') }}</span>
            </div>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="min-w-0 flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.similar_photos.grouping_strictness') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.similar_photos.grouping_strictness_hint') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-32 shrink-0" v-model="similarPhotoGroupingThresholdIndex">
                <option v-for="(option, index) in similarPhotoGroupingOptions" :key="index" :value="option.value">{{ option.label }}</option>
              </select>
            </div>
          </div>

          <!-- face recognition -->
          <div v-if="false" class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.face_recognition.title') }}</span>
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div class="flex items-center">
                  <div>{{ $t('settings.face_recognition.enable') }}</div>
                  <span class="ml-2 px-1.5 h-5 inline-flex items-center rounded-box text-[10px] font-semibold tracking-[0.08em] text-warning border border-warning/30 bg-warning/10 cursor-default">
                    BETA
                  </span>
                </div>
                <div class="text-xs text-base-content/30">{{ $t('settings.face_recognition.beta_hint') }}</div>
              </div>
              <input type="checkbox" class="toggle toggle-primary toggle-sm" v-model="config.settings.face.enabled" />
            </div>
            <div v-if="config.settings.face.enabled" class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div class="flex items-center">
                  <div>{{ $t('settings.face_recognition.similarity') }}</div>
                  <span class="ml-2 px-1.5 h-5 inline-flex items-center rounded-box text-[10px] font-semibold tracking-[0.08em] text-warning border border-warning/30 bg-warning/10 cursor-default">
                    BETA
                  </span>
                </div>
                <div class="text-xs text-base-content/30">{{ $t('settings.face_recognition.cluster_threshold_hint') }}</div>
              </div>
                <select class="select select-bordered select-sm min-w-32" v-model="config.settings.face.clusterThresholdIndex" :disabled="!config.settings.face.enabled">
                  <option v-for="(option, index) in faceClusterOptions" :key="index" :value="option.value">{{ option.label }}</option>
              </select>
            </div>
          </div>
        </div>

        <!-- Advanced Tab -->
        <div v-else-if="config.settings.tabIndex === SETTINGS_TAB.ADVANCED" class="flex flex-col space-y-2">
          <section class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm" aria-labelledby="external-apps-settings">
            <h2 id="external-apps-settings" class="font-bold uppercase text-[10px] tracking-widest text-base-content/30">{{ $t('settings.advanced.external_app.section_external_apps') }}</h2>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="min-w-0 flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.advanced.external_app.manage_external_apps') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.advanced.external_app.manage_hint') }}</div>
              </div>
              <button class="btn btn-sm shrink-0" @click="showExternalAppsDialog = true">{{ $t('settings.advanced.external_app.choose_app') }}</button>
            </div>
          </section>

          <section class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm" aria-labelledby="behavior-settings">
            <h2 id="behavior-settings" class="font-bold uppercase text-[10px] tracking-widest text-base-content/30">{{ $t('settings.advanced.behavior_section') }}</h2>
            <div v-if="false" class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.advanced.ai_search_enabled') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.advanced.ai_search_enabled_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" :checked="config.settings.aiSearchEnabled === true" @change="config.settings.aiSearchEnabled = $event.target.checked" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.advanced.detect_motion_photos') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.advanced.detect_motion_photos_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" :checked="config.settings.detectMotionPhotos === true" @change="config.settings.detectMotionPhotos = $event.target.checked" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.advanced.focus_grid_after_click') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.advanced.focus_grid_after_click_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" :checked="config.settings.focusGridAfterAlbumClick !== false" @change="config.settings.focusGridAfterAlbumClick = $event.target.checked" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.auto_rescan') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.auto_rescan_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" :checked="config.settings.autoRescanOnOpen !== false" @change="config.settings.autoRescanOnOpen = $event.target.checked" />
            </div>
            <div class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.image_view.info_in_window') }}</div>
                <div class="text-xs text-base-content/30">
                  {{ $t('settings.image_view.info_in_window_hint') }}
                </div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" v-model="config.settings.infoInWindow" />
            </div>
          </section>

          <section class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm" aria-labelledby="file-delete-settings">
            <h2 id="file-delete-settings" class="font-bold uppercase text-[10px] tracking-widest text-base-content/30">{{ $t('settings.advanced.file_delete_section') }}</h2>
            <label class="flex items-start justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <span class="min-w-0 flex flex-col gap-0.5 text-sm leading-5">
                <span>{{ $t('settings.advanced.file_delete_behavior') }}</span>
                <span class="text-xs text-base-content/30">{{ $t(config.settings.fileDeleteBehavior === 'permanent' ? 'settings.advanced.file_delete_permanent_hint' : 'settings.advanced.file_delete_trash_hint') }}</span>
              </span>
              <select v-model="config.settings.fileDeleteBehavior" class="select select-bordered select-sm w-auto min-w-36 shrink-0">
                <option value="trash">{{ $t('msgbox.move_to_trash.title') }}</option>
                <option value="permanent">{{ $t('msgbox.permanent_delete.title') }}</option>
              </select>
            </label>
            <label class="flex items-start justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <span class="min-w-0 flex flex-col gap-0.5 text-sm leading-5">
                <span>{{ $t('settings.advanced.confirm_file_delete') }}</span>
                <span class="text-xs text-base-content/30">{{ $t('settings.advanced.confirm_file_delete_hint') }}</span>
              </span>
              <input type="checkbox" class="toggle toggle-sm" :checked="config.settings.confirmFileDelete !== false" @change="config.settings.confirmFileDelete = $event.target.checked" />
            </label>
          </section>


          <!-- thumbnail cache -->
          <div class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.advanced.thumbnail_cache.section_thumbnail_cache') }}</span>
            </div>

            <!-- cache location -->
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="min-w-0 flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.advanced.thumbnail_cache.current_location') }}</div>
                <div class="text-xs text-base-content/30 truncate" :title="thumbnailCacheDir">
                  {{ hasCustomThumbnailCache ? thumbnailCacheDir : $t('settings.database.system_default') }}
                </div>
                <div v-if="!thumbnailCacheAvailable" class="text-xs text-warning" role="status">
                  {{ $t('settings.advanced.thumbnail_cache.unavailable') }}
                </div>
              </div>
              <div class="shrink-0 flex items-center gap-2">
                <button
                  class="btn btn-sm btn-ghost rounded-box bg-base-100 border border-base-content/30 text-base-content/70 hover:text-base-content"
                  :disabled="isChangingThumbnailCache || isChangingDbStorage"
                  @click="chooseThumbnailCacheDir"
                >
                  {{ isChangingThumbnailCache ? $t('tooltip.loading') : $t('settings.database.change_location') }}
                </button>
                <TButton
                  v-if="hasCustomThumbnailCache"
                  :icon="IconRestore"
                  :buttonSize="'small'"
                  :disabled="isChangingThumbnailCache || isChangingDbStorage"
                  :tooltip="$t('settings.database.restore_default_location')"
                  @click="prepareThumbnailMigration(null)"
                />
              </div>
            </div>

            <!-- cache quality -->
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="min-w-0 flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.advanced.thumbnail_cache.thumbnail_quality') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.advanced.thumbnail_cache.thumbnail_quality_hint') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-40 shrink-0" :value="config.settings.thumbnailSize" @change="onThumbnailSizeChange">
                <option v-for="option in thumbnailQualityOptions" :key="option.value" :value="option.value">{{ option.label }}</option>
              </select>
            </div>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="min-w-0 flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.advanced.thumbnail_cache.generation_limit') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.advanced.thumbnail_cache.generation_limit_hint') }}</div>
              </div>
              <input type="number" min="1" max="16" step="1" class="input input-bordered input-sm w-20 shrink-0 text-right" v-model.number="config.settings.thumbGenerationLimit" />
            </div>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="min-w-0 flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.advanced.thumbnail_cache.background_load') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.advanced.thumbnail_cache.background_load_hint') }}</div>
              </div>
              <input type="checkbox" class="toggle toggle-sm shrink-0" v-model="config.settings.thumbnailBackgroundLoad" />
            </div>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="min-w-0 flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.advanced.thumbnail_cache.disk_keep_cache') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.advanced.thumbnail_cache.disk_keep_cache_hint') }}</div>
              </div>
              <input type="checkbox" class="toggle toggle-sm shrink-0" v-model="config.settings.diskKeepBrowseCache" />
            </div>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10">
              <div class="min-w-0 text-sm leading-5">
                <div>{{ $t(cleanupKey + '.title') }}</div>
                <div class="text-xs text-base-content/30">{{ $t(cleanupKey + '.hint') }}</div>
              </div>
              <button
                class="btn btn-sm btn-ghost rounded-box bg-base-100 border border-base-content/30 shrink-0"
                :disabled="!cleanupLibraryCount || cleanupOpen || isChangingThumbnailCache || isChangingDbStorage"
                @click="cleanThumbnailCache"
              >
                {{ $t(cleanupKey + '.button') }}
              </button>
            </div>
          </div>

          <!-- data -->
          <div class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.database.section_storage') }}</span>
            </div>

            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="min-w-0 flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.database.current_location') }}</div>
                <div class="text-xs text-base-content/30 truncate" :title="dbStorageDir || ''">
                  {{ hasCustomDbStorage ? (dbStorageDir || '-') : $t('settings.database.system_default') }}
                </div>
              </div>
              <div class="shrink-0 flex items-center gap-2">
                <button
                  class="btn btn-sm btn-ghost rounded-box bg-base-100 border border-base-content/30 text-base-content/70 hover:text-base-content"
                  :disabled="isChangingDbStorage || isChangingThumbnailCache"
                  @click="selectDbStorageDir"
                >
                  {{ isChangingDbStorage ? $t('tooltip.loading') : $t('settings.database.change_location') }}
                </button>
                <TButton
                  v-if="hasCustomDbStorage"
                  :icon="IconRestore"
                  :buttonSize="'small'"
                  :disabled="isChangingDbStorage || isChangingThumbnailCache"
                  :tooltip="$t('settings.database.restore_default_location')"
                  @click="restoreDefaultDbStorageDir"
                />
              </div>
            </div>

            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.database.backup_title') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.database.backup_hint') }}</div>
              </div>
              <button
                class="btn btn-sm btn-ghost rounded-box bg-base-100 border border-base-content/30 text-base-content/70 hover:text-base-content"
                @click="showBackupDialog = true"
              >
                {{ $t('settings.database.backup') }}
              </button>
            </div>

            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.database.restore_title') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.database.restore_hint') }}</div>
              </div>
              <button
                class="btn btn-sm btn-ghost rounded-box bg-base-100 border border-base-content/30 text-base-content/70 hover:text-base-content"
                @click="showRestoreDialog = true"
              >
                {{ $t('settings.database.restore') }}
              </button>
            </div>
          </div>

          <!-- map -->
          <div class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.advanced.map.section_map') }}</span>
            </div>
            <div class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="min-w-0 flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.advanced.map.map_provider') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.advanced.map.map_provider_hint') }}</div>
              </div>
              <select class="select select-bordered select-sm min-w-40 shrink-0" v-model="config.settings.mapProvider">
                <option v-for="option in mapProviderOptions" :key="option.value" :value="option.value">{{ option.label }}</option>
              </select>
            </div>
            <div v-if="config.settings.mapProvider === 'tianditu'" class="flex items-center justify-between gap-4 px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="min-w-0 flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.advanced.map.tianditu_token') }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.advanced.map.tianditu_token_hint') }}</div>
              </div>
              <div class="flex shrink-0 items-center gap-2">
                <div class="relative">
                  <input
                    v-model="tiandituTokenInput"
                    class="input input-bordered input-sm min-w-40 w-48"
                    type="text"
                    spellcheck="false"
                    autocomplete="off"
                    :placeholder="$t('settings.advanced.map.tianditu_token_placeholder')"
                    @input="onTiandituTokenInput"
                    @keydown.enter.prevent="commitTiandituToken"
                    @blur="commitTiandituToken"
                  >
                </div>
                <span
                  v-if="tiandituTokenStatus !== 'idle'"
                  class="min-w-20 text-xs whitespace-nowrap"
                  :class="tiandituTokenStatusClass"
                >
                  {{ tiandituTokenStatusLabel }}
                </span>
              </div>
            </div>
          </div>

          <!-- diagnostics -->
          <!-- <div class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.advanced.section_diagnostics') }}</span>
            </div>
            <div class="flex items-center justify-between p-1 rounded-box hover:bg-base-100/10 transition-colors duration-200">
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.advanced.debug_mode') }}</div>
              </div>
              <input type="checkbox" class="toggle toggle-primary toggle-sm" v-model="config.settings.debugMode" />
            </div>
          </div> -->
        </div>

        <!-- Shortcuts Tab -->
        <div v-else-if="config.settings.tabIndex === SETTINGS_TAB.SHORTCUTS" class="@container flex flex-col space-y-2">
          <div class="flex items-center justify-between gap-2 px-1 text-xs text-base-content/40">
            <span>{{ $t('settings.shortcuts.rebind_hint') }}</span>
            <button class="btn btn-xs btn-ghost" @click="resetAllShortcuts">{{ $t('settings.shortcuts.reset_all') }}</button>
          </div>
          <div
            v-for="section in shortcutSections"
            :key="section.key"
            class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm"
          >
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ section.title }}</span>
            </div>
            <div class="sr-only" role="list">
              <div v-for="item in section.items" :key="item.actionId" role="listitem">
                <div v-for="(row, rowIndex) in item.rows" :key="rowIndex">
                  {{ row.label }}: {{ row.keys.join(' ') }}
                </div>
              </div>
            </div>
            <div class="flex flex-col @[36rem]:flex-row @[36rem]:gap-4" aria-hidden="true">
              <div
                v-for="(column, columnIndex) in section.columns"
                :key="columnIndex"
                class="contents @[36rem]:block @[36rem]:flex-1 @[36rem]:min-w-0"
              >
                <div
                  v-for="item in column"
                  :key="item.actionId"
                  :style="{ order: item.order }"
                  class="mb-1"
                >
                  <div
                    v-for="(row, rowIndex) in item.rows"
                    :key="rowIndex"
                    class="min-h-9 flex items-center justify-between gap-4 px-1 py-1 rounded-box hover:bg-base-100/10 transition-colors duration-200"
                  >
                    <div class="min-w-0 text-sm leading-5">{{ row.label }}</div>
                    <div
                      class="shrink-0 flex items-center gap-1"
                      :class="rowIndex === 0 && isRebindable(item.actionId) ? 'cursor-pointer' : ''"
                      @click="rowIndex === 0 && startCapture(item.actionId)"
                    >
                      <span
                        v-if="rowIndex === 0 && capturingAction === item.actionId"
                        class="h-7 px-2 inline-flex items-center rounded-box border border-primary/60 text-xs font-semibold text-primary"
                      >{{ $t('settings.shortcuts.press_key') }}</span>
                      <template v-else>
                        <span
                          v-if="rowIndex === 0 && row.keys.length === 0"
                          class="h-7 px-2 inline-flex items-center rounded-box border border-dashed border-base-content/15 text-xs text-base-content/30"
                        >{{ $t('settings.shortcuts.not_assigned') }}</span>
                        <span
                          v-for="(key, keyIndex) in row.keys"
                          :key="keyIndex"
                          class="min-w-7 h-7 px-2 inline-flex items-center justify-center rounded-box border border-base-content/10 bg-base-100/40 text-xs font-semibold shadow-sm"
                          :class="rowIndex === 0 && isShortcutOverridden(item.actionId) ? 'text-primary' : 'text-base-content/30'"
                        >
                          {{ key }}
                        </span>
                      </template>
                      <button
                        v-if="rowIndex === 0 && row.keys.length > 0 && isRebindable(item.actionId)"
                        class="btn btn-ghost btn-xs"
                        :title="$t('settings.shortcuts.remove')"
                        @click.stop="removeShortcut(item.actionId)"
                      >✕</button>
                      <button
                        v-if="rowIndex === 0 && isShortcutOverridden(item.actionId)"
                        class="btn btn-ghost btn-xs"
                        :title="$t('settings.shortcuts.reset')"
                        @click.stop="resetShortcut(item.actionId)"
                      >↺</button>
                    </div>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>
        <!-- Test Tab -->
        <div v-else-if="config.settings.tabIndex === SETTINGS_TAB.TEST" class="flex flex-col space-y-2">
          <div class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
            <div class="flex items-center gap-2 text-base-content/30">
              <span class="font-bold uppercase text-[10px] tracking-widest">{{ $t('settings.test.section') }}</span>
            </div>
            <div class="text-xs text-base-content/40 px-1">{{ $t('settings.test.intro') }}</div>
            <div
              v-for="key in testSwitches"
              :key="key"
              class="flex items-center justify-between px-1 rounded-box hover:bg-base-100/10 transition-colors duration-200"
            >
              <div class="flex flex-col gap-0.5 text-sm leading-5">
                <div>{{ $t('settings.test.' + testSwitchText[key]) }}</div>
                <div class="text-xs text-base-content/30">{{ $t('settings.test.' + testSwitchText[key] + '_hint') }}</div>
              </div>
              <input type="checkbox" class="toggle toggle-sm" :checked="config.settings[key] !== false" @change="config.settings[key] = $event.target.checked" />
            </div>
          </div>
        </div>
        <!-- About Tab -->
        <div v-else-if="config.settings.tabIndex === SETTINGS_TAB.ABOUT" class="py-2">
            <SettingsAbout />
        </div>

      </div>
    </div>

    <StatusBarFieldsDialog v-if="showStatusBarFieldsDialog" @cancel="showStatusBarFieldsDialog = false" />
    <ExternalAppsDialog v-if="showExternalAppsDialog" @cancel="showExternalAppsDialog = false" />
    <ModalDialog v-if="cleanupOpen" :title="$t(cleanupKey + '.title')" :width="440" hide-close>
      <div class="space-y-2 text-sm" role="status">
        <template v-if="cleanupRunning">
          <p class="break-words">{{ cleanupTotal
            ? $t(cleanupKey + '.progress', { current: cleanupCompleted + 1, total: cleanupTotal, name: cleanupLibraryName })
            : $t('tooltip.loading') }}</p>
          <progress class="progress progress-primary w-full" :value="cleanupCompleted" :max="Math.max(cleanupTotal, 1)" :aria-label="$t(cleanupKey + '.title')"></progress>
        </template>
        <template v-else>
          <p v-if="cleanupListError" class="text-error">{{ $t(cleanupKey + '.list_error') }}</p>
          <p v-else-if="cleanupFiles">{{ $t(cleanupKey + '.freed', { size: formatFileSize(cleanupBytes) }) }}</p>
          <p v-else-if="!cleanupFailures.length">{{ $t(cleanupKey + '.empty') }}</p>
          <template v-if="cleanupFailures.length">
            <p class="text-error">{{ $t(cleanupKey + '.failed') }}</p>
            <ul class="max-h-32 overflow-y-auto narrow-scrollbar list-disc pl-5 break-words">
              <li v-for="failure in cleanupFailures" :key="failure.id">{{ failure.name }} — {{ failure.error }}</li>
            </ul>
          </template>
        </template>
      </div>
      <div v-if="!cleanupRunning" class="mt-4 flex justify-end">
        <button class="t-button-default" @click="cleanupOpen = false">{{ $t('msgbox.close') }}</button>
      </div>
    </ModalDialog>

    <ModalDialog
      v-if="showThumbnailMigrationDialog"
      :title="$t('settings.advanced.thumbnail_cache.current_location')"
      :width="480"
      @cancel="cancelThumbnailMigration"
    >
      <div class="space-y-3">
        <p class="text-xs text-base-content/60">{{ $t('settings.advanced.thumbnail_cache.migration_hint') }}</p>
        <div class="text-xs text-base-content/75 break-all">{{ $t('settings.advanced.thumbnail_cache.new_location', { path: pendingThumbnailCacheDir === null ? $t('settings.database.system_default') : `${pendingThumbnailCacheDir}/lap-thumbnail-cache` }) }}</div>
        <section class="rounded-box p-2 space-y-2 bg-base-300/30 border border-base-content/5 shadow-sm">
          <div class="font-bold uppercase text-[10px] tracking-widest text-base-content/30">{{ $t('settings.advanced.thumbnail_cache.migration_progress') }}</div>
          <div class="space-y-2 px-1 text-xs" role="status" aria-live="polite">
            <div class="flex items-center justify-between gap-2 text-base-content/75">
              <span>{{ thumbnailMigrationStatusText }}</span>
              <span v-if="thumbnailMigrationPreview === 'ready' && thumbnailCacheProgress.phase !== 'rolling_back'" class="tabular-nums shrink-0">{{ formatMigrationCount(thumbnailCacheProgress.completed) }} / {{ formatMigrationCount(thumbnailCacheProgress.total) }}</span>
            </div>
            <progress class="progress progress-primary w-full" :value="thumbnailCacheProgress.completed" :max="Math.max(thumbnailCacheProgress.total, 1)" :aria-label="$t('settings.advanced.thumbnail_cache.migration_progress')"></progress>
            <p v-if="thumbnailMigrationError" class="text-error/70 break-words" role="alert">{{ thumbnailMigrationError }}</p>
          </div>
        </section>
      </div>
      <div class="mt-4 flex justify-end gap-4">
        <button class="t-button-default" :disabled="thumbnailMigrationCancelling" @click="cancelThumbnailMigration">{{ $t(thumbnailMigrationCancelled ? 'msgbox.close' : 'msgbox.cancel') }}</button>
        <button class="t-button-primary" :disabled="isChangingThumbnailCache || thumbnailMigrationPreview === 'counting' || thumbnailMigrationPreview === 'error'" @click="moveThumbnailCache(pendingThumbnailCacheDir)">{{ $t('settings.advanced.thumbnail_cache.start') }}</button>
      </div>
    </ModalDialog>

    <MessageBox
      v-if="showChangeDbStorageDialog"
      :title="$t('settings.database.prechange_title')"
      :message="$t('settings.database.prechange_message')"
      :OkText="$t('settings.database.change_location_confirm')"
      :cancelText="$t('msgbox.cancel')"
      @ok="chooseDbStorageDir"
      @cancel="showChangeDbStorageDialog = false"
    />

    <MessageBox
      v-if="showResetDbStorageDialog"
      :title="$t('settings.database.restore_default_confirm_title')"
      :message="$t('settings.database.restore_default_confirm_message')"
      :OkText="$t('settings.database.restore_default_confirm_ok')"
      :cancelText="$t('msgbox.cancel')"
      @ok="confirmResetDbStorageDir"
      @cancel="showResetDbStorageDialog = false"
    />

    <BackupDialog
      v-if="showBackupDialog"
      @done="showBackupDialog = false"
      @cancel="showBackupDialog = false"
    />

    <RestoreDialog
      v-if="showRestoreDialog"
      @done="onRestoreDone"
      @cancel="showRestoreDialog = false"
    />
  </div>
</template>

<script setup lang="ts">

import { normalizePanMode } from '@/common/panBeyondEdges';
import { ref, watch, computed, onMounted, onUnmounted } from 'vue';
import { LogicalSize } from '@tauri-apps/api/dpi';
import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';
import { emit } from '@tauri-apps/api/event';
import { invoke } from '@tauri-apps/api/core';
import { LOAD_TIMING_FIELDS, parseLoadTimingFields, serializeLoadTimingFields, INFO_TIP_FIELDS, INFO_TIP_DEFAULT_LINE1, INFO_TIP_DEFAULT_LINE2, parseInfoTipFields } from '@/common/infoTip';
import { ask, open as openDialog } from '@tauri-apps/plugin-dialog';
import { useI18n } from 'vue-i18n';
import { config, libConfig } from '@/common/config';
import { normalizeThumbnailSize } from '@/common/thumbnailProfiles';
import { standaloneProcess } from '@/common/standalone';
import { THUMBNAIL_BADGE, MAP_MARKER_SIZES, SETTINGS_TAB, SETTINGS_BASE_WIDTH, SETTINGS_BASE_HEIGHT } from '@/common/constants';
import {
  getAppConfig,
  cleanUnusedThumbnailCache,
  getThumbnailCacheLocation,
  getThumbnailCacheMigrationCount,
  changeThumbnailCacheLocation,
  cancelThumbnailCacheMigration,
  getDbStorageDir,
  changeDbStorageDir,
  resetDbStorageDir,
  isFaceIndexing,
  isUsingCustomDbStorage,
  getImageSearchModelStatus,
  setImageSearchModel,
  downloadMultilingualImageSearchModel,
  cancelMultilingualImageSearchModelDownload,
  listenImageSearchModelDownloadProgress,
} from '@/common/api';
import { formatFileSize, isLinux, isMac, isWin, SCALE_VALUES } from '@/common/utils';
import { useAppearance } from '@/composables/useAppearance';
import { getShortcut, getShortcutLabels, getActiveBindings, getBindingSignature, setShortcutOverrides, SHORTCUTS, ShortcutActionId, ShortcutBinding, ShortcutModifier, ShortcutPlatform } from '@/common/shortcuts';
import { useToast } from '@/common/toast';
import { resetUpscaleLevels, migrateUpscaledToPhotos } from '@/common/upscaleBadges';
import { UPSCALER_DEFAULT_ARGS, UPSCALER_DEFAULT_MODEL, UPSCALER_SETTING_KEYS, UPSCALE_STUDIO_SETTING_KEYS } from '@/common/upscaler';
import { IconClose, IconRestore } from '@/common/icons';

import TitleBar from '@/components/TitleBar.vue';
import SettingsAbout from '@/components/SettingsAbout.vue';
import SettingsMetadata from '@/components/SettingsMetadata.vue';
import MessageBox from '@/components/MessageBox.vue';
import StatusBarFieldsDialog from '@/components/StatusBarFieldsDialog.vue';
import ExternalAppsDialog from '@/components/ExternalAppsDialog.vue';
import ModalDialog from '@/components/ModalDialog.vue';
import BackupDialog from '@/components/BackupDialog.vue';
import RestoreDialog from '@/components/RestoreDialog.vue';
import TButton from '@/components/TButton.vue';

/// i18n
const { locale, messages, t } = useI18n();
const localeMsg = computed(() => messages.value[config.settings.language] as any);
const toast = useToast();
const shortcutPlatform: ShortcutPlatform = isMac ? 'mac' : (isLinux ? 'linux' : 'windows');
const allSettingsTabs = [
  { id: SETTINGS_TAB.GENERAL, label: 'settings.general.title' },
  { id: SETTINGS_TAB.GRID, label: 'settings.grid.title' },
  { id: SETTINGS_TAB.IMAGE_VIEW, label: 'settings.image_view.title' },
  { id: SETTINGS_TAB.UPSCALER, label: 'settings.upscaler.title' },
  { id: SETTINGS_TAB.RAW, label: 'settings.raw.title' },
  { id: SETTINGS_TAB.METADATA, label: 'settings.metadata.title' },
  { id: SETTINGS_TAB.IMAGE_SEARCH, label: 'settings.image_search.title' },
  { id: SETTINGS_TAB.ADVANCED, label: 'settings.advanced.title' },
  { id: SETTINGS_TAB.SHORTCUTS, label: 'settings.shortcuts.title' },
  { id: SETTINGS_TAB.TEST, label: 'settings.test.title' },
  { id: SETTINGS_TAB.ABOUT, label: 'settings.about.title' },
];
// The standalone viewer has no library, albums, map or AI: its Settings window offers only these sections.
const settingsTabs = computed(() => standaloneProcess.value
  ? allSettingsTabs.filter(tab => tab.id === SETTINGS_TAB.IMAGE_VIEW || tab.id === SETTINGS_TAB.UPSCALER || tab.id === SETTINGS_TAB.SHORTCUTS)
  : allSettingsTabs);
const testSwitches = ['testMtResize', 'testCropInResizer', 'testParSharpen', 'testHalfCopy', 'testRamWait', 'testParFit', 'testRamOnOpen'] as const;
const testSwitchText: Record<string, string> = {
  testMtResize: 'mt_resize',
  testCropInResizer: 'crop_in_resizer',
  testParSharpen: 'par_sharpen',
  testHalfCopy: 'half_copy',
  testRamWait: 'ram_wait',
  testParFit: 'par_fit',
  testRamOnOpen: 'ram_on_open',
};
const rawPreviewFields = [
  { key: 'rawPreviewSource', hint: 'preview_source_hint', options: ['embedded', 'rendered', 'brightened'] },
];

const appWindow = getCurrentWebviewWindow()
let unlistenCloseRequested: (() => void) | null = null;
let unlistenMoved: (() => void) | null = null;
let unlistenResized: (() => void) | null = null;
let geometryTimer: ReturnType<typeof setTimeout> | null = null;

// Standalone viewer: a moment after the window was moved or resized, tell the viewer window its size and position
// (logical pixels); it saves them with its other remembered settings and uses them the next time Settings opens.
async function saveStandaloneWindowGeometry() {
  geometryTimer = null;
  try {
    if ((await appWindow.isMinimized()) || (await appWindow.isMaximized())) return;
    const factor = await appWindow.scaleFactor();
    const pos = (await appWindow.outerPosition()).toLogical(factor);
    const size = (await appWindow.innerSize()).toLogical(factor);
    if (!(size.width > 0) || !(size.height > 0) || pos.x < -10000 || pos.y < -10000) return;
    void emit('settings-standaloneSettingsWindow-changed', {
      x: Math.round(pos.x), y: Math.round(pos.y), width: Math.round(size.width), height: Math.round(size.height),
    });
  } catch {
    // the window is closing: nothing to save
  }
}
function scheduleStandaloneWindowGeometry() {
  if (geometryTimer) clearTimeout(geometryTimer);
  geometryTimer = setTimeout(() => { void saveStandaloneWindowGeometry(); }, 500);
}

const cleanupKey = 'settings.advanced.thumbnail_cache.cleanup';
const cleanupLibraryCount = ref(0);
const cleanupOpen = ref(false);
const cleanupRunning = ref(false);
const cleanupTotal = ref(0);
const cleanupCompleted = ref(0);
const cleanupLibraryName = ref('');
const cleanupBytes = ref(0);
const cleanupFiles = ref(0);
const cleanupListError = ref(false);
const cleanupFailures = ref<{ id: string; name: string; error: string }[]>([]);

async function cleanThumbnailCache() {
  if (cleanupOpen.value || !cleanupLibraryCount.value) return;
  cleanupOpen.value = true;
  cleanupRunning.value = true;
  cleanupTotal.value = 0;
  cleanupCompleted.value = 0;
  cleanupBytes.value = 0;
  cleanupFiles.value = 0;
  cleanupFailures.value = [];
  cleanupListError.value = false;
  try {
    const appConfig = await getAppConfig();
    if (!appConfig) {
      cleanupListError.value = true;
      return;
    }
    const libraries = (appConfig.libraries ?? []).filter((library: { id: string }) => library.id);
    cleanupLibraryCount.value = libraries.length;
    cleanupTotal.value = libraries.length;
    for (const { id, name } of libraries) {
      cleanupLibraryName.value = name;
      try {
        const result = await cleanUnusedThumbnailCache(id) as { filesRemoved: number; bytesFreed: number };
        cleanupFiles.value += result.filesRemoved;
        cleanupBytes.value += result.bytesFreed;
      } catch (error) {
        cleanupFailures.value.push({ id, name, error: String(error) });
      }
      cleanupCompleted.value++;
    }
  } finally {
    cleanupRunning.value = false;
  }
}

const thumbnailCacheDir = ref('');
const thumbnailCacheAvailable = ref(true);
const hasCustomThumbnailCache = ref(false);
const isChangingThumbnailCache = ref(false);
const showThumbnailMigrationDialog = ref(false);
const pendingThumbnailCacheDir = ref<string | null>(null);
const thumbnailMigrationCancelling = ref(false);
const thumbnailMigrationCancelled = ref(false);
const thumbnailMigrationError = ref('');
const thumbnailMigrationPreview = ref<'counting' | 'ready' | 'unavailable' | 'error'>('counting');
let thumbnailMigrationPreviewRequest = 0;
let thumbnailMigrationOperationId = '';
const thumbnailCacheProgress = ref({ phase: 'counting', completed: 0, total: 0 });
const migrationCountFormatter = computed(() => new Intl.NumberFormat(locale.value));
const formatMigrationCount = (count: number) => migrationCountFormatter.value.format(count);
const thumbnailMigrationStatusText = computed(() => {
  if (thumbnailMigrationCancelled.value) return t('settings.advanced.thumbnail_cache.cancelled');
  if (thumbnailCacheProgress.value.phase === 'rolling_back') return t('settings.advanced.thumbnail_cache.rolling_back');
  if (thumbnailMigrationCancelling.value) return t('settings.advanced.thumbnail_cache.cancelling');
  if (isChangingThumbnailCache.value) {
    const phase = thumbnailCacheProgress.value.phase;
    return t(`settings.advanced.thumbnail_cache.${phase === 'copying' ? 'migrating' : phase === 'finishing' ? 'finishing' : 'counting'}`);
  }
  if (thumbnailMigrationPreview.value === 'counting') return t('settings.advanced.thumbnail_cache.counting');
  if (thumbnailMigrationPreview.value === 'unavailable') return t('settings.advanced.thumbnail_cache.unavailable');
  if (thumbnailMigrationPreview.value === 'error') return '';
  return t('settings.advanced.thumbnail_cache.ready');
});
const dbStorageDir = ref('');
const isChangingDbStorage = ref(false);
const hasCustomDbStorage = ref(false);
const showChangeDbStorageDialog = ref(false);
const showResetDbStorageDialog = ref(false);
const showBackupDialog = ref(false);
const showStatusBarFieldsDialog = ref(false);
const showExternalAppsDialog = ref(false);
const showRestoreDialog = ref(false);
const isDownloadingMultilingualModel = ref(false);
const isCancelingMultilingualModelDownload = ref(false);
const multilingualModelDownloadProgress = ref(0);
const multilingualModelDownloadedBytes = ref(0);
const multilingualModelTotalBytes = ref(0);
const isMultilingualModelAvailable = ref(false);
const tiandituTokenInput = ref(String(config.settings.tiandituToken || ''));
const tiandituTokenStatus = ref<'idle' | 'saved' | 'empty'>('idle');
let unlistenImageSearchModelDownloadProgress: (() => void) | null = null;

const onRestoreDone = () => {
  showRestoreDialog.value = false;
  emit('libraries-changed');
};

const languages = [
  { label: 'English', value: 'en' },
  { label: 'Česky', value: 'cs' },
  { label: 'Deutsch', value: 'de' },
  { label: 'Español', value: 'es' },
  { label: 'Français', value: 'fr' },
  { label: 'Italiano', value: 'it' },
  { label: 'Magyar', value: 'hu' },
  { label: 'Nederlands', value: 'nl' },
  { label: 'Polski', value: 'pl' },
  { label: 'Português', value: 'pt' },
  { label: 'Русский', value: 'ru' },
  { label: 'Українська', value: 'uk' },
  { label: 'Tiếng Việt', value: 'vi' },
  { label: '中文简体', value: 'zh' },
  { label: '中文繁體', value: 'zh-TW' },
  { label: '日本語', value: 'ja' },
  { label: '한국어', value: 'ko' },
];

const appearanceOptions = computed(() => {
  const options = localeMsg.value.settings.general.appearance_options;
  return Array.from({ length: options.length }, (_, i) => ({
    label: options[i],
    value: i,
  }));
});

const appearance = useAppearance();

const sidebarToggleItems = computed(() => [
  { key: 'showLibrarySidebar', label: t('settings.general.show_sidebar_library') },
  { key: 'showSmartAlbumSidebar', label: t('settings.general.show_sidebar_smart_album') },
  { key: 'showLocationSidebar', label: t('settings.general.show_sidebar_location') },
  { key: 'showCameraSidebar', label: t('settings.general.show_sidebar_camera') },
]);
for (const key of ['accentColor', 'showLibrarySidebar', 'showSmartAlbumSidebar', 'showLocationSidebar', 'showCameraSidebar']) {
  watch(() => config.settings[key], (newValue) => {
    emit(`settings-${key}-changed`, newValue);
  });
}

// Show and edit the theme for the currently displayed appearance.
const themeOptions = computed(() => {
  const options = appearance.value === 0
    ? localeMsg.value.settings.general.theme_options_light 
    : localeMsg.value.settings.general.theme_options_dark;

  const result = [];
  for (let i = 0; i < options.length; i++) {
    result.push({ label: options[i], value: i });
  }
  return result;
});

const currentTheme = computed({
  get() {
    return appearance.value === 0 ? config.settings.lightTheme : config.settings.darkTheme;
  },
  set(value) {
    appearance.value === 0 ? config.settings.lightTheme = value : config.settings.darkTheme = value;
  }
});

const scaleOptions = computed(() => {
  const options = localeMsg.value.settings.general.font_size_options;
  const values = [0.8, 0.9, 1, 1.1, 1.2];
  return values.map((value, index) => ({
    value,
    label: options[index] ?? String(value),
  }));
});

const dateTimeFormatOptions = computed(() => {
  const options = localeMsg.value.settings.general.date_time_format_options || [];
  return options.map((label: string, value: number) => ({ label, value }));
});

// Define the wheel options using computed to react to language changes
const wheelOptions = computed(() => {
  const options = localeMsg.value.settings.image_view.mouse_wheel_options; // returns an array
  return [
    { label: options[0], value: 0 },  // 0: previous / next
    { label: options[1], value: 1 },  // 1: zoom in / out
  ];
});

const thumbnailQualityOptions = computed(() => {
  const labels = localeMsg.value.settings.advanced.thumbnail_cache.thumbnail_quality_options || [
    'Low(256px)',
    'Compact(384px)',
    'Standard(512px)',
    'High(1024px)',
  ];
  return [
    { value: 256, label: labels[0] },
    { value: 384, label: labels[1] },
    { value: 512, label: labels[2] },
    { value: 1024, label: labels[3] },
  ];
});

const mapProviderOptions = computed(() => {
  const labels = localeMsg.value.settings.advanced.map.map_provider_options || [
    'Global (default)',
    'China (Tianditu)',
  ];
  return [
    { value: 'global', label: labels[0] },
    { value: 'tianditu', label: labels[1] },
  ];
});

const tiandituTokenStatusLabel = computed(() => {
  const labels: Record<string, string> = {
    saved: t('settings.advanced.map.tianditu_token_status_saved'),
    empty: t('settings.advanced.map.tianditu_token_status_empty'),
  };
  return labels[tiandituTokenStatus.value] || '';
});

const tiandituTokenStatusClass = computed(() => {
  if (tiandituTokenStatus.value === 'saved') return 'text-success';
  return 'text-base-content/40';
});

function onTiandituTokenInput() {
  tiandituTokenStatus.value = 'idle';
}

function normalizeTiandituToken(value: string) {
  const token = value.trim();
  const queryToken = token.match(/[?&]tk=([^&#\s]+)/i)?.[1];
  const normalizedToken = queryToken || token.replace(/^tk=/i, '');
  try {
    return decodeURIComponent(normalizedToken);
  } catch {
    return normalizedToken;
  }
}

function commitTiandituToken() {
  const token = normalizeTiandituToken(tiandituTokenInput.value);
  tiandituTokenInput.value = token;
  config.settings.tiandituToken = token;
  tiandituTokenStatus.value = token ? 'saved' : 'empty';
}

function onThumbnailSizeChange(event: Event) {
  const next = normalizeThumbnailSize((event.target as HTMLSelectElement).value);
  if (normalizeThumbnailSize(config.settings.thumbnailSize) === next) return;
  config.settings.thumbnailSize = next;
}

// Define the grid scaling options
const gridScalingOptions = computed(() => {
  const options = localeMsg.value.settings.grid.scaling_options;
  const result = [];

  // Only Card (0) and Justified (2) remain.
  for (const value of [0, 2]) {
    result.push({ label: options[value], value });
  }

  return result;
});

const thumbnailCornerOptions = computed(() => {
  const options = localeMsg.value.settings.grid.thumbnail_corner_options;
  return options.map((label: string, index: number) => ({ label, value: index }));
});

// Define the grid style options
const gridStyleOptions = computed(() => {
  const options = localeMsg.value.settings.grid.style_options;
  const result = [];

  for (let i = 0; i < options.length; i++) {
    result.push({ label: options[i], value: i });
  }

  return result;
});

const cardAspectOptions = [
  { label: '1:1', value: 1 },
  { label: '4:3', value: 4 / 3 },
  { label: '3:2', value: 3 / 2 },
  { label: '16:9', value: 16 / 9 },
  { label: '3:4', value: 3 / 4 },
  { label: '2:3', value: 2 / 3 },
];

const mapMarkerSizeOptions = computed(() => {
  const labels = localeMsg.value.settings.grid.map_marker_size_options;
  return MAP_MARKER_SIZES.map((size, index) => ({ label: labels[index], value: size }));
});

// Define the grid label options
const gridLabelOptions = computed(() => {
  const options = localeMsg.value.settings.grid.label_options;
  const result = [];

  for (let i = 0; i < options.length; i++) {
    result.push({ label: options[i], value: i });
  }

  return result;
});

const thumbnailBadgeOptions = computed(() => {
  const options = localeMsg.value.settings.grid.thumbnail_badge_options;
  const values = [
    THUMBNAIL_BADGE.EMPTY,
    THUMBNAIL_BADGE.FILE_FORMAT,
    THUMBNAIL_BADGE.ISO,
    THUMBNAIL_BADGE.SHUTTER_SPEED,
    THUMBNAIL_BADGE.APERTURE,
    THUMBNAIL_BADGE.FOCAL_LENGTH,
    THUMBNAIL_BADGE.EXPOSURE,
  ];
  return options.map((label: string, index: number) => ({
    label,
    value: values[index],
  }));
});

// Define the navigator view mode options
const navigatorViewModeOptions = computed(() => {
  const options = localeMsg.value.settings.image_view.navigator_view_options;
  // Modes added later: English text where the language does not have them yet.
  const english = (messages.value as any)?.en?.settings?.image_view?.navigator_view_options ?? options;
  const result = [];

  for (let i = 0; i < Math.max(options.length, english.length); i++) {
    result.push({ label: options[i] ?? english[i], value: i });
  }

  return result;
});

// Define the navigator view size options
const navigatorViewSizeOptions = computed(() => {
  const options = localeMsg.value.settings.image_view.navigator_view_size_options;
  const result = [];

  for (let i = 0; i < options.length; i++) {
    result.push({ label: options[i], value: parseInt(options[i].split('(')[1].split('px')[0]) });
  }

  return result;
});

const viewBackgroundOptions = computed(() => {
  const options = localeMsg.value.settings.image_view.view_background_options;
  return options.map((label: string, value: number) => ({ label, value }));
});
const slideShowTransitionOptions = computed(() => {
  const options = localeMsg.value.settings.image_view.slide_show_transition_options;
  const result = [];

  for (let i = 0; i < options.length; i++) {
    result.push({ label: options[i], value: i });
  }

  return result;
});

const filmStripViewPreviewPositionOptions = computed(() => {
  const options = localeMsg.value.settings.grid.filmstrip_view.preview_position_options;
  return options.map((label, i) => ({ label, value: i }));
});

// Define the similarity options
const similarityOptions = computed(() => {
  const options = localeMsg.value.settings.image_search.similarity_options;
  // Use getter to retrieve thresholds
  const values = config.imageSearchThresholds ?? [0.32, 0.29, 0.26, 0.255];
  // Map index dummy as the value since v-model is thresholdIndex
  return values.map((val, i) => ({ label: options[i], value: i }));
});

const similarPhotoGroupingThresholdIndex = computed({
  get: () => config.settings.similarPhotos?.groupingThresholdIndex ?? 1,
  set: (value) => {
    if (!config.settings.similarPhotos) config.settings.similarPhotos = { groupingThresholdIndex: 1 };
    config.settings.similarPhotos.groupingThresholdIndex = Number(value);
  },
});

const similarPhotoGroupingOptions = computed(() => {
  const options = localeMsg.value.settings.similar_photos.grouping_strictness_options;
  const values = config.similarPhotoGroupingThresholds ?? [0.97, 0.93, 0.9, 0.85];
  return values.map((value, index) => ({ label: options[index], value: index }));
});

const imageSearchModelOptions = computed(() => {
  const options = localeMsg.value.settings.image_search.search_model_options || ['Default', 'Multilingual model'];
  return options.map((label: string, i: number) => ({ label, value: i }));
});

const imageSearchModelHint = computed(() => {
  return Number(config.settings.imageSearch.model || 0) === 1
    ? localeMsg.value.settings.image_search.multilingual_model_hint
    : localeMsg.value.settings.image_search.default_model_hint;
});

const multilingualModelDownloadSizeText = computed(() => {
  const downloaded = multilingualModelDownloadedBytes.value;
  const total = multilingualModelTotalBytes.value;
  if (total > 0) {
    return `${formatFileSize(downloaded)} / ${formatFileSize(total)}`;
  }
  return formatFileSize(downloaded);
});

const syncImageSearchModelStatus = async () => {
  const status = await getImageSearchModelStatus();
  if (!status) return;

  isMultilingualModelAvailable.value = Boolean(status.multilingualAvailable);
  if (Number(config.settings.imageSearch.model || 0) === 1 && !isMultilingualModelAvailable.value) {
    return;
  }

  try {
    await setImageSearchModel(config.settings.imageSearch.model || 0);
  } catch (error) {
    console.error('Failed to activate image search model:', error);
  }
};

// Define the face cluster threshold options
const faceClusterOptions = computed(() => {
  const options = localeMsg.value.settings.face_recognition?.cluster_threshold_options || 
    ['Very High', 'High', 'Medium', 'Low'];
  // Map index as value since v-model is clusterThresholdIndex
  return options.map((label: string, i: number) => ({ label, value: i }));
});

type ShortcutDisplayItem = {
  actionId: ShortcutActionId;
  labelKey: string;
  advanceLabelKey?: string;
  keys?: string[];
  backgroundValue?: number;
};

const shortcutDisplaySections: Array<{ key: string; items: ShortcutDisplayItem[] }> = [
  {
    key: 'global',
    items: [
      { actionId: 'app.sidebar.toggle', labelKey: 'toggle_sidebar' },
      { actionId: 'app.preferences', labelKey: 'open_settings' },
      { actionId: 'app.scale.increase', labelKey: 'font_increase' },
      { actionId: 'app.scale.decrease', labelKey: 'font_decrease' },
      { actionId: 'app.scale.reset', labelKey: 'font_reset' },
      { actionId: 'app.search', labelKey: 'search' },
    ],
  },
  {
    key: 'image_browsing',
    items: [
      { actionId: 'view.zoomIn', labelKey: 'thumbnail_increase' },
      { actionId: 'view.zoomOut', labelKey: 'thumbnail_decrease' },
      { actionId: 'view.previous', labelKey: 'previous_image' },
      { actionId: 'view.next', labelKey: 'next_image' },
      { actionId: 'view.first', labelKey: 'first_image' },
      { actionId: 'view.last', labelKey: 'last_image' },
      { actionId: 'view.pageUp', labelKey: 'page_up' },
      { actionId: 'view.pageDown', labelKey: 'page_down' },
      { actionId: 'view.quickPreview', labelKey: 'quick_preview' },
      { actionId: 'view.close', labelKey: 'close_viewer' },
      { actionId: 'file.openNewWindow', labelKey: 'open_new_window' },
      { actionId: 'nav.prevFolder', labelKey: 'prev_folder' },
      { actionId: 'nav.nextFolder', labelKey: 'next_folder' },
      { actionId: 'nav.library', labelKey: 'go_library' },
      { actionId: 'nav.albums', labelKey: 'go_albums' },
      { actionId: 'file.openExternalApp', labelKey: 'open_external_app' },
      { actionId: 'file.editImage', labelKey: 'edit_image' },
      { actionId: 'view.toggleBars', labelKey: 'toggle_bars' },
      { actionId: 'view.toggleBarsLayout', labelKey: 'toggle_bars_layout' },
      { actionId: 'view.findFile', labelKey: 'find_file' },
      { actionId: 'file.convertToJpeg', labelKey: 'convert_to_jpeg' },
      { actionId: 'view.moveItemLeft', labelKey: 'move_item_left' },
      { actionId: 'view.moveItemRight', labelKey: 'move_item_right' },
      { actionId: 'view.moveItemUp', labelKey: 'move_item_up' },
      { actionId: 'view.moveItemDown', labelKey: 'move_item_down' },
      { actionId: 'meta.info', labelKey: 'show_info' },
    ],
  },
  {
    key: 'viewing',
    items: [
      { actionId: 'view.zoomIn', labelKey: 'zoom_in' },
      { actionId: 'view.zoomOut', labelKey: 'zoom_out' },
      { actionId: 'view.zoomFit', labelKey: 'zoom_fit' },
      { actionId: 'view.zoomSet', labelKey: 'zoom_set' },
      { actionId: 'view.zoomFitWidth', labelKey: 'zoom_fit_width' },
      { actionId: 'view.zoomFitScreen', labelKey: 'zoom_fit_screen' },
      { actionId: 'view.zoomActual', labelKey: 'zoom_actual' },
      { actionId: 'view.panLeft', labelKey: 'pan_left' },
      { actionId: 'view.panRight', labelKey: 'pan_right' },
      { actionId: 'view.panUp', labelKey: 'pan_up' },
      { actionId: 'view.panDown', labelKey: 'pan_down' },
      { actionId: 'view.infoTip', labelKey: 'info_tip' },
      { actionId: 'view.loadTiming', labelKey: 'load_timing' },
      { actionId: 'view.saveViewport', labelKey: 'save_viewport' },
      { actionId: 'view.clearViewport', labelKey: 'clear_viewport' },
      { actionId: 'view.zoomLock', labelKey: 'zoom_lock' },
      { actionId: 'view.viewportLock', labelKey: 'viewport_lock' },
      { actionId: 'view.viewportLockCarry', labelKey: 'viewport_lock_carry' },
      { actionId: 'view.viewportLockMode', labelKey: 'viewport_lock_mode' },
      { actionId: 'view.cyclePanBeyondEdges', labelKey: 'cycle_pan_beyond_edges' },
      { actionId: 'meta.rotate', labelKey: 'rotate' },
      { actionId: 'meta.rotateCounterclockwise', labelKey: 'rotate_counterclockwise' },
      { actionId: 'view.toggleAfAreas', labelKey: 'toggle_af_areas' },
      { actionId: 'view.upscale', labelKey: 'upscale' },
      { actionId: 'view.upscalePrev', labelKey: 'upscale_prev' },
      { actionId: 'view.upscaleNext', labelKey: 'upscale_next' },
      { actionId: 'view.togglePlayback', labelKey: 'toggle_playback' },
      { actionId: 'view.cycleBackground', labelKey: 'cycle_background' },
      { actionId: 'view.cycleRawPreview', labelKey: 'cycle_raw_preview' },
      { actionId: 'view.toggleFullscreen', labelKey: 'fullscreen' },
      { actionId: 'view.openSettings', labelKey: 'open_settings' },
      { actionId: 'view.openGrid', labelKey: 'open_grid' },
    ],
  },
  {
    key: 'file_actions',
    items: [

      { actionId: 'file.rename', labelKey: 'rename_file' },
      { actionId: 'file.moveTo', labelKey: 'move_within_library' },
      { actionId: 'file.copy', labelKey: 'copy_file' },
      { actionId: 'file.copyPath', labelKey: 'copy_file_path' },
      { actionId: 'file.paste', labelKey: 'paste_file' },
      { actionId: 'file.reveal', labelKey: 'reveal_in_file_manager' },
      { actionId: 'file.revealUpscaled', labelKey: 'reveal_upscaled_in_file_manager' },
      { actionId: 'file.trash', labelKey: 'move_to_trash' },
      { actionId: 'file.deletePermanently', labelKey: 'delete_permanently' },
    ],
  },
  {
    key: 'selection',
    items: [
      { actionId: 'file.selectAll', labelKey: 'select_all' },
      { actionId: 'file.selectNone', labelKey: 'select_none' },
      { actionId: 'file.invertSelection', labelKey: 'invert_selection' },
    ],
  },
  {
    key: 'metadata',
    items: [
      { actionId: 'meta.favorite', labelKey: 'toggle_favorite', advanceLabelKey: 'toggle_favorite_and_next' },
      { actionId: 'meta.rating.clear', labelKey: 'set_clear_rating', advanceLabelKey: 'set_clear_rating_and_next', keys: ['0 ~ 5'] },
      { actionId: 'meta.culling.pick', labelKey: 'mark_pick', advanceLabelKey: 'mark_pick_and_next' },
      { actionId: 'meta.culling.reject', labelKey: 'mark_rejected', advanceLabelKey: 'mark_rejected_and_next' },
      { actionId: 'meta.culling.unreviewed', labelKey: 'mark_unreviewed', advanceLabelKey: 'mark_unreviewed_and_next' },
      { actionId: 'meta.tag', labelKey: 'edit_tags' },
      { actionId: 'meta.collection', labelKey: 'edit_collections' },
      { actionId: 'meta.edit', labelKey: 'edit_metadata' },
    ],
  },
];

const shortcutSections = computed(() => {
  void config.settings.shortcutOverrides; // re-evaluate when a shortcut is rebound
  const shortcutMessages = localeMsg.value.settings.shortcuts;
  const translatedActionLabels: Partial<Record<ShortcutActionId, string>> = {
    'meta.edit': localeMsg.value.file_info.edit_metadata,
    'view.toggleFullscreen': localeMsg.value.image_viewer.toolbar.fullscreen,
  };
  return shortcutDisplaySections.map((section) => {
    const items = section.items
      .map((item, order) => {
        const keys = item.keys ?? getDisplayShortcutKeys(item.actionId);
        const label = item.backgroundValue === undefined
          ? translatedActionLabels[item.actionId] ?? shortcutMessages.actions[getShortcutActionLabelKey(item)]
          : `${localeMsg.value.settings.image_view.view_background}: ${localeMsg.value.settings.image_view.view_background_options[item.backgroundValue]}`;
        const rows = [{ label, keys }];
        if (item.advanceLabelKey && keys.length > 0) {
          rows.push({
            label: shortcutMessages.actions[item.advanceLabelKey],
            keys: [shortcutPlatform === 'mac' ? '⇧' : 'Shift', ...keys],
          });
        }
        return { actionId: item.actionId, rows, order };
      })
      // An unassigned shortcut stays listed so it can be assigned again.
      .filter((item) => item.rows[0].keys.length > 0 || isRebindable(item.actionId));
    return {
      key: section.key,
      title: shortcutMessages.sections[section.key],
      items,
      columns: [
        items.filter((_, index) => index % 2 === 0),
        items.filter((_, index) => index % 2 === 1),
      ],
    };
  });
});

// ---- Rebinding shortcuts ------------------------------------------------------
const capturingAction = ref<ShortcutActionId | null>(null);

function isRebindable(actionId: ShortcutActionId): boolean {
  if (getShortcut(actionId).readonly) return false;
  return shortcutDisplaySections.some((section) =>
    section.items.some((item) => item.actionId === actionId && !item.keys && item.backgroundValue === undefined));
}

function isShortcutOverridden(actionId: ShortcutActionId): boolean {
  return !!config.settings.shortcutOverrides?.[actionId];
}

function applyShortcutOverrides(map: Record<string, ShortcutBinding[]>) {
  setShortcutOverrides(map);
  config.settings.shortcutOverrides = map;
}

function stopCapture() {
  capturingAction.value = null;
  window.removeEventListener('keydown', onCaptureKey, true);
}

function startCapture(actionId: ShortcutActionId) {
  if (!isRebindable(actionId)) return;
  stopCapture();
  capturingAction.value = actionId;
  window.addEventListener('keydown', onCaptureKey, true);
}

function bindingFromEvent(event: KeyboardEvent): ShortcutBinding | null {
  if (['Control', 'Shift', 'Alt', 'Meta', 'AltGraph', 'CapsLock', 'Dead', 'Unidentified'].includes(event.key)) return null;
  const modifiers: ShortcutModifier[] = [];
  if (event.ctrlKey) modifiers.push('ctrl');
  if (event.metaKey) modifiers.push('meta');
  if (event.altKey) modifiers.push('alt');
  if (event.shiftKey) modifiers.push('shift');
  const isLetterOrDigit = /^Key[A-Z]$/.test(event.code) || /^Digit[0-9]$/.test(event.code);
  const base = isLetterOrDigit ? { code: event.code } : { key: event.key };
  let name = isLetterOrDigit ? event.code.replace(/^Key|^Digit/, '') : event.key;
  if (name === ' ') name = 'Space';
  if (name.length === 1) name = name.toUpperCase();
  const mac = shortcutPlatform === 'mac';
  const label = mac
    ? `${event.ctrlKey ? '⌃' : ''}${event.altKey ? '⌥' : ''}${event.shiftKey ? '⇧' : ''}${event.metaKey ? '⌘' : ''}${name}`
    : [event.ctrlKey ? 'Ctrl' : '', event.altKey ? 'Alt' : '', event.shiftKey ? 'Shift' : '', event.metaKey ? 'Meta' : '', name]
        .filter(Boolean).join('+');
  return { ...base, ...(modifiers.length ? { modifiers } : {}), label };
}

function onCaptureKey(event: KeyboardEvent) {
  event.preventDefault();
  event.stopPropagation();
  const actionId = capturingAction.value;
  if (!actionId) return;
  if (event.key === 'Escape') { stopCapture(); return; }
  const binding = bindingFromEvent(event);
  if (!binding) return;
  const signature = getBindingSignature(binding, shortcutPlatform);
  const target = getShortcut(actionId);
  const clash = SHORTCUTS.find((other) =>
    other.id !== actionId
    && other.contexts.some((context) => target.contexts.includes(context))
    && getActiveBindings(other).some((b) => getBindingSignature(b, shortcutPlatform) === signature));
  if (clash) {
    toast.warning(localeMsg.value.settings.shortcuts.conflict);
    return;
  }
  applyShortcutOverrides({ ...(config.settings.shortcutOverrides || {}), [actionId]: [binding] });
  stopCapture();
}

function removeShortcut(actionId: ShortcutActionId) {
  if (capturingAction.value === actionId) stopCapture();
  applyShortcutOverrides({ ...(config.settings.shortcutOverrides || {}), [actionId]: [] });
}

function resetShortcut(actionId: ShortcutActionId) {
  const next = { ...(config.settings.shortcutOverrides || {}) };
  delete next[actionId];
  applyShortcutOverrides(next);
}

function resetAllShortcuts() {
  stopCapture();
  applyShortcutOverrides({});
}

watch(() => config.settings.shortcutOverrides, (newValue) => {
  emit('settings-shortcutOverrides-changed', newValue || {});
}, { deep: true });

function getShortcutActionLabelKey(item: ShortcutDisplayItem): string {
  if (item.actionId === 'file.reveal' && shortcutPlatform === 'mac') {
    return 'reveal_in_finder';
  }
  if (item.actionId === 'file.revealUpscaled' && shortcutPlatform === 'mac') {
    return 'reveal_upscaled_in_finder';
  }
  return item.labelKey;
}

function getDisplayShortcutKeys(actionId: ShortcutActionId): string[] {
  const labels = getShortcutLabels(actionId, shortcutPlatform);
  const label = getPreferredShortcutLabel(actionId, labels);
  return splitShortcutLabel(label);
}

function getPreferredShortcutLabel(actionId: ShortcutActionId, labels: string[]): string {
  if (actionId === 'app.scale.increase') {
    return labels.find((label) => label.includes('+')) || labels[0] || '';
  }
  return labels[0] || '';
}

function splitShortcutLabel(label: string): string[] {
  if (!label) return [];
  if (shortcutPlatform === 'mac') {
    return splitMacShortcutLabel(label);
  }

  let normalized = label
    .replace(/←/g, 'Left')
    .replace(/→/g, 'Right')
    .replace(/↑/g, 'Up')
    .replace(/↓/g, 'Down');

  normalized = normalized
    .replace(/\+\+$/, '+Plus')
    .replace(/\+=$/, '+=')
    .replace(/\+-$/, '+Minus')
    .replace(/\+0$/, '+0')
    .replace(/\+,/g, '+Comma');

  return normalized
    .split('+')
    .filter(Boolean)
    .map((key) => {
      key = key.trim();
      if (key === 'Plus') return '+';
      if (key === 'Minus') return '-';
      if (key === 'Comma') return ',';
      if (key === 'Del') return 'Delete';
      return key;
    });
}

function splitMacShortcutLabel(label: string): string[] {
  const modifierKeys = new Set(['⌘', '⌥', '⇧', '⌃']);
  const keys: string[] = [];
  let remaining = label;

  while (remaining.length > 0 && modifierKeys.has(remaining[0])) {
    keys.push(remaining[0]);
    remaining = remaining.slice(1);
  }

  if (remaining.startsWith('Fn')) {
    keys.push('Fn');
    remaining = remaining.slice(2);
  }

  if (remaining.length > 0) {
    keys.push(remaining);
  }

  return keys;
}

const onImageSearchModelChange = async (event: Event) => {
  const select = event.target as HTMLSelectElement;
  const nextModel = Number(select.value || 0);
  const previousModel = Number(config.settings.imageSearch.model || 0);

  if (nextModel !== 1) {
    try {
      await setImageSearchModel(nextModel);
      config.settings.imageSearch.model = nextModel;
    } catch (error) {
      select.value = String(previousModel);
      toast.error(error?.message || String(error));
    }
    return;
  }

  if (isMultilingualModelAvailable.value) {
    try {
      await setImageSearchModel(nextModel);
      config.settings.imageSearch.model = nextModel;
    } catch (error) {
      select.value = String(previousModel);
      toast.error(error?.message || String(error));
    }
    return;
  }

  select.value = String(previousModel);
  const shouldDownload = await ask(
    localeMsg.value.settings.image_search.multilingual_model_download_message,
    {
      title: localeMsg.value.settings.image_search.multilingual_model_download_title,
      kind: 'info',
      okLabel: localeMsg.value.settings.image_search.download,
      cancelLabel: localeMsg.value.msgbox?.cancel || 'Cancel',
    },
  );

  if (!shouldDownload) {
    return;
  }

  await startMultilingualModelDownload(previousModel);
};

const startMultilingualModelDownload = async (previousModel: number) => {
  if (isDownloadingMultilingualModel.value) return;

  isDownloadingMultilingualModel.value = true;
  isCancelingMultilingualModelDownload.value = false;
  multilingualModelDownloadProgress.value = 0;
  multilingualModelDownloadedBytes.value = 0;
  multilingualModelTotalBytes.value = 0;

  try {
    await downloadMultilingualImageSearchModel();
    isDownloadingMultilingualModel.value = false;
    isMultilingualModelAvailable.value = true;
    await setImageSearchModel(1);
    config.settings.imageSearch.model = 1;
    multilingualModelDownloadProgress.value = 100;
    if (multilingualModelTotalBytes.value > 0) {
      multilingualModelDownloadedBytes.value = multilingualModelTotalBytes.value;
    }
  } catch (error) {
    if (isCancelingMultilingualModelDownload.value || String(error).includes('Download canceled')) {
      isCancelingMultilingualModelDownload.value = false;
      isDownloadingMultilingualModel.value = false;
      config.settings.imageSearch.model = previousModel;
      multilingualModelDownloadProgress.value = 0;
      multilingualModelDownloadedBytes.value = 0;
      multilingualModelTotalBytes.value = 0;
      return;
    }
    isDownloadingMultilingualModel.value = false;
    config.settings.imageSearch.model = previousModel;
    const errorMessage = typeof error === 'string' ? error : error?.message;
    toast.error(errorMessage || localeMsg.value.settings.image_search.multilingual_model_download_failed);
  }
};

const cancelMultilingualModelDownload = async () => {
  if (!isDownloadingMultilingualModel.value) return;

  isCancelingMultilingualModelDownload.value = true;
  isDownloadingMultilingualModel.value = false;
  multilingualModelDownloadProgress.value = 0;
  multilingualModelDownloadedBytes.value = 0;
  multilingualModelTotalBytes.value = 0;
  await cancelMultilingualImageSearchModelDownload();
};

onMounted(async () => {
  window.addEventListener('keydown', handleKeyDown);
  if (!settingsTabs.value.some(tab => tab.id === config.settings.tabIndex)) {
    config.settings.tabIndex = standaloneProcess.value ? SETTINGS_TAB.IMAGE_VIEW : SETTINGS_TAB.GENERAL;
  }
  if (typeof config.settings.imageSearch.model !== 'number') {
    config.settings.imageSearch.model = 0;
  }
  unlistenImageSearchModelDownloadProgress = await listenImageSearchModelDownloadProgress((event: any) => {
    const progress = Number(event?.payload?.progress ?? 0);
    multilingualModelDownloadProgress.value = Math.max(0, Math.min(100, progress));
    multilingualModelDownloadedBytes.value = Math.max(0, Number(event?.payload?.downloadedBytes ?? 0));
    multilingualModelTotalBytes.value = Math.max(0, Number(event?.payload?.totalBytes ?? 0));
  });
  await syncImageSearchModelStatus();
  applyWindowScale(Number(config.settings.scale || 1));
  dbStorageDir.value = (await getDbStorageDir()) || '';
  hasCustomDbStorage.value = await isUsingCustomDbStorage();
  try {
    const cacheLocation = await getThumbnailCacheLocation() as any;
    thumbnailCacheDir.value = cacheLocation.path;
    hasCustomThumbnailCache.value = cacheLocation.custom;
    thumbnailCacheAvailable.value = cacheLocation.available !== false;
  } catch (error) {
    toast.error(String(error));
  }

  
  cleanupLibraryCount.value = (await getAppConfig())?.libraries?.length ?? 0;

  // Show window after mount
  await appWindow.show();
  if (standaloneProcess.value) {
    unlistenMoved = await appWindow.onMoved(scheduleStandaloneWindowGeometry);
    unlistenResized = await appWindow.onResized(scheduleStandaloneWindowGeometry);
  }

  // Destroy the window on close (rather than merely `close()`, which leaves the
  // label registered) so reopening always creates a fresh window. Re-showing a
  // closed transparent window can fail silently on Windows.
  unlistenCloseRequested = await appWindow.onCloseRequested(async (event) => {
    event.preventDefault();
    if (cleanupRunning.value) return;
    if (isChangingThumbnailCache.value) {
      toast.error(t('settings.advanced.thumbnail_cache.busy'));
      return;
    }
    await appWindow.destroy();
  });
});

onUnmounted(() => {
  if (geometryTimer) { clearTimeout(geometryTimer); geometryTimer = null; }
  if (unlistenMoved) { unlistenMoved(); unlistenMoved = null; }
  if (unlistenResized) { unlistenResized(); unlistenResized = null; }
  if (unlistenCloseRequested) {
    unlistenCloseRequested();
    unlistenCloseRequested = null;
  }
  if (isDownloadingMultilingualModel.value) {
    void cancelMultilingualImageSearchModelDownload();
  }
  if (unlistenImageSearchModelDownloadProgress) {
    unlistenImageSearchModelDownloadProgress();
    unlistenImageSearchModelDownloadProgress = null;
  }
  document.documentElement.style.fontSize = '';
  window.removeEventListener('keydown', handleKeyDown);
});

// general settings
watch(() => config.settings.tabIndex, (newValue) => {
  emit('settings-settingsTabIndex-changed', newValue);
});
watch(() => config.settings.appearance, (newValue) => {
  emit('settings-appearance-changed', newValue);
});
watch(() => config.settings.lightTheme, (newValue) => {
  emit('settings-lightTheme-changed', newValue);
});
watch(() => config.settings.darkTheme, (newValue) => {
  emit('settings-darkTheme-changed', newValue);
});
watch(() => config.settings.scale, (newValue) => {
  applyWindowScale(Number(newValue || 1));
  updateSettingsWindowSize(Number(newValue || 1));
  emit('settings-scale-changed', newValue);
});
function changeLanguage(language: string) {
  // Notify main immediately; waiting for the locale bundle would lose startup races.
  void emit('settings-language-changed', language);
  void config.setLanguage(language, { fromUser: true });
}
watch(() => config.settings.confirmFileDelete, (value) => {
  void emit('settings-confirmFileDelete-changed', value !== false);
});
watch(() => config.settings.fileDeleteBehavior, (behavior) => {
  void emit('settings-fileDeleteBehavior-changed', behavior);
});
watch(() => config.settings.showToolTip, (newValue) => {
  emit('settings-showToolTip-changed', newValue);
});
const syncLogPath = ref('');
invoke('get_sync_log_path').then((path) => { syncLogPath.value = path || ''; }).catch(() => {});
watch(() => config.settings.syncLog, (newValue) => {
  emit('settings-syncLog-changed', newValue);
});
watch(() => config.settings.autoHideBars, (newValue) => {
  emit('settings-autoHideBars-changed', newValue);
});

watch(() => config.settings.activateMainOnViewerClose, (newValue) => {
  emit('settings-activateMainOnViewerClose-changed', newValue);
});

watch(() => config.settings.multipleImageViewers, (newValue) => {
  emit('settings-multipleImageViewers-changed', newValue);
});
watch(() => config.settings.preparedViewer, (value) => {
  void invoke('set_prepared_viewer', { enabled: value !== false }).catch(() => {});
  emit('settings-preparedViewer-changed', value !== false);
});

watch(() => config.settings.showStatusBar, (newValue) => {
  emit('settings-showStatusBar-changed', newValue);
});
watch(() => config.settings.autoCheckUpdates, (newValue) => {
  emit('settings-autoCheckUpdates-changed', newValue);
});
// watch(() => config.settings.showComment, (newValue) => {
//   emit('settings-showComment-changed', newValue);
// });
watch(() => config.settings.debugMode, (newValue) => {
  emit('settings-debugMode-changed', newValue);
});
watch(() => config.settings.dateTimeFormat, (newValue) => {
  emit('settings-dateTimeFormat-changed', newValue);
});
watch(() => config.settings.groupRawJpegPairs, (newValue) => {
  emit('settings-groupRawJpegPairs-changed', newValue);
});


watch(() => config.settings.rawPairDisplaySource, (newValue) => {
  emit('settings-rawPairDisplaySource-changed', newValue);
});
watch(() => config.settings.rawPreviewSource, (newValue) => {
  emit('settings-rawPreviewSource-changed', newValue);
});

// grid view settings
watch(() => config.settings.thumbnailSize, (newValue) => {
  emit('settings-thumbnailSize-changed', newValue);
});

watch(() => config.settings.mapProvider, (newValue) => {
  emit('settings-mapProvider-changed', newValue);
});
watch(() => config.settings.tiandituToken, (newValue) => {
  emit('settings-tiandituToken-changed', newValue);
});
watch(() => config.settings.grid.cardBgEnabled, (newValue) => {
  emit('settings-gridCardBgEnabled-changed', newValue);
});
watch(() => config.settings.grid.cardBgColor, (newValue) => {
  emit('settings-gridCardBgColor-changed', newValue);
});
watch(() => config.settings.grid.cardAspect, (newValue) => {
  emit('settings-gridCardAspect-changed', newValue);
});
watch(() => config.settings.grid.labelLines, (newValue) => {
  emit('settings-gridLabelLines-changed', newValue);
});
watch(() => config.settings.grid.style, (newValue) => {
  emit('settings-gridStyle-changed', newValue);
});
watch(() => config.settings.grid.scaling, (newValue) => {
  emit('settings-gridScaling-changed', newValue);
});
const flickParamRows = [
  { key: 'flickSpeedPct', label: 'speed', min: 25, max: 400, step: 5 },
  { key: 'flickPower', label: 'power', min: 1, max: 3, step: 0.1 },
  { key: 'flickWindowMs', label: 'window', min: 30, max: 500, step: 10 },
  { key: 'flickHalfLifeMs', label: 'half_life', min: 5, max: 500, step: 5 },
  { key: 'flickStaleMs', label: 'stale', min: 10, max: 1000, step: 10 },
  { key: 'flickMinSpeed', label: 'min_speed', min: 0.01, max: 5, step: 0.05 },
] as const;
for (const row of flickParamRows) {
  watch(() => config.settings[row.key], (newValue) => {
    emit(`settings-${row.key}-changed`, Number(newValue));
  });
}
watch(() => config.settings.flickPan, (newValue) => {
  emit('settings-flickPan-changed', newValue !== false);
});
watch(() => config.settings.flickStrengthPct, (newValue) => {
  emit('settings-flickStrengthPct-changed', Number(newValue) || 100);
});
watch(() => config.settings.zoomStepAtCursor, (newValue) => {
  emit('settings-zoomStepAtCursor-changed', newValue !== false);
});
watch(() => config.settings.clickToZoom, (newValue) => {
  emit('settings-clickToZoom-changed', newValue === true);
});
watch(() => config.settings.clickToZoomDelayMs, (newValue) => {
  emit('settings-clickToZoomDelayMs-changed', Number(newValue) || 0);
});
watch(() => config.settings.panKeyStepPct, (newValue) => {
  emit('settings-panKeyStepPct-changed', Number(newValue) || 2);
});
watch(() => config.settings.viewportLockMode, (newValue) => {
  emit('settings-viewportLockMode-changed', Number(newValue) === 1 ? 1 : 0);
});
watch(() => config.settings.viewportLockCarry, (newValue) => {
  emit('settings-viewportLockCarry-changed', newValue === true);
});
watch(() => config.settings.infoTipZoomDecimal, (newValue) => {
  emit('settings-infoTipZoomDecimal-changed', newValue === true);
});
watch(() => config.settings.infoTipSeparateBoxes, (newValue) => {
  emit('settings-infoTipSeparateBoxes-changed', newValue === true);
});
watch(() => config.settings.thumbInnerZoom, (newValue) => {
  emit('settings-thumbInnerZoom-changed', newValue !== false);
});
watch(() => config.settings.thumbHoverEnlargePct, (newValue) => {
  emit('settings-thumbHoverEnlargePct-changed', Number(newValue) || 100);
});
watch(() => config.settings.thumbEnlargePct, (newValue) => {
  emit('settings-thumbEnlargePct-changed', Number(newValue) || 100);
});
watch(() => config.settings.grid.thumbnailCorners, (newValue) => {
  emit('settings-gridThumbnailCorners-changed', newValue);
});
watch(() => config.settings.grid.labelPrimary, (newValue) => {
  emit('settings-gridLabelPrimary-changed', newValue);
});
watch(() => config.settings.grid.labelSecondary, (newValue) => {
  emit('settings-gridLabelSecondary-changed', newValue);
});
watch(() => config.settings.grid.justifiedLastRowMatch, (newValue) => {
  emit('settings-gridJustifiedLastRowMatch-changed', newValue !== false);
});
watch(() => config.settings.grid.sizePerFolder, (newValue) => {
  emit('settings-gridSizePerFolder-changed', newValue !== false);
});
watch(() => config.settings.grid.sortPerFolder, (newValue) => {
  emit('settings-gridSortPerFolder-changed', newValue !== false);
});
watch(() => config.settings.grid.filterPerFolder, (newValue) => {
  emit('settings-gridFilterPerFolder-changed', newValue !== false);
});
watch(() => config.settings.grid.libraryAlbumLink, (newValue) => {
  emit('settings-gridLibraryAlbumLink-changed', newValue);
});
watch(() => config.settings.grid.viewportBadges, (newValue) => {
  emit('settings-gridViewportBadges-changed', newValue !== false);
});
watch(() => config.settings.grid.upscaleBadges, (newValue) => {
  emit('settings-gridUpscaleBadges-changed', newValue !== false);
});
watch(() => config.settings.grid.thumbnailBadge, (newValue) => {
  emit('settings-gridThumbnailBadge-changed', newValue);
});
watch(() => config.settings.grid.previewPosition, (newValue) => {
  emit('settings-filmStripViewPreviewPosition-changed', newValue);
});
watch(() => config.settings.mapMarkerSize, (newValue) => {
  emit('settings-mapMarkerSize-changed', newValue);
});
// image viewer settings
watch(() => config.settings.mouseWheelMode, (newValue) => {
  emit('settings-mouseWheelMode-changed', newValue);
});
watch(() => config.settings.navigatorPortraitVisibleThreshold, (value) => {
  const percent = Number(value);
  if (value === '' || value === null || !Number.isFinite(percent) || percent <= 0) return; // field cleared while typing
  emit('settings-navigatorPortraitVisibleThreshold-changed', percent);
});
watch(() => config.settings.navigatorZoomThreshold, (value) => {
  const percent = Number(value);
  if (value === '' || value === null || !Number.isFinite(percent) || percent <= 0) return; // field cleared while typing
  emit('settings-navigatorZoomThreshold-changed', percent);
});
watch(() => config.settings.navigatorViewMode, (newValue) => {
  emit('settings-navigatorViewMode-changed', newValue);
});
watch(() => config.settings.navigatorAdaptiveSize, (newValue) => {
  emit('settings-navigatorAdaptiveSize-changed', newValue !== false);
});
watch(() => config.settings.navigatorViewSize, (newValue) => {
  emit('settings-navigatorViewSize-changed', newValue);
});
watch(() => config.settings.navigatorSharpnessGrid, (newValue) => {
  emit('settings-navigatorSharpnessGrid-changed', newValue);
});
watch(() => [config.settings.hybridDiskCache, config.settings.hybridDiskCacheAlbumsOnly], ([enabled, albumsOnly]) => {
  emit('settings-hybridDiskCache-changed', { enabled: enabled !== false, albumsOnly: albumsOnly !== false });
});
watch(() => config.settings.shiftAdvanceMetadata, (value) => {
  emit('settings-shiftAdvanceMetadata-changed', value === true);
});
watch(() => config.settings.ratingRemovalNotice, (value) => {
  emit('settings-ratingRemovalNotice-changed', value !== false);
});
watch(() => config.settings.thumbGenerationLimit, (value) => {
  if (value === '' || value === null || !Number.isFinite(Number(value))) return; // field cleared while typing
  const limit = Math.min(16, Math.max(1, Math.round(Number(value))));
  void invoke('set_thumb_generation_limit', { limit }).catch(() => {});
  emit('settings-thumbGenerationLimit-changed', limit);
});
watch(() => config.settings.thumbnailBackgroundLoad, (value) => {
  emit('settings-thumbnailBackgroundLoad-changed', value !== false);
});
watch(() => config.settings.diskKeepBrowseCache, (value) => {
  emit('settings-diskKeepBrowseCache-changed', value === true);
});
watch(() => config.settings.fitNoUpscale, (value) => {
  emit('settings-fitNoUpscale-changed', value === true);
});
watch(() => config.settings.viewerTitleInfo, (value) => {
  emit('settings-viewerTitleInfo-changed', value === true);
});
watch(() => config.settings.treeFontScale, (value) => {
  emit('settings-treeFontScale-changed', Number(value || 100));
});
watch(() => config.settings.titleBarHidden, (hidden) => {
  emit('settings-titleBarHidden-changed', hidden !== false);
});
watch(() => [config.settings.infoTipEnabled, config.settings.infoTipLine1, config.settings.infoTipLine2, config.settings.infoTipLine3], ([enabled, line1, line2, line3]) => {
  emit('settings-infoTip-changed', { enabled: enabled !== false, line1: String(line1 ?? ''), line2: String(line2 ?? ''), line3: String(line3 ?? '') });
});
const loadTimingFieldList = LOAD_TIMING_FIELDS as readonly string[];
function loadTimingHas(field: string): boolean {
  return parseLoadTimingFields((config.settings as any).loadTimingFields).includes(field as any);
}
function toggleLoadTimingField(field: string, on: boolean) {
  const current = new Set<string>(parseLoadTimingFields((config.settings as any).loadTimingFields));
  if (on) current.add(field); else current.delete(field);
  (config.settings as any).loadTimingFields = serializeLoadTimingFields(current);
}
watch(() => (config.settings as any).loadTimingFields, (value) => {
  emit('settings-loadTimingFields-changed', String(value ?? ''));
});
const infoTipFieldList = INFO_TIP_FIELDS as readonly string[];
const infoTipLineKey = (line: 1 | 2 | 3) => (['infoTipLine1', 'infoTipLine2', 'infoTipLine3'] as const)[line - 1];
const infoTipLineDefault = (line: 1 | 2 | 3) => [INFO_TIP_DEFAULT_LINE1, INFO_TIP_DEFAULT_LINE2, ''][line - 1];
function infoTipHas(line: 1 | 2 | 3, field: string): boolean {
  return parseInfoTipFields((config.settings as any)[infoTipLineKey(line)], infoTipLineDefault(line)).includes(field as any);
}
function toggleInfoTipField(line: 1 | 2 | 3, field: string, on: boolean) {
  const key = infoTipLineKey(line);
  const current = new Set<string>(parseInfoTipFields((config.settings as any)[key], infoTipLineDefault(line)));
  if (on) current.add(field); else current.delete(field);
  (config.settings as any)[key] = infoTipFieldList.filter((f) => current.has(f)).join(',');
}
watch(() => config.settings.hybridFilter, (newValue) => {
  emit('settings-hybridFilter-changed', newValue);
});
watch(() => config.settings.hybridTileHoverMs, (newValue) => {
  emit('settings-hybridTileHoverMs-changed', newValue);
});
watch(() => config.settings.hybridTileHoverRadius, (newValue) => {
  emit('settings-hybridTileHoverRadius-changed', newValue);
});
watch(() => config.settings.aiSearchEnabled, (newValue) => {
  emit('settings-aiSearchEnabled-changed', newValue === true);
});
watch(() => config.settings.detectMotionPhotos, (newValue) => {
  emit('settings-detectMotionPhotos-changed', newValue === true);
});
watch(() => config.settings.focusGridAfterAlbumClick, (newValue) => {
  emit('settings-focusGridAfterAlbumClick-changed', newValue !== false);
});
watch(() => config.settings.autoRescanOnOpen, (newValue) => {
  emit('settings-autoRescanOnOpen-changed', newValue !== false);
});
watch(() => config.settings.infoInWindow, (newValue) => {
  emit('settings-infoInWindow-changed', newValue === true);
});
watch(() => config.settings.hybridTileQuality, (newValue) => {
  emit('settings-hybridTileQuality-changed', newValue !== false);
});
watch(() => config.settings.hybridTileCenter, (newValue) => {
  emit('settings-hybridTileCenter-changed', newValue === true);
});
watch(() => config.settings.testMtResize, (newValue) => {
  emit('settings-testMtResize-changed', newValue !== false);
});
watch(() => config.settings.testCropInResizer, (newValue) => {
  emit('settings-testCropInResizer-changed', newValue !== false);
});
watch(() => config.settings.testParSharpen, (newValue) => {
  emit('settings-testParSharpen-changed', newValue !== false);
});
watch(() => config.settings.testHalfCopy, (newValue) => {
  emit('settings-testHalfCopy-changed', newValue !== false);
});
watch(() => config.settings.testRamWait, (newValue) => {
  emit('settings-testRamWait-changed', newValue !== false);
});
watch(() => config.settings.testParFit, (newValue) => {
  emit('settings-testParFit-changed', newValue !== false);
});
watch(() => config.settings.testRamOnOpen, (newValue) => {
  emit('settings-testRamOnOpen-changed', newValue !== false);
});
watch(() => config.settings.jpegRam, (newValue) => {
  emit('settings-jpegRam-changed', newValue);
});
watch(() => config.settings.jpegRamMaxMp, (newValue) => {
  emit('settings-jpegRamMaxMp-changed', newValue);
});
watch(() => config.settings.jpegRamBudgetMb, (newValue) => {
  emit('settings-jpegRamBudgetMb-changed', newValue);
});
watch(() => config.settings.hybridTileProgressive, (newValue) => {
  emit('settings-hybridTileProgressive-changed', newValue !== false);
});
watch(() => config.settings.hybridTilePrefetch, (newValue) => {
  emit('settings-hybridTilePrefetch-changed', newValue !== false);
});
watch(() => config.settings.hybridTileMegapixels, (newValue) => {
  emit('settings-hybridTileMegapixels-changed', newValue);
});
watch(() => config.settings.hybridSharpness, (newValue) => {
  emit('settings-hybridSharpness-changed', newValue);
});
watch(() => config.settings.hybridTileSharpness, (newValue) => {
  emit('settings-hybridTileSharpness-changed', newValue);
});
watch(() => config.settings.zoomPixelated, (newValue) => {
  emit('settings-zoomPixelated-changed', newValue !== false);
});
watch(() => config.settings.toolbarToneThemeBelow, (newValue) => {
  emit('settings-toolbarToneThemeBelow-changed', Number(newValue));
});
watch(() => config.settings.toolbarToneBlackFrom, (newValue) => {
  emit('settings-toolbarToneBlackFrom-changed', Number(newValue));
});
watch(() => config.settings.toolbarToneDarkGreyFrom, (newValue) => {
  emit('settings-toolbarToneDarkGreyFrom-changed', Number(newValue));
});
watch(() => config.settings.toolbarToneDarkGreyColor, (newValue) => {
  emit('settings-toolbarToneDarkGreyColor-changed', Number(newValue));
});
watch(() => config.settings.toolbarIconsAdaptive, (newValue) => {
  emit('settings-toolbarIconsAdaptive-changed', newValue || 'perIcon');
});
watch(() => config.settings.toolbarSelectedNoBackground, (newValue) => {
  emit('settings-toolbarSelectedNoBackground-changed', newValue !== false);
});
watch(() => config.settings.toolbarIconsShadow, (newValue) => {
  emit('settings-toolbarIconsShadow-changed', newValue === true);
});
watch(() => config.settings.toolbarHideOnLoupe, (newValue) => {
  emit('settings-toolbarHideOnLoupe-changed', newValue !== false);
});
watch(() => config.settings.toolbarIconsOnlyPinned, (newValue) => {
  emit('settings-toolbarIconsOnlyPinned-changed', newValue !== false);
});
watch(() => config.settings.hideCursorIdle, (newValue) => {
  emit('settings-hideCursorIdle-changed', newValue !== false);
});
// External upscaler of small photos: every setting is sent to the other windows as it changes.
watch(() => config.settings.upscaleCycleNotice, (value) => {
  emit('settings-upscaleCycleNotice-changed', value || 'always');
});
for (const key of [...UPSCALER_SETTING_KEYS, ...UPSCALE_STUDIO_SETTING_KEYS]) {
  watch(() => (config.settings as any)[key], (value) => emit(`settings-${key}-changed`, value));
}
async function browseStudioOutDir() {
  const selected = await openDialog({ multiple: false, directory: true });
  if (typeof selected === 'string' && selected) config.settings.upscaleStudioOutDir = selected;
}
async function browseSupirDir() {
  const selected = await openDialog({ multiple: false, directory: true });
  if (typeof selected === 'string' && selected) config.settings.upscaleSupirDir = selected;
}
async function browseUpscalerProgram() {
  const selected = await openDialog({ multiple: false, directory: false });
  if (typeof selected === 'string' && selected) config.settings.upscalerProgram = selected;
}
async function browseUpscalerModelDir() {
  const selected = await openDialog({ multiple: false, directory: true });
  if (typeof selected === 'string' && selected) config.settings.upscalerModelDir = selected;
}
const upscaleMoving = ref(false);
async function moveUpscaledToPhotos() {
  if (upscaleMoving.value) return;
  upscaleMoving.value = true;
  try {
    const result = await migrateUpscaledToPhotos(config.settings);
    config.settings.upscaleMigratedToPhotos = true;
    if (result.failed > 0) toast.warning(t('settings.image_view.upscale_moved_failed', { count: result.moved, failed: result.failed }));
    else toast.success(t('settings.image_view.upscale_moved', { count: result.moved }));
  } catch (error) {
    toast.error(String(error));
  } finally {
    upscaleMoving.value = false;
  }
}
watch(() => config.settings.upscaleStoreNextToPhotos, (value) => {
  emit('settings-upscaleStoreNextToPhotos-changed', value !== false);
});
watch(() => config.settings.upscaleMigratedToPhotos, (value) => {
  emit('settings-upscaleMigratedToPhotos-changed', value === true);
});
async function clearUpscalerCache() {
  try {
    const removed = await invoke<number>('upscale_clear_cache');
    resetUpscaleLevels(true);
    toast.success(t('settings.image_view.upscaler_cache_cleared', { count: removed }));
  } catch (error) {
    toast.error(String(error));
  }
}
watch(() => config.settings.hybridPreview, (newValue) => {
  emit('settings-hybridPreview-changed', newValue !== false);
});
watch(() => config.settings.pngBackendMinMp, (value) => {
  const mp = Number(value);
  if (value === '' || value === null || !Number.isFinite(mp) || mp <= 0) return; // field cleared while typing
  void invoke('set_png_backend_min_pixels', { pixels: Math.round(mp * 1_000_000) }).catch(() => {});
  emit('settings-pngBackendMinMp-changed', mp);
});
watch(() => config.settings.pngBackendPreview, (newValue) => {
  emit('settings-pngBackendPreview-changed', newValue !== false);
});

const panBeyondEdgesMode = computed({
  get: () => normalizePanMode(config.settings.panBeyondEdges),
  set: (value: number) => { config.settings.panBeyondEdges = value; },
});
watch(() => config.settings.panBeyondEdges, (newValue) => {
  emit('settings-panBeyondEdges-changed', newValue);
});

watch(() => config.settings.stageBeforeShow, (newValue) => {
  emit('settings-stageBeforeShow-changed', newValue);
});
watch(() => config.settings.loadingBackgroundColor, (newValue) => {
  emit('settings-loadingBackgroundColor-changed', newValue);
});
watch(() => [config.settings.thumbHighlightEnabled, config.settings.thumbHighlightColor], ([enabled, color]) => {
  emit('settings-thumbHighlight-changed', { enabled, color });
});
watch(() => config.settings.showLoadTiming, (value) => {
  emit('settings-showLoadTiming-changed', value === true);
});
watch(() => config.settings.albumCoverIcons, (value) => {
  emit('settings-albumCoverIcons-changed', value !== false);
});
watch(() => config.settings.scrollbarNarrow, (value) => {
  emit('settings-scrollbarNarrow-changed', value !== false);
});
watch(() => config.settings.thumbHighlightBar, (value) => {
  emit('settings-thumbHighlightBar-changed', value !== false);
});
watch(() => config.settings.rasterWarm, (newValue) => {
  emit('settings-rasterWarm-changed', newValue);
});
watch(() => config.settings.transparencyChecker, (newValue) => {
  emit('settings-transparencyChecker-changed', newValue);
});
watch(() => config.settings.transparencyCheckerA, (newValue) => {
  emit('settings-transparencyCheckerA-changed', newValue);
});
watch(() => config.settings.transparencyCheckerB, (newValue) => {
  emit('settings-transparencyCheckerB-changed', newValue);
});
watch(() => config.settings.transparencyCheckerSize, (newValue) => {
  emit('settings-transparencyCheckerSize-changed', newValue);
});
watch(() => config.settings.transparencyColor, (newValue) => {
  emit('settings-transparencyColor-changed', newValue);
});
watch(() => config.settings.viewBackground, (newValue) => {
  emit('settings-viewBackground-changed', newValue);
});
watch(() => config.settings.slideShowTransition, (newValue) => {
  emit('settings-slideShowTransition-changed', newValue);
});
watch(() => config.settings.autoPlayVideo, (newValue) => {
  emit('settings-autoPlayVideo-changed', newValue);
});
watch(() => config.settings.loopVideo, (newValue) => {
  emit('settings-loopVideo-changed', newValue);
});

// image search settings
watch(() => config.settings.imageSearch.model, (newValue) => {
  emit('settings-imageSearchModel-changed', newValue);
});
watch(() => config.settings.imageSearch.thresholdIndex, (newValue) => {
  emit('settings-imageSearchThresholdIndex-changed', newValue);
});
watch(similarPhotoGroupingThresholdIndex, (newValue) => {
  emit('settings-similarPhotoGroupingThresholdIndex-changed', newValue);
});

// face settings
watch(() => config.settings.face.enabled, (newValue) => {
  emit('settings-faceEnabled-changed', newValue);
});
watch(() => config.settings.face.clusterThresholdIndex, (newValue) => {
  emit('settings-faceClusterThresholdIndex-changed', newValue);
});

// Handle keyboard shortcuts
function handleKeyDown(event: KeyboardEvent) {
  if (showStatusBarFieldsDialog.value) return;
  if (cleanupOpen.value) {
    if (event.key === 'Escape') {
      event.preventDefault();
      if (!cleanupRunning.value) cleanupOpen.value = false;
    }
    if (event.key === 'Tab' && cleanupRunning.value) event.preventDefault();
    return;
  }
  const navigationKeys = ['Tab', 'Escape'];

  // Disable default behavior for certain keys
  if (navigationKeys.includes(event.key)) {
    event.preventDefault();
  }

  switch (event.key) {
    case 'Tab': {
      const tabs = settingsTabs.value;
      const current = tabs.findIndex(tab => tab.id === config.settings.tabIndex);
      config.settings.tabIndex = tabs[(current + 1) % tabs.length].id;
      break;
    }
    case 'Escape':
      if (showThumbnailMigrationDialog.value) { void cancelThumbnailMigration(); return; }
      if (isChangingThumbnailCache.value) return;
      // Close the topmost dialog first
      if (showBackupDialog.value) { showBackupDialog.value = false; return; }
      if (showRestoreDialog.value) { showRestoreDialog.value = false; return; }
      if (showChangeDbStorageDialog.value) { showChangeDbStorageDialog.value = false; return; }
      if (showResetDbStorageDialog.value) { showResetDbStorageDialog.value = false; return; }
      appWindow.close(); // Close the window
      break;
  }
}

async function chooseThumbnailCacheDir() {
  try {
    const result = await openDialog({
      title: t('settings.advanced.thumbnail_cache.current_location'),
      multiple: false,
      directory: true,
    });
    if (typeof result === 'string') prepareThumbnailMigration(result);
  } catch (error) {
    toast.error(String(error));
  }
}

async function prepareThumbnailMigration(newDir: string | null) {
  const request = ++thumbnailMigrationPreviewRequest;
  pendingThumbnailCacheDir.value = newDir;
  thumbnailCacheProgress.value = { phase: 'counting', completed: 0, total: 0 };
  thumbnailMigrationError.value = '';
  thumbnailMigrationCancelling.value = false;
  thumbnailMigrationCancelled.value = false;
  thumbnailMigrationPreview.value = 'counting';
  showThumbnailMigrationDialog.value = true;
  try {
    const total = await getThumbnailCacheMigrationCount();
    if (request !== thumbnailMigrationPreviewRequest || !showThumbnailMigrationDialog.value) return;
    thumbnailCacheProgress.value = { phase: 'counting', completed: 0, total };
    thumbnailMigrationPreview.value = 'ready';
  } catch (error: any) {
    if (request !== thumbnailMigrationPreviewRequest || !showThumbnailMigrationDialog.value) return;
    thumbnailMigrationPreview.value = error?.code === 'SOURCE_UNAVAILABLE' ? 'unavailable' : 'error';
    if (thumbnailMigrationPreview.value === 'error') thumbnailMigrationError.value = error?.message || String(error);
  }
}

async function cancelThumbnailMigration() {
  if (!isChangingThumbnailCache.value) {
    showThumbnailMigrationDialog.value = false;
    return;
  }
  if (thumbnailMigrationCancelling.value) return;
  thumbnailMigrationCancelling.value = true;
  const operationId = thumbnailMigrationOperationId;
  try {
    // A click can arrive before the start command is registered in the backend.
    // Retry only this operation; a late cancellation must never affect a retry.
    while (isChangingThumbnailCache.value && thumbnailMigrationOperationId === operationId) {
      if (await cancelThumbnailCacheMigration(operationId)) return;
      await new Promise(resolve => setTimeout(resolve, 100));
    }
  } catch (error: any) {
    if (thumbnailMigrationOperationId === operationId) {
      thumbnailMigrationCancelling.value = false;
      thumbnailMigrationError.value = error?.message || String(error);
    }
  }
}

async function moveThumbnailCache(newDir: string | null) {
  if (isChangingThumbnailCache.value || isChangingDbStorage.value || thumbnailMigrationPreview.value === 'counting' || thumbnailMigrationPreview.value === 'error') return;
  isChangingThumbnailCache.value = true;
  thumbnailMigrationOperationId = crypto.randomUUID();
  thumbnailMigrationCancelling.value = false;
  thumbnailMigrationCancelled.value = false;
  thumbnailMigrationError.value = '';
  thumbnailCacheProgress.value = { phase: 'counting', completed: 0, total: thumbnailCacheProgress.value.total };
  try {
    const onProgress = (progress: any) => {
      // Keep the preview total visible while the backend verifies the current files.
      thumbnailCacheProgress.value = progress.phase === 'counting'
        ? { ...progress, total: thumbnailCacheProgress.value.total }
        : progress;
      if (progress.phase !== 'counting') thumbnailMigrationPreview.value = 'ready';
    };
    const move = (allowMissingSource = false) =>
      changeThumbnailCacheLocation(newDir, onProgress, allowMissingSource, thumbnailMigrationOperationId);
    let result: any;
    try {
      result = await move();
    } catch (error: any) {
      if (error?.code !== 'SOURCE_UNAVAILABLE') throw error;
      if (thumbnailMigrationCancelling.value) { showThumbnailMigrationDialog.value = false; return; }
      thumbnailCacheAvailable.value = false;
      const confirmed = await ask(t('settings.advanced.thumbnail_cache.rebuild_message'), {
        title: t('settings.advanced.thumbnail_cache.current_location'),
        kind: 'warning',
        okLabel: t('settings.advanced.thumbnail_cache.rebuild_confirm'),
        cancelLabel: t('msgbox.cancel'),
      });
      if (!confirmed || thumbnailMigrationCancelling.value) return;
      result = await move(true);
    }
    thumbnailCacheDir.value = result.path;
    thumbnailCacheAvailable.value = true;
    hasCustomThumbnailCache.value = result.custom;
    showThumbnailMigrationDialog.value = false;
    if (result.cleanupWarnings?.length) {
      toast.warning(`${t('settings.advanced.thumbnail_cache.cleanup_warning')}\n${result.cleanupWarnings.join('\n')}`, { duration: 10000 });
    } else {
      toast.success(t('settings.advanced.thumbnail_cache.success'));
    }
  } catch (error: any) {
    if (error?.code === 'CANCELLED') {
      thumbnailMigrationCancelled.value = true;
      thumbnailCacheProgress.value = { ...thumbnailCacheProgress.value, completed: 0 };
    } else {
      thumbnailMigrationError.value = error?.message || String(error);
    }
  } finally {
    isChangingThumbnailCache.value = false;
    thumbnailMigrationCancelling.value = false;
    thumbnailMigrationOperationId = '';
  }
}

async function selectDbStorageDir() {
  if (Number(libConfig.index.status || 0) === 1) {
    toast.error(localeMsg.value.settings?.database?.busy_library_indexing || 'Cannot change the data location while library indexing is running.');
    return;
  }

  const faceIndexState = await isFaceIndexing();
  if (Array.isArray(faceIndexState) && faceIndexState[0] === true) {
    toast.error(localeMsg.value.settings?.database?.busy_face_indexing || 'Cannot change the data location while face indexing is running.');
    return;
  }

  showChangeDbStorageDialog.value = true;
}

async function chooseDbStorageDir() {
  showChangeDbStorageDialog.value = false;

  const result = await openDialog({
    title: localeMsg.value.settings?.database?.change_location || 'Move data to another folder',
    multiple: false,
    directory: true,
  });

  if (!result || Array.isArray(result) || isChangingDbStorage.value) return;

  try {
    isChangingDbStorage.value = true;
    const newPath = await changeDbStorageDir(result);
    dbStorageDir.value = String(newPath.path || result);
    hasCustomDbStorage.value = true;
    if (newPath.cleanupWarnings?.length) {
      toast.warning(`${localeMsg.value.settings?.database?.cleanup_warning || 'Library data was moved, but some old files could not be removed:'}\n${newPath.cleanupWarnings.join('\n')}`, { duration: 10000 });
    } else {
      toast.success(localeMsg.value.settings?.database?.change_success || 'Library data has been moved successfully');
    }
  } catch (error: any) {
    toast.error(error?.message || String(error));
  } finally {
    isChangingDbStorage.value = false;
  }
}

async function restoreDefaultDbStorageDir() {
  if (Number(libConfig.index.status || 0) === 1) {
    toast.error(localeMsg.value.settings?.database?.busy_library_indexing || 'Cannot change the data location while library indexing is running.');
    return;
  }

  const faceIndexState = await isFaceIndexing();
  if (Array.isArray(faceIndexState) && faceIndexState[0] === true) {
    toast.error(localeMsg.value.settings?.database?.busy_face_indexing || 'Cannot change the data location while face indexing is running.');
    return;
  }

  showResetDbStorageDialog.value = true;
}

async function confirmResetDbStorageDir() {
  showResetDbStorageDialog.value = false;

  try {
    isChangingDbStorage.value = true;
    const newPath = await resetDbStorageDir();
    dbStorageDir.value = String(newPath.path || '');
    hasCustomDbStorage.value = false;
    if (newPath.cleanupWarnings?.length) {
      toast.warning(`${localeMsg.value.settings?.database?.cleanup_warning || 'Library data was moved, but some old files could not be removed:'}\n${newPath.cleanupWarnings.join('\n')}`, { duration: 10000 });
    } else {
      toast.success(localeMsg.value.settings?.database?.restore_default_success || 'Library data has been moved back to the default location');
    }
  } catch (error: any) {
    toast.error(error?.message || String(error));
  } finally {
    isChangingDbStorage.value = false;
  }
}

function normalizeScale(value: number) {
  return SCALE_VALUES.find((item) => item === Number(value)) ?? 1;
}

function applyWindowScale(scale: number) {
  const normalizedScale = normalizeScale(scale);
  document.documentElement.style.fontSize = `${normalizedScale * 16}px`;
}

async function updateSettingsWindowSize(scale: number) {
  const normalizedScale = normalizeScale(scale);
  const width = Math.round(SETTINGS_BASE_WIDTH * normalizedScale);
  const height = Math.round(SETTINGS_BASE_HEIGHT * normalizedScale);
  const size = new LogicalSize(width, height);

  await appWindow.setMinSize(size);
  await appWindow.setSize(size);
}

</script>
