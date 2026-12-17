<template>
  <div class="w-screen h-screen flex flex-col overflow-hidden bg-base-300 text-base-content/80 select-none">
    <!-- confirmation of removing a preview, at the cursor; a click elsewhere keeps it -->
    <div
      v-if="removeAsk"
      ref="removeAskRef"
      class="fixed z-[100] -translate-x-1/2 -translate-y-full"
      :style="{ left: `${removeAsk.x}px`, top: `${removeAsk.y - 8}px` }"
    >
      <button class="btn btn-sm btn-error shadow-lg whitespace-nowrap" @click="confirmRemovePreview">
        {{ $t('upscale_studio.remove_preview', { n: removeAsk.index + 1 }) }}
      </button>
    </div>
    <TitleBar v-if="showDesktopTitleBar" :titlebar="titleText" :resizable="true" viewName="UpscaleStudio" class="shrink-0 z-50" />
    <div class="flex-1 flex min-h-0">
      <!-- Photo: wheel = zoom, drag = move, click = preview of that place -->
      <div class="flex-1 min-w-0 flex flex-col">
        <div
          ref="stageRef"
          class="relative flex-1 min-h-0 overflow-hidden"
          :class="panning ? 'cursor-grabbing' : 'cursor-crosshair'"
          @wheel.prevent="onWheel"
          @pointerdown="onPointerDown"
          @pointermove="onPointerMove"
          @pointerup="onPointerUp"
          @pointercancel="onPointerCancel"
          @pointerleave="hover = null"
          @contextmenu.prevent
        >
          <div v-if="photoUrl" class="absolute left-0 top-0 origin-top-left" :style="layerStyle">
            <img :src="showingFull && shownPreview?.full ? shownPreview.full.url : photoUrl" :style="{ width: `${photo.width}px`, height: `${photo.height}px` }" class="block max-w-none" draggable="false" />
            <template v-if="shownPreview && !comparing && !showingFull">
              <img
                v-for="(patch, p) in shownPreview.patches"
                :key="`${shownPreview.id}-${p}`"
                :src="patch.url"
                class="absolute block max-w-none"
                :style="rectStyle(patch.rect)"
                draggable="false"
              />
              <div
                v-for="(patch, p) in shownPreview.patches"
                :key="`o-${shownPreview.id}-${p}`"
                class="absolute pointer-events-none"
                :style="{ ...rectStyle(patch.rect), outline: `${1 / view.s}px solid rgba(255,255,255,0.45)` }"
              ></div>
            </template>
            <div
              v-if="hover && (!region || ctrlHeld) && !panning && !comparing && !showingFull"
              class="absolute pointer-events-none"
              :style="{ ...rectStyle(hover), outline: `${1.5 / view.s}px dashed rgba(255,255,255,0.85)`, boxShadow: `0 0 0 ${1 / view.s}px rgba(0,0,0,0.5)` }"
            ></div>
            <div
              v-if="region && !showingFull"
              class="absolute pointer-events-none"
              :style="{ ...rectStyle(region), outline: `${2 / view.s}px solid ${busyPreview ? 'var(--color-warning)' : 'white'}`, boxShadow: `0 0 0 ${1 / view.s}px rgba(0,0,0,0.6)` }"
            ></div>
          </div>
          <div v-if="loadingPhoto" class="absolute inset-0 flex items-center justify-center">
            <span class="loading loading-dots text-primary"></span>
          </div>
          <div v-else-if="photoError" class="absolute inset-0 flex items-center justify-center p-6 text-error text-sm">{{ photoError }}</div>
          <div
            v-if="photoUrl && !region && !job"
            class="pointer-events-none absolute bottom-3 left-1/2 -translate-x-1/2 rounded-box bg-base-100/80 px-3 py-1 text-xs"
          >{{ $t('upscale_studio.click_hint') }}</div>
          <div
            v-if="previews.length"
            class="pointer-events-none absolute left-3 top-3 rounded-box bg-base-100/80 px-2 py-1 text-[10px] font-semibold uppercase tracking-wide"
          >{{ shownLabel }}</div>
        </div>
        <!-- Preview controls -->
        <div class="relative h-11 shrink-0 flex items-center gap-2 px-3 bg-base-200/70 border-t border-base-content/5 text-xs">
          <span class="text-base-content/50">{{ $t('upscale_studio.preview_size') }}</span>
          <div class="join">
            <button
              v-for="size in PREVIEW_SIZES"
              :key="size.value"
              class="btn btn-xs join-item"
              :class="Number(cfg.previewSize) === size.value ? 'btn-primary' : ''"
              @click="setPreviewSize(size.value)"
            >{{ $t(size.label) }}</button>
          </div>
          <button class="btn btn-xs" :disabled="!region && shownIndex < 0" :title="$t('upscale_studio.clear_hint')" @click="clearSelection">{{ $t('upscale_studio.clear') }}</button>
          <!-- previews to compare: 1-9, 0 = original, hold Space = original -->
          <div v-if="previews.length" class="absolute left-1/2 -translate-x-1/2 flex items-center gap-1">
            <button
              class="btn btn-xs"
              :class="shownIndex < 0 || comparing ? 'btn-primary' : ''"
              :title="$t('upscale_studio.compare_hint')"
              @click="showPreview(-1)"
            >{{ $t('upscale_studio.original') }}</button>
            <button
              v-for="(item, index) in previews"
              :key="item.id"
              class="btn btn-xs min-w-16"
              :class="shownIndex === index && !comparing ? 'btn-primary' : ''"
              :title="previewTitle(index)"
              @click="showPreview(index)"
              @dblclick="usePreviewParams(index)"
              @contextmenu.prevent="askRemovePreview(index, $event)"
            >{{ item.patches.length ? $t('upscale_studio.preview_n', { n: index + 1 }) : $t('upscale_studio.result_n', { n: index + 1 }) }}<span v-if="item.patches.length > 1" class="ml-0.5 opacity-60">({{ item.patches.length }})</span><span v-if="item.full && item.patches.length" class="ml-0.5">★</span></button>
          </div>
          <div class="flex-1"></div>
          <button class="btn btn-xs" :disabled="!photoUrl" @click="fitView">{{ $t('upscale_studio.fit') }}</button>
          <button class="btn btn-xs" :disabled="!photoUrl" :title="$t('upscale_studio.result_1to1_hint')" @click="resultOneToOne">{{ $t('upscale_studio.result_1to1') }}</button>
        </div>
      </div>

      <!-- Parameters -->
      <div class="w-[380px] shrink-0 flex flex-col bg-base-200/70 border-l border-base-content/5">
        <div class="flex-1 min-h-0 overflow-y-auto p-3 flex flex-col gap-3 text-sm">
          <div class="text-xs text-base-content/50 leading-5">
            <div class="truncate" :title="filePath">{{ fileName }}</div>
            <div v-if="photo.width" class="tabular-nums">
              {{ photo.width }}×{{ photo.height }} → {{ outSize.width }}×{{ outSize.height }}
              <span v-if="outSize.reduced" class="text-warning">({{ $t('upscale_studio.scale_reduced', { scale: fmt(outSize.scale) }) }})</span>
            </div>
          </div>

          <!-- the engine: SUPIR (describes and paints details in) or SeedVR2 (one quick step, no prompts) -->
          <div class="flex items-center justify-between gap-2">
            <span>{{ $t('upscale_studio.engine') }}</span>
            <div class="join">
              <button class="btn btn-sm join-item" :class="!isSv ? 'btn-primary' : ''" :disabled="!!job" :title="$t('upscale_studio.engine_supir_hint')" @click="cfg.engine = 'supir'">SUPIR</button>
              <button class="btn btn-sm join-item" :class="isSv ? 'btn-primary' : ''" :disabled="!!job" :title="$t('upscale_studio.engine_seedvr2_hint')" @click="cfg.engine = 'seedvr2'">SeedVR2</button>
            </div>
          </div>

          <!-- presets -->
          <div class="flex flex-col gap-1.5 rounded-box bg-base-100/20 p-2">
            <div class="flex items-center gap-1">
              <select class="select select-bordered select-sm flex-1 min-w-0" :value="cfg.preset || ''" @change="loadPreset(($event.target as HTMLSelectElement).value)">
                <option value="">{{ $t('upscale_studio.preset_none') }}</option>
                <option v-for="preset in presets" :key="preset.name" :value="preset.name">{{ preset.name }}{{ preset.name === cfg.preset && presetModified ? ' *' : '' }}</option>
              </select>
              <button class="btn btn-sm" :disabled="!currentPreset || !presetModified" :title="$t('upscale_studio.preset_save_hint')" @click="savePreset">{{ $t('upscale_studio.preset_save') }}</button>
              <button class="btn btn-sm" @click="openSaveAs">{{ $t('upscale_studio.preset_save_as') }}</button>
              <button class="btn btn-sm" :disabled="!currentPreset" :title="$t('upscale_studio.preset_delete')" @click="deletePreset">✕</button>
            </div>
            <div v-if="saveAs.open" class="flex flex-col gap-1.5">
              <input
                ref="saveAsInput"
                type="text"
                class="input input-bordered input-sm w-full"
                spellcheck="false"
                :placeholder="$t('upscale_studio.preset_name')"
                v-model="saveAs.name"
                @keydown.enter.prevent="confirmSaveAs"
                @keydown.esc.prevent="saveAs.open = false"
              />
              <div class="flex items-center gap-3 text-xs">
                <label class="flex items-center gap-1 cursor-pointer"><input type="checkbox" class="checkbox checkbox-xs" v-model="saveAs.seed" />{{ $t('upscale_studio.preset_with_seed') }}</label>
                <label class="flex items-center gap-1 cursor-pointer"><input type="checkbox" class="checkbox checkbox-xs" v-model="saveAs.scale" />{{ $t('upscale_studio.preset_with_scale') }}</label>
                <div class="flex-1"></div>
                <button class="btn btn-xs" @click="saveAs.open = false">{{ $t('upscale_studio.cancel') }}</button>
                <button class="btn btn-xs btn-primary" :disabled="!saveAs.name.trim()" @click="confirmSaveAs">{{ $t('upscale_studio.preset_save') }}</button>
              </div>
            </div>
            <button class="btn btn-ghost btn-xs self-start" :title="$t('upscale_studio.load_txt_hint')" @click="loadFromTxt">{{ $t('upscale_studio.load_txt') }}</button>
          </div>

          <div v-if="isSv" class="flex items-center justify-between gap-2">
            <span>{{ $t('upscale_studio.variant') }}</span>
            <select class="select select-bordered select-sm w-48" v-model="cfg.svModel">
              <option v-for="model in SEEDVR2_MODELS" :key="model.id" :value="model.id">{{ model.label }}</option>
            </select>
          </div>
          <div v-else class="flex items-center justify-between gap-2">
            <span>{{ $t('upscale_studio.variant') }}</span>
            <div class="join">
              <button class="btn btn-sm join-item" :class="cfg.variant === 'Q' ? 'btn-primary' : ''" :title="$t('upscale_studio.variant_q_hint')" @click="cfg.variant = 'Q'">SUPIR-v0Q</button>
              <button class="btn btn-sm join-item" :class="cfg.variant === 'F' ? 'btn-primary' : ''" :title="$t('upscale_studio.variant_f_hint')" @click="cfg.variant = 'F'">SUPIR-v0F</button>
            </div>
          </div>

          <div class="flex items-center justify-between gap-2">
            <span>{{ $t('upscale_studio.scale') }}</span>
            <div class="flex items-center gap-1">
              <button v-for="value in [2, 3, 4]" :key="value" class="btn btn-xs" :class="Number(cfg.scale) === value ? 'btn-primary' : ''" @click="cfg.scale = value">{{ value }}×</button>
              <input type="number" min="1" max="8" step="0.1" class="input input-bordered input-sm w-20 text-right" v-model.number="cfg.scale" />
            </div>
          </div>

          <template v-if="!isSv">
          <div v-for="field in NUMBER_FIELDS" :key="field.key" class="flex flex-col gap-0.5">
            <div class="flex items-center justify-between gap-2">
              <span :title="$t(field.hint)">{{ $t(field.label) }}</span>
              <input
                type="number"
                :min="field.min"
                :max="field.max"
                :step="field.step"
                class="input input-bordered input-sm w-24 text-right"
                v-model.number="(cfg as any)[field.key]"
              />
            </div>
            <input
              type="range"
              class="range range-xs"
              :min="field.min"
              :max="field.max"
              :step="field.step"
              :value="(cfg as any)[field.key]"
              @input="(cfg as any)[field.key] = Number(($event.target as HTMLInputElement).value)"
            />
            <div class="text-[11px] text-base-content/35 leading-4">{{ $t(field.hint) }}</div>
          </div>
          <button class="btn btn-xs self-start" @click="resetGuidance">{{ $t('upscale_studio.reset_variant_defaults') }}</button>
          </template>

          <div class="flex items-center justify-between gap-2">
            <span>{{ $t('upscale_studio.seed') }}</span>
            <div class="flex items-center gap-1">
              <input type="number" min="0" max="2147483647" step="1" class="input input-bordered input-sm w-28 text-right" v-model.number="cfg.seed" />
              <button class="btn btn-sm" :title="$t('upscale_studio.seed_random')" @click="cfg.seed = Math.floor(Math.random() * 65536)">🎲</button>
            </div>
          </div>

          <template v-if="!isSv">
          <div class="flex flex-col gap-1">
            <div class="flex items-center justify-between gap-2">
              <span>{{ $t('upscale_studio.caption') }}</span>
              <button
                class="btn btn-xs"
                :disabled="!photo.input || !!captionJob"
                :title="$t('upscale_studio.describe_hint')"
                @click="describePhoto"
              >
                <span v-if="captionJob" class="loading loading-spinner loading-xs"></span>
                <span v-else>✨</span>
                {{ captionJob ? captionPhaseText : $t('upscale_studio.describe') }}
              </button>
            </div>
            <textarea class="textarea textarea-bordered textarea-sm h-16 text-xs leading-4" spellcheck="false" v-model="cfg.caption" :placeholder="$t('upscale_studio.caption_placeholder')" @input="syncPromptToCaption"></textarea>
          </div>
          <!-- prompt pairs for kinds of photos, and own ones -->
          <div class="flex flex-col gap-1">
            <span>{{ $t('upscale_studio.prompt_style') }}</span>
            <div class="flex items-center gap-1">
              <select class="select select-bordered select-sm flex-1 min-w-0" :value="currentPromptStyleId" @change="applyPromptStyle(($event.target as HTMLSelectElement).value)">
                <option v-if="!currentPromptStyleId" value="" disabled>{{ $t('upscale_studio.prompt_style_edited') }}</option>
                <optgroup :label="$t('upscale_studio.prompt_style_builtin')">
                  <option v-for="style in BUILTIN_PROMPT_STYLES" :key="style.id" :value="style.id">{{ $t(style.label) }}</option>
                </optgroup>
                <optgroup v-if="customPromptStyles.length" :label="$t('upscale_studio.prompt_style_own')">
                  <option v-for="style in customPromptStyles" :key="style.name" :value="`custom:${style.name}`">{{ style.name }}</option>
                </optgroup>
              </select>
              <button class="btn btn-sm" :title="$t('upscale_studio.prompt_style_save_hint')" @click="openPromptSave">{{ $t('upscale_studio.preset_save_as') }}</button>
              <button class="btn btn-sm" :disabled="!currentPromptStyleId.startsWith('custom:')" :title="$t('upscale_studio.prompt_style_delete')" @click="deletePromptStyle">✕</button>
            </div>
            <div v-if="promptSave.open" class="flex items-center gap-1">
              <input
                ref="promptSaveInput"
                type="text"
                class="input input-bordered input-sm flex-1 min-w-0"
                spellcheck="false"
                :placeholder="$t('upscale_studio.prompt_style_name')"
                v-model="promptSave.name"
                @keydown.enter.prevent="confirmPromptSave"
                @keydown.esc.prevent="promptSave.open = false"
              />
              <button class="btn btn-xs" @click="promptSave.open = false">{{ $t('upscale_studio.cancel') }}</button>
              <button class="btn btn-xs btn-primary" :disabled="!promptSave.name.trim()" @click="confirmPromptSave">{{ $t('upscale_studio.preset_save') }}</button>
            </div>
          </div>
          <div class="flex flex-col gap-1">
            <div class="flex items-center justify-between">
              <span>{{ $t('upscale_studio.a_prompt') }}</span>
              <button class="btn btn-ghost btn-xs" :disabled="aPrompt.trim() === defaultPositive" @click="aPrompt = defaultPositive">{{ $t('upscale_studio.default') }}</button>
            </div>
            <textarea class="textarea textarea-bordered textarea-sm h-24 text-xs leading-4" spellcheck="false" v-model="aPrompt"></textarea>
            <div class="text-[11px] leading-4" :class="positiveCount.tokens > CLIP_TOKENS ? 'text-warning' : 'text-base-content/35'" :title="$t('upscale_studio.tokens_hint')">
              {{ $t(positiveCount.exact ? 'upscale_studio.tokens' : 'upscale_studio.tokens_approx', { n: positiveCount.tokens, max: CLIP_TOKENS }) }}
            </div>
            <div v-if="positiveCut" class="text-[11px] leading-4 text-warning/80 line-clamp-3" :title="positiveCut">
              {{ $t('upscale_studio.tokens_cut') }} <span class="line-through">{{ positiveCut }}</span>
            </div>
          </div>
          <div class="flex flex-col gap-1">
            <div class="flex items-center justify-between">
              <span>{{ $t('upscale_studio.n_prompt') }}</span>
              <button class="btn btn-ghost btn-xs" :disabled="cfg.nPrompt === null" @click="cfg.nPrompt = null">{{ $t('upscale_studio.default') }}</button>
            </div>
            <textarea class="textarea textarea-bordered textarea-sm h-24 text-xs leading-4" spellcheck="false" v-model="nPrompt"></textarea>
          </div>

          <details class="rounded-box bg-base-100/20 px-2 py-1">
            <summary class="cursor-pointer text-xs text-base-content/60">{{ $t('upscale_studio.advanced') }}</summary>
            <div class="flex flex-col gap-2 py-2">
              <div v-for="field in ADVANCED_FIELDS" :key="field.key" class="flex items-center justify-between gap-2" :title="$t(field.hint)">
                <span>{{ $t(field.label) }}</span>
                <input type="number" :min="field.min" :max="field.max" :step="field.step" class="input input-bordered input-sm w-24 text-right" v-model.number="(cfg as any)[field.key]" />
              </div>
              <div class="flex items-center justify-between gap-2">
                <span>{{ $t('upscale_studio.color_fix') }}</span>
                <select class="select select-bordered select-sm w-28" v-model="cfg.colorFix">
                  <option value="Wavelet">Wavelet</option>
                  <option value="AdaIn">AdaIn</option>
                  <option value="None">None</option>
                </select>
              </div>
              <div class="flex items-center justify-between gap-2" :title="$t('upscale_studio.tiled_hint')">
                <span>{{ $t('upscale_studio.tiled') }}</span>
                <select class="select select-bordered select-sm w-28" v-model="cfg.tiled">
                  <option value="auto">{{ $t('upscale_studio.tiled_auto') }}</option>
                  <option value="yes">{{ $t('upscale_studio.tiled_yes') }}</option>
                  <option value="no">{{ $t('upscale_studio.tiled_no') }}</option>
                </select>
              </div>
              <div class="flex flex-col gap-1" :title="$t('upscale_studio.caption_model_hint')">
                <span>{{ $t('upscale_studio.caption_model') }}</span>
                <input type="text" class="input input-bordered input-sm w-full" spellcheck="false" v-model.lazy="cfg.captionModel" placeholder="Qwen/Qwen2.5-VL-3B-Instruct" />
              </div>
              <label class="flex items-center gap-2 cursor-pointer">
                <input type="checkbox" class="checkbox checkbox-xs" v-model="cfg.captionSetsStyle" />
                <span>{{ $t('upscale_studio.caption_sets_style') }}</span>
              </label>
            </div>
          </details>
          </template>
          <!-- SeedVR2: no caption and no prompts; the settings of its program -->
          <template v-if="isSv">
            <div class="flex items-center justify-between gap-2" :title="$t('upscale_studio.sv_max_mp_hint')">
              <span>{{ $t('upscale_studio.sv_max_mp') }}</span>
              <input type="number" min="0.5" :max="SEEDVR2_HARD_MAX_MP" step="0.5" class="input input-bordered input-sm w-24 text-right" v-model.number="cfg.svMaxMp" />
            </div>
            <div class="text-[11px] text-base-content/35 leading-4 -mt-1">{{ $t('upscale_studio.sv_max_mp_hint') }}</div>
            <div v-for="group in SEEDVR2_GROUPS" :key="group">
              <details v-if="group !== 'quality'" class="rounded-box bg-base-100/20 px-2 py-1">
                <summary class="cursor-pointer text-xs text-base-content/60">{{ $t(`upscale_studio.sv_group_${group}`) }}</summary>
                <div class="flex flex-col gap-2 py-2">
                  <template v-for="field in svFieldsOf(group)" :key="field.key">
                    <div v-if="(!field.needs || cfg[field.needs]) && (!field.unless || !cfg[field.unless])" class="flex items-center justify-between gap-2" :title="$t(`upscale_studio.${field.hint}`)">
                      <span>{{ $t(`upscale_studio.${field.label}`) }}</span>
                      <input v-if="field.kind === 'number'" type="number" :min="field.min" :max="field.max" :step="field.step" class="input input-bordered input-sm w-24 text-right" v-model.number="cfg[field.key]" />
                      <select v-else-if="field.kind === 'select'" class="select select-bordered select-sm w-44" v-model="cfg[field.key]">
                        <option v-for="option in field.options" :key="option" :value="option">{{ option }}</option>
                      </select>
                      <input v-else type="checkbox" class="checkbox checkbox-sm" v-model="cfg[field.key]" />
                    </div>
                  </template>
                </div>
              </details>
              <div v-else class="flex flex-col gap-2">
                <div v-for="field in svFieldsOf(group)" :key="field.key" class="flex flex-col gap-0.5" :title="$t(`upscale_studio.${field.hint}`)">
                  <div class="flex items-center justify-between gap-2">
                    <span>{{ $t(`upscale_studio.${field.label}`) }}</span>
                    <input v-if="field.kind === 'number'" type="number" :min="field.min" :max="field.max" :step="field.step" class="input input-bordered input-sm w-24 text-right" v-model.number="cfg[field.key]" />
                    <select v-else-if="field.kind === 'select'" class="select select-bordered select-sm w-44" v-model="cfg[field.key]">
                      <option v-for="option in field.options" :key="option" :value="option">{{ option }}</option>
                    </select>
                  </div>
                  <div class="text-[11px] text-base-content/35 leading-4">{{ $t(`upscale_studio.${field.hint}`) }}</div>
                </div>
              </div>
            </div>
            <button class="btn btn-xs self-start" @click="resetSeedvr2">{{ $t('upscale_studio.sv_reset') }}</button>
          </template>
        </div>

        <!-- Run -->
        <div class="shrink-0 p-3 border-t border-base-content/5 flex flex-col gap-2 text-sm">
          <div v-if="job" class="flex flex-col gap-1">
            <div class="flex items-center justify-between text-xs text-base-content/60">
              <span>{{ phaseText }}</span>
              <span class="tabular-nums">{{ elapsedText }}</span>
            </div>
            <progress class="progress progress-primary w-full" :value="progress.total ? progress.step + 1 : undefined" :max="progress.total || undefined"></progress>
          </div>
          <div v-if="errorText" class="text-xs text-error whitespace-pre-line break-words max-h-32 overflow-y-auto select-text">{{ errorText }}</div>
          <div v-if="resultPath" class="text-xs text-base-content/60 flex flex-col gap-1">
            <span class="truncate select-text" :title="resultPath">{{ resultFileName }}</span>
            <div class="flex items-center gap-1">
              <button
                class="btn btn-xs flex-1"
                :disabled="addedResults.has(resultPath) || adding"
                :title="$t('upscale_studio.add_to_photo_hint')"
                @click="addResultToPhoto"
              >{{ addedResults.has(resultPath) ? $t('upscale_studio.added_to_photo') : $t('upscale_studio.add_to_photo') }}</button>
              <button class="btn btn-xs flex-1" @click="revealPath(resultPath)">{{ $t('upscale_studio.reveal') }}</button>
            </div>
          </div>
          <div class="flex gap-2">
            <button class="btn btn-sm flex-1" :disabled="!photoUrl || (!region && !shownPreview?.patches.length)" :title="$t('upscale_studio.preview_button_hint')" @click="runPreview">{{ $t('upscale_studio.preview') }}</button>
            <button v-if="!job" class="btn btn-sm btn-primary flex-1" :disabled="!photoUrl" @click="runFull">{{ $t('upscale_studio.upscale_full') }}</button>
            <button v-else class="btn btn-sm btn-warning flex-1" :disabled="stopping" @click="stopJob">{{ $t('upscale_studio.stop') }}</button>
          </div>
          <div class="text-[11px] text-base-content/35 truncate" :title="outDir">{{ $t('upscale_studio.output_to', { folder: outDir || '—' }) }}</div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, computed, watch, nextTick, onMounted, onUnmounted } from 'vue';
import { ask, open as openDialog } from '@tauri-apps/plugin-dialog';
import { useRouter } from 'vue-router';
import { useI18n } from 'vue-i18n';
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';
import { emit as tauriEmit, listen, type UnlistenFn } from '@tauri-apps/api/event';
import { config } from '@/common/config';
import { isWin, isLinux } from '@/common/utils';
import { revealPath } from '@/common/api';
import { useToast } from '@/common/toast';
import { SUPIR_DEFAULT_A_PROMPT, SUPIR_DEFAULT_N_PROMPT, SUPIR_VARIANT_DEFAULTS } from '@/common/upscaleStudio';
import { BUILTIN_PROMPT_STYLES, positiveOf, positiveForCaption } from '@/common/supirPrompts';
import { loadClipMerges, countClipTokens } from '@/common/clipTokens';
import {
  SEEDVR2_MODELS, SEEDVR2_FIELDS, SEEDVR2_GROUPS, SEEDVR2_KEYS, SEEDVR2_DEFAULTS, SEEDVR2_HARD_MAX_MP,
  seedvr2JobFields, seedvr2NameBase, type Engine, type SvField, type SvGroup,
} from '@/common/seedvr2Studio';
import TitleBar from '@/components/TitleBar.vue';

type Rect = { x: number; y: number; w: number; h: number };
// The settings of a run, in the names of config.upscaleStudio.
type StudioParams = {
  engine: Engine;
  variant: 'Q' | 'F'; scale: number; seed: number; steps: number; cfg: number; cfgStart: number; control: number;
  stage1: number; churn: number; noise: number; colorFix: string; tiled: string; maxMp: number; caption: string;
  aPrompt: string | null; nPrompt: string | null;
  // SeedVR2 (common/seedvr2Studio.ts): the model, its megapixel limit and the other settings (sv...)
  svModel: string; svMaxMp: number;
  [sv: string]: any;
};
type Job = { id: number; kind: 'preview' | 'full'; rect: Rect | null; out: string; params: StudioParams; group: number };
type QueuedPreview = { rect: Rect; params: StudioParams; group: number };
type Preset = { name: string; params: Partial<StudioParams> };

const PREVIEW_SIZES = [
  { value: 512, label: 'upscale_studio.size_small' },
  { value: 1024, label: 'upscale_studio.size_medium' },
  { value: 1536, label: 'upscale_studio.size_large' },
];
const NUMBER_FIELDS = [
  { key: 'control', label: 'upscale_studio.control', hint: 'upscale_studio.control_hint', min: 0, max: 2, step: 0.05 },
  { key: 'stage1', label: 'upscale_studio.stage1', hint: 'upscale_studio.stage1_hint', min: -1, max: 6, step: 0.5 },
  { key: 'cfg', label: 'upscale_studio.cfg', hint: 'upscale_studio.cfg_hint', min: 1, max: 15, step: 0.5 },
  { key: 'cfgStart', label: 'upscale_studio.cfg_start', hint: 'upscale_studio.cfg_start_hint', min: 0, max: 10, step: 0.5 },
  { key: 'steps', label: 'upscale_studio.steps', hint: 'upscale_studio.steps_hint', min: 5, max: 150, step: 1 },
];
const ADVANCED_FIELDS = [
  { key: 'churn', label: 'upscale_studio.churn', hint: 'upscale_studio.churn_hint', min: 0, max: 40, step: 1 },
  { key: 'noise', label: 'upscale_studio.noise', hint: 'upscale_studio.noise_hint', min: 1, max: 1.1, step: 0.001 },
  { key: 'maxMp', label: 'upscale_studio.max_mp', hint: 'upscale_studio.max_mp_hint', min: 1, max: 16.5, step: 0.5 },
];
const MAX_PREVIEWS = 9;
// Saved in a preset; seed and scale only when chosen, the caption never (it belongs to the photo).
const SUPIR_PRESET_KEYS = ['variant', 'steps', 'cfg', 'cfgStart', 'control', 'stage1', 'churn', 'noise', 'colorFix', 'tiled', 'maxMp', 'aPrompt', 'nPrompt'];
const PRESET_KEYS: string[] = ['engine', ...SUPIR_PRESET_KEYS, ...SEEDVR2_KEYS];
const SUPIR_LABELS: Record<string, string> = {
  variant: 'model', scale: 'scale', seed: 'seed', steps: 'steps', cfg: 's_cfg', cfgStart: 'cfg-start', control: 's_stage2',
  stage1: 's_stage1', churn: 's_churn', noise: 's_noise', colorFix: 'color fix', tiled: 'tiled', maxMp: 'Mpx', caption: 'caption',
  aPrompt: 'positive prompt', nPrompt: 'negative prompt',
};
const PARAM_LABELS: Record<string, string> = {
  engine: 'engine', ...SUPIR_LABELS, svModel: 'model', svMaxMp: 'Mpx',
  ...Object.fromEntries(SEEDVR2_FIELDS.map((field) => [field.key, field.job])),
};
// The settings that count for a result: the ones of its engine (the scale and the seed are shared).
function keysFor(params: StudioParams): string[] {
  return params.engine === 'seedvr2'
    ? ['engine', 'scale', 'seed', ...SEEDVR2_KEYS]
    : ['engine', ...Object.keys(SUPIR_LABELS)];
}
const TILED_FROM_MP = 4;
const HARD_MAX_MP = 16.5;

const router = useRouter();
const { t } = useI18n();
const toast = useToast();
const appWindow = getCurrentWebviewWindow();
const showDesktopTitleBar = isWin || isLinux;
const cfg = config.upscaleStudio as any;

// ---- the photo -------------------------------------------------------------------------------------------------
const filePath = ref('');
const photo = reactive({ input: '', width: 0, height: 0 });
const photoUrl = ref('');
const loadingPhoto = ref(false);
const photoError = ref('');
const fileName = computed(() => filePath.value.split(/[\\/]/).pop() || '');
const titleText = computed(() => fileName.value ? `Upscale studio – ${fileName.value}` : 'Upscale studio');
const outDir = computed(() => String(config.settings.upscaleStudioOutDir || '').trim());

async function loadPhoto(path: string) {
  if (job.value) await stopJob();
  clearPreviews();
  region.value = null;
  errorText.value = '';
  lastResult.value = '';
  filePath.value = path;
  photoError.value = '';
  if (photoUrl.value) URL.revokeObjectURL(photoUrl.value);
  photoUrl.value = '';
  if (!path) return;
  loadingPhoto.value = true;
  try {
    const prepared: any = await invoke('supir_prepare', { filePath: path });
    const bytes: ArrayBuffer = await invoke('supir_read_png', { path: prepared.input });
    photo.input = prepared.input;
    photo.width = prepared.width;
    photo.height = prepared.height;
    photoUrl.value = URL.createObjectURL(new Blob([bytes], { type: 'image/png' }));
    // opens at 1:1 of the result (one pixel of the enlarged photo = one pixel of the screen), centered
    requestAnimationFrame(() => { fitView(); resultOneToOne(); });
  } catch (error) {
    photoError.value = String(error);
  } finally {
    loadingPhoto.value = false;
  }
}

// ---- view: zoom and move ---------------------------------------------------------------------------------------
const stageRef = ref<HTMLElement | null>(null);
const view = reactive({ s: 1, x: 0, y: 0 });
const layerStyle = computed(() => ({
  width: `${photo.width}px`,
  height: `${photo.height}px`,
  transform: `translate(${view.x}px, ${view.y}px) scale(${view.s})`,
}));

function rectStyle(rect: Rect) {
  return { left: `${rect.x}px`, top: `${rect.y}px`, width: `${rect.w}px`, height: `${rect.h}px` };
}

function fitView() {
  const stage = stageRef.value;
  if (!stage || !photo.width) return;
  const box = stage.getBoundingClientRect();
  const s = Math.min(box.width / photo.width, box.height / photo.height) * 0.96;
  view.s = s;
  view.x = (box.width - photo.width * s) / 2;
  view.y = (box.height - photo.height * s) / 2;
}

function zoomAt(newScale: number, mx: number, my: number) {
  const s = Math.min(Math.max(newScale, 0.02), 40);
  view.x = mx - (mx - view.x) * (s / view.s);
  view.y = my - (my - view.y) * (s / view.s);
  view.s = s;
}

// The result 1:1: one pixel of the enlarged photo is one pixel of the screen (around the preview box, if any).
function resultOneToOne() {
  const stage = stageRef.value;
  if (!stage) return;
  const box = stage.getBoundingClientRect();
  const target = outSize.value.scale / (window.devicePixelRatio || 1);
  if (region.value) {
    const cx = region.value.x + region.value.w / 2;
    const cy = region.value.y + region.value.h / 2;
    view.s = target;
    view.x = box.width / 2 - cx * target;
    view.y = box.height / 2 - cy * target;
  } else {
    zoomAt(target, box.width / 2, box.height / 2);
  }
}

function onWheel(event: WheelEvent) {
  const box = stageRef.value?.getBoundingClientRect();
  if (!box) return;
  const factor = event.deltaY < 0 ? 1.15 : 1 / 1.15;
  zoomAt(view.s * factor, event.clientX - box.left, event.clientY - box.top);
}

const panning = ref(false);
let press: { id: number; button: number; x: number; y: number; vx: number; vy: number; moved: boolean } | null = null;

function onPointerDown(event: PointerEvent) {
  if (!photoUrl.value || (event.button !== 0 && event.button !== 1)) return;
  press = { id: event.pointerId, button: event.button, x: event.clientX, y: event.clientY, vx: view.x, vy: view.y, moved: false };
  (event.currentTarget as HTMLElement).setPointerCapture?.(event.pointerId);
}

function onPointerMove(event: PointerEvent) {
  if (!press) {
    // The box of the preview follows the cursor, so the covered area is seen before the click.
    const box = stageRef.value?.getBoundingClientRect();
    if (!box || !photo.width) return;
    const px = (event.clientX - box.left - view.x) / view.s;
    const py = (event.clientY - box.top - view.y) / view.s;
    hover.value = px >= 0 && py >= 0 && px <= photo.width && py <= photo.height ? rectAt(px, py) : null;
    ctrlHeld.value = event.ctrlKey;
    return;
  }
  if (event.pointerId !== press.id) return;
  const dx = event.clientX - press.x;
  const dy = event.clientY - press.y;
  if (!press.moved && Math.hypot(dx, dy) > 5) press.moved = true;
  if (press.moved) {
    panning.value = true;
    view.x = press.vx + dx;
    view.y = press.vy + dy;
  }
}

function onPointerUp(event: PointerEvent) {
  if (!press || event.pointerId !== press.id) return;
  const clicked = !press.moved && press.button === 0;
  press = null;
  panning.value = false;
  if (!clicked) return;
  const box = stageRef.value?.getBoundingClientRect();
  if (!box) return;
  const px = (event.clientX - box.left - view.x) / view.s;
  const py = (event.clientY - box.top - view.y) / view.s;
  if (px < 0 || py < 0 || px > photo.width || py > photo.height) return;
  // Ctrl+Shift: this place for all previews; Ctrl: this place for the shown preview (with its settings)
  if (event.ctrlKey && event.shiftKey && previews.value.length) {
    addPlaceToAll(px, py);
    return;
  }
  if (event.ctrlKey && shownPreview.value) {
    addPlaceToShown(px, py);
    return;
  }
  if (showingFull.value || shownIndex.value >= 0) {
    // a new preview of its own, from the original
    showFull.value = false;
    shownIndex.value = -1;
  }
  placeRegion(px, py);
  enqueue([{ rect: { ...region.value! }, params: snapshotParams(), group: ++groupCounter }]);
}

function onPointerCancel() {
  press = null;
  panning.value = false;
}

// ---- the preview box ---------------------------------------------------------------------------------------------
const region = ref<Rect | null>(null);
const hover = ref<Rect | null>(null);
const ctrlHeld = ref(false);               // Ctrl: the square follows the cursor also when a place is chosen
let regionCenter: { x: number; y: number } | null = null;
let groupCounter = 0;                      // ids of the compare entries

const isSv = computed(() => cfg.engine === 'seedvr2');

// The limit of megapixels of a result: SUPIR cannot decode more than 16.5 (its VAE), SeedVR2 tiles the VAE.
function limitMp(params: { engine?: string; maxMp?: any; svMaxMp?: any }) {
  if (params.engine === 'seedvr2') return Math.min(Math.max(0.5, Number(params.svMaxMp) || 26), SEEDVR2_HARD_MAX_MP);
  return Math.min(Math.max(1, Number(params.maxMp) || 16), HARD_MAX_MP);
}

// Scale of the result as the worker computes it: the limit of megapixels can lower it.
const outSize = computed(() => {
  const scale = Math.max(1, Number(cfg.scale) || 2);
  const maxMp = limitMp({ engine: cfg.engine, maxMp: cfg.maxMp, svMaxMp: cfg.svMaxMp });
  const pixels = photo.width * photo.height;
  let used = scale;
  if (pixels > 0 && pixels * scale * scale > maxMp * 1e6) used = Math.sqrt((maxMp * 1e6) / pixels);
  return { scale: used, reduced: used < scale - 1e-6, width: Math.round(photo.width * used), height: Math.round(photo.height * used) };
});

// Scale of a result with these settings (the megapixel limit can lower it).
function effectiveScale(scale: number, params: StudioParams) {
  const s = Math.max(1, Number(scale) || 2);
  const limit = limitMp(params);
  const pixels = photo.width * photo.height;
  return pixels > 0 && pixels * s * s > limit * 1e6 ? Math.sqrt((limit * 1e6) / pixels) : s;
}

// The square of the preview around a point of the photo (inside the photo); `scale`: of the settings it is made with.
function rectAt(cx: number, cy: number, scale = outSize.value.scale): Rect {
  const edge = Math.max(16, Math.round(Number(cfg.previewSize || 1024) / scale));
  const w = Math.min(edge, photo.width);
  const h = Math.min(edge, photo.height);
  const x = Math.round(Math.min(Math.max(cx - w / 2, 0), photo.width - w));
  const y = Math.round(Math.min(Math.max(cy - h / 2, 0), photo.height - h));
  return { x, y, w, h };
}

function placeRegion(cx: number, cy: number) {
  regionCenter = { x: cx, y: cy };
  region.value = rectAt(cx, cy);
}

function setPreviewSize(size: number) {
  cfg.previewSize = size;
}
// Another scale: the view follows it, so the result stays at the same size on screen (1:1 stays 1:1), around the
// middle of the view. A view showing the whole photo (fitted or smaller) is left as it is.
watch(() => outSize.value.scale, (scale, previous) => {
  const box = stageRef.value?.getBoundingClientRect();
  if (!box || !photo.width || !(previous > 0) || !(scale > 0) || Math.abs(scale - previous) < 1e-6) return;
  const fit = Math.min(box.width / photo.width, box.height / photo.height);
  if (view.s <= fit * 1.001) return;
  const dpr = window.devicePixelRatio || 1;
  const oneToOne = Math.abs(view.s - previous / dpr) / (previous / dpr) < 0.03;
  zoomAt(oneToOne ? scale / dpr : view.s * (scale / previous), box.width / 2, box.height / 2);
});
watch(() => [cfg.previewSize, outSize.value.scale], () => {
  if (regionCenter && !job.value) placeRegion(regionCenter.x, regionCenter.y);
});

// ---- previews on the photo ----------------------------------------------------------------------------------------
// An entry to compare: a preview of a place (rect + url) and/or the whole photo made with the same settings (full).
// An entry to compare: previews of places (patches) made with the same settings and/or the whole photo (full).
type FullResult = { url: string; path: string };
type Patch = { rect: Rect; url: string };
type CompareEntry = { id: number; patches: Patch[]; params: StudioParams; full?: FullResult };
const previews = ref<CompareEntry[]>([]);
const comparing = ref(false);              // Space held: the original
const shownIndex = ref(-1);                // the entry shown; -1 = the original
const showFull = ref(false);               // the entry is shown as the whole result (not its preview)
const shownPreview = computed(() => (shownIndex.value >= 0 ? previews.value[shownIndex.value] ?? null : null));
const showingFull = computed(() => !comparing.value && !!shownPreview.value?.full && (showFull.value || !shownPreview.value.patches.length));
const shownLabel = computed(() => {
  const entry = shownPreview.value;
  if (!entry || comparing.value) return t('upscale_studio.original');
  const n = shownIndex.value + 1;
  if (showingFull.value) return entry.patches.length ? t('upscale_studio.result_of_preview', { n }) : t('upscale_studio.result_n', { n });
  return t('upscale_studio.preview_n', { n });
});

const releaseEntry = (entry: CompareEntry) => {
  for (const patch of entry.patches) URL.revokeObjectURL(patch.url);
  if (entry.full) URL.revokeObjectURL(entry.full.url);
};

// Shows an entry (its whole result first, when there is one); the same one again switches to its preview and back.
function showPreview(index: number) {
  if (index >= previews.value.length) return;
  const item = index >= 0 ? previews.value[index] : null;
  if (item && index === shownIndex.value && item.full && item.patches.length) {
    showFull.value = !showFull.value;
    return;
  }
  shownIndex.value = index;
  showFull.value = !!item?.full;           // the whole result first; the same button again shows the preview
  const last = item?.patches[item.patches.length - 1];
  if (last && !job.value) {
    region.value = { ...last.rect };
    regionCenter = { x: last.rect.x + last.rect.w / 2, y: last.rect.y + last.rect.h / 2 };
  }
}

function addPreview(item: CompareEntry) {
  const list = [...previews.value, item];
  while (list.length > MAX_PREVIEWS) {
    const dropped = list.shift();
    if (dropped) releaseEntry(dropped);
  }
  previews.value = list;
  shownIndex.value = list.length - 1;
  showFull.value = !item.patches.length;
}

// A finished preview: one more place of its entry, or a new entry.
function addPatch(group: number, params: StudioParams, patch: Patch) {
  const at = previews.value.findIndex((entry) => entry.id === group);
  if (at < 0) {
    addPreview({ id: group, patches: [patch], params });
    return;
  }
  previews.value = previews.value.map((entry, i) => (i === at ? { ...entry, patches: [...entry.patches, patch] } : entry));
  if (shownIndex.value === at) showFull.value = false;
}

// Ctrl+click: the place for the shown entry, with its own settings.
function addPlaceToShown(px: number, py: number) {
  const entry = shownPreview.value;
  if (!entry) return;
  const rect = rectAt(px, py, effectiveScale(entry.params.scale, entry.params));
  showFull.value = false;
  region.value = rect;
  regionCenter = { x: px, y: py };
  enqueue([{ rect, params: entry.params, group: entry.id }]);
}

// Ctrl+Shift+click: the place for every entry, one after another.
function addPlaceToAll(px: number, py: number) {
  const order = [...previews.value.keys()];
  if (shownIndex.value >= 0) order.unshift(...order.splice(shownIndex.value, 1));   // the shown one first
  const items = order.map((i) => {
    const entry = previews.value[i];
    return { rect: rectAt(px, py, effectiveScale(entry.params.scale, entry.params)), params: entry.params, group: entry.id };
  });
  if (shownIndex.value < 0) showPreview(0);
  showFull.value = false;
  region.value = items[0]?.rect ?? rectAt(px, py);
  regionCenter = { x: px, y: py };
  enqueue(items);
}

function sameParams(a: StudioParams, b: StudioParams) {
  return keysFor(a).every((key) => sameValue(a[key], b[key]));
}

// A whole-photo result joins the preview made with the same settings (the shown one first), else gets its own entry.
function addFullResult(id: number, params: StudioParams, full: FullResult) {
  const list = previews.value;
  const shown = shownIndex.value >= 0 && list[shownIndex.value] && sameParams(list[shownIndex.value].params, params) ? shownIndex.value : -1;
  const match = shown >= 0 ? shown : list.findIndex((entry) => sameParams(entry.params, params));
  if (match >= 0) {
    const entry = list[match];
    if (entry.full) URL.revokeObjectURL(entry.full.url);
    previews.value = list.map((item, i) => (i === match ? { ...item, full } : item));
    shownIndex.value = match;
    showFull.value = true;
  } else {
    addPreview({ id: ++groupCounter, patches: [], params, full });
  }
}

const describe = (key: string, value: any) => {
  if (key === 'engine') return value === 'seedvr2' ? 'SeedVR2' : 'SUPIR';
  if (key === 'svModel') return String(value);
  if (key === 'aPrompt' || key === 'nPrompt') return `${PARAM_LABELS[key]} ${value === null ? 'default' : 'custom'}`;
  if (key === 'caption') return value ? `${PARAM_LABELS[key]} "${String(value).slice(0, 40)}"` : `${PARAM_LABELS[key]} none`;
  if (key === 'variant') return `SUPIR-v0${value}`;
  if (key === 'scale') return `${fmt(Number(value))}×`;
  return `${PARAM_LABELS[key]} ${typeof value === 'number' ? fmt(value) : value}`;
};

function sameValue(a: any, b: any) {
  return typeof a === 'number' && typeof b === 'number' ? Math.abs(a - b) < 1e-6 : a === b;
}

// Tooltip: the first preview with its main settings, the others with what differs from the one before.
function previewTitle(index: number) {
  const item = previews.value[index];
  if (!item) return '';
  const hint = t('upscale_studio.preview_use_hint') + (item.full && item.patches.length ? `\n${t('upscale_studio.preview_full_hint')}` : '');
  if (index === 0) {
    const main = item.params.engine === 'seedvr2'
      ? ['svModel', 'scale', 'seed', 'svColor', 'svSwap']
      : ['variant', 'scale', 'control', 'cfgStart', 'cfg', 'stage1', 'steps', 'seed'];
    return `${main.map((key) => describe(key, item.params[key])).join(', ')}\n${hint}`;
  }
  const before = previews.value[index - 1].params;
  const changed = before.engine !== item.params.engine
    ? ['engine', ...(item.params.engine === 'seedvr2' ? ['svModel', 'scale', 'seed'] : ['variant', 'scale', 'seed'])]
    : keysFor(item.params).filter((key) => !sameValue(item.params[key], before[key]));
  const text = changed.length
    ? t('upscale_studio.preview_diff', { n: index, changes: changed.map((key) => describe(key, item.params[key])).join(', ') })
    : t('upscale_studio.preview_same', { n: index });
  return `${text}\n${hint}`;
}

// The settings of a preview back into the panel (to run the whole photo with them).
async function usePreviewParams(index: number) {
  const item = previews.value[index];
  if (!item) return;
  await applyParams(item.params);
  cfg.preset = '';
  showPreview(index);
  toast.success(t('upscale_studio.preview_params_used', { n: index + 1 }));
}

const removeAsk = ref<{ index: number; x: number; y: number } | null>(null);
const removeAskRef = ref<HTMLElement | null>(null);

function askRemovePreview(index: number, event: MouseEvent) {
  removeAsk.value = { index, x: event.clientX, y: event.clientY };
}

function confirmRemovePreview() {
  const ask = removeAsk.value;
  removeAsk.value = null;
  if (ask) removePreview(ask.index);
}

// A press anywhere else than on the confirmation button keeps the preview.
function onWindowPointerDown(event: PointerEvent) {
  if (removeAsk.value && !removeAskRef.value?.contains(event.target as Node)) removeAsk.value = null;
}

function removePreview(index: number) {
  const item = previews.value[index];
  if (!item) return;
  releaseEntry(item);
  previews.value = previews.value.filter((_, i) => i !== index);
  if (shownIndex.value === index) showPreview(Math.min(index, previews.value.length - 1));
  else if (shownIndex.value > index) shownIndex.value -= 1;
}

// Clear: the previews stay to compare, but the photo shows the original without a square, so the next click starts a
// new preview (the view is not moved).
function clearSelection() {
  shownIndex.value = -1;
  showFull.value = false;
  region.value = null;
  regionCenter = null;
}

function clearPreviews() {
  for (const item of previews.value) releaseEntry(item);
  previews.value = [];
  shownIndex.value = -1;
  showFull.value = false;
  if (!job.value) {
    region.value = null;
    regionCenter = null;
  }
}

// ---- parameters ------------------------------------------------------------------------------------------------------
const aPrompt = computed({
  get: () => (cfg.aPrompt ?? SUPIR_DEFAULT_A_PROMPT) as string,
  set: (value: string) => { cfg.aPrompt = value.trim() === SUPIR_DEFAULT_A_PROMPT ? null : value; },
});
const nPrompt = computed({
  get: () => (cfg.nPrompt ?? SUPIR_DEFAULT_N_PROMPT) as string,
  set: (value: string) => { cfg.nPrompt = value.trim() === SUPIR_DEFAULT_N_PROMPT ? null : value; },
});

// ---- prompt pairs --------------------------------------------------------------------------------------------------
type OwnPromptStyle = { name: string; aPrompt: string; nPrompt: string };
const customPromptStyles = computed<OwnPromptStyle[]>(() => (Array.isArray(cfg.promptStyles) ? cfg.promptStyles : []));
const promptSave = reactive({ open: false, name: '' });
const promptSaveInput = ref<HTMLInputElement | null>(null);

// The pair the prompts match now ('' = edited by hand).
const currentPromptStyleId = computed(() => {
  const a = aPrompt.value.trim();
  const n = nPrompt.value.trim();
  const builtin = BUILTIN_PROMPT_STYLES.find((style) => (style.aPrompt === a || style.aPromptShort === a) && style.nPrompt === n);
  if (builtin) return builtin.id;
  const own = customPromptStyles.value.find((style) => style.aPrompt.trim() === a && style.nPrompt.trim() === n);
  return own ? `custom:${own.name}` : '';
});

function applyPromptStyle(id: string) {
  const own = id.startsWith('custom:') ? customPromptStyles.value.find((style) => `custom:${style.name}` === id) : null;
  const style = own ?? BUILTIN_PROMPT_STYLES.find((item) => item.id === id);
  if (!style) return;
  aPrompt.value = positiveOf(style, hasCaption.value);
  nPrompt.value = style.nPrompt;
}

// A photo with a caption gets the short form of a built-in positive prompt (both fit in the 75 tokens), one without a
// caption the long form. Only when the caption is typed or described: loaded settings stay exactly as they were.
const hasCaption = computed(() => String(cfg.caption || '').trim() !== '');
const defaultPositive = computed(() => positiveOf(BUILTIN_PROMPT_STYLES[0], hasCaption.value));
function syncPromptToCaption() {
  const other = positiveForCaption(aPrompt.value, hasCaption.value);
  if (other !== null) aPrompt.value = other;
}

function openPromptSave() {
  promptSave.open = true;
  promptSave.name = currentPromptStyleId.value.startsWith('custom:') ? currentPromptStyleId.value.slice(7) : '';
  void nextTick(() => promptSaveInput.value?.select());
}

function confirmPromptSave() {
  const name = promptSave.name.trim();
  if (!name) return;
  const entry: OwnPromptStyle = { name, aPrompt: aPrompt.value, nPrompt: nPrompt.value };
  const exists = customPromptStyles.value.some((style) => style.name === name);
  cfg.promptStyles = exists
    ? customPromptStyles.value.map((style) => (style.name === name ? entry : style))
    : [...customPromptStyles.value, entry];
  promptSave.open = false;
}

async function deletePromptStyle() {
  const id = currentPromptStyleId.value;
  if (!id.startsWith('custom:')) return;
  const name = id.slice(7);
  const confirmed = await ask(t('upscale_studio.prompt_style_delete_confirm', { name }), { kind: 'warning' });
  if (confirmed) cfg.promptStyles = customPromptStyles.value.filter((style) => style.name !== name);
}

// ---- describing the photo (caption by a vision-language model in the worker) --------------------------------------
const CLIP_TOKENS = 75;                     // SDXL reads 77 tokens of a prompt, 2 of them are start and end
const captionJob = ref(0);
const captionPhase = ref('');
const captionPhaseText = computed(() => t(`upscale_studio.phase_${captionPhase.value || 'starting'}`));
// The kind of picture from the describer -> the prompts for it.
const STYLE_FOR: Record<string, string> = { painting: 'fantasy', render: 'render', anime: 'anime' };
const STYLE_FOR_PHOTO: Record<string, string> = {
  portrait: 'portrait', person: 'figure', landscape: 'landscape', city: 'architecture', animal: 'animal', other: 'default',
};

async function describePhoto() {
  if (!photo.input || captionJob.value) return;
  errorText.value = '';
  captionPhase.value = '';
  try {
    captionJob.value = Number(await invoke('supir_caption', {
      supirDir: String(config.settings.upscaleSupirDir || ''),
      upscalerArgs: String(config.settings.upscalerArgs || ''),
      input: photo.input,
      model: String(cfg.captionModel || ''),
    }));
  } catch (error) {
    errorText.value = String(error);
    captionJob.value = 0;
  }
}

function onCaption(payload: any) {
  captionJob.value = 0;
  const text = String(payload.caption || '').trim();
  if (text) cfg.caption = text;
  const kind = String(payload.type || '');
  const style = kind === 'photo' ? STYLE_FOR_PHOTO[String(payload.subject || '')] : STYLE_FOR[kind];
  if (cfg.captionSetsStyle !== false && style) applyPromptStyle(style);
  else syncPromptToCaption();
  const styleName = style ? t(BUILTIN_PROMPT_STYLES.find((item) => item.id === style)?.label || '') : '';
  toast.success(t('upscale_studio.described', { seconds: Math.round(Number(payload.seconds) || 0) }) + (styleName && cfg.captionSetsStyle !== false ? ` · ${styleName}` : ''));
}

// The tokens of the caption and the positive prompt as the worker joins them (caption_text in supir_studio.py), counted
// by the CLIP tokenizer once its merges are loaded from the SUPIR folder, and the part the text encoders cut off.
const clipLoaded = ref(false);
const positiveText = computed(() => {
  let caption = String(cfg.caption || '').split(/\s+/).filter(Boolean).join(' ');
  if (caption && !'.,;:!?'.includes(caption.slice(-1))) caption += '.';
  return caption ? `${caption} ${aPrompt.value}` : aPrompt.value;
});
const positiveCount = computed(() => {
  void clipLoaded.value;
  return countClipTokens(positiveText.value, CLIP_TOKENS);
});
const positiveCut = computed(() => (positiveCount.value.cutAt >= 0 ? positiveText.value.slice(positiveCount.value.cutAt).trim() : ''));

async function loadClipTokenizer() {
  try {
    const merges: string = await invoke('supir_clip_merges', {
      supirDir: String(config.settings.upscaleSupirDir || ''),
      upscalerArgs: String(config.settings.upscalerArgs || ''),
    });
    clipLoaded.value = loadClipMerges(merges);
  } catch {
    clipLoaded.value = false;                 // the count stays an estimate
  }
}

// SeedVR2: the settings of a group, and all of them back to the defaults (the scale and the seed stay).
const svFieldsOf = (group: SvGroup): SvField[] => SEEDVR2_FIELDS.filter((field) => field.group === group);
function resetSeedvr2() {
  for (const key of SEEDVR2_KEYS) cfg[key] = SEEDVR2_DEFAULTS[key];
}

function resetGuidance() {
  const defaults = SUPIR_VARIANT_DEFAULTS[cfg.variant === 'F' ? 'F' : 'Q'];
  cfg.cfg = defaults.cfg;
  cfg.cfgStart = defaults.cfgStart;
  cfg.control = 1;
  cfg.stage1 = -1;
  cfg.steps = 50;
}

// Another variant: its own CFG defaults, unless they were changed by hand.
let applyingParams = false;
watch(() => cfg.variant, (variant, previous) => {
  if (applyingParams) return;
  const old = SUPIR_VARIANT_DEFAULTS[previous === 'F' ? 'F' : 'Q'];
  const next = SUPIR_VARIANT_DEFAULTS[variant === 'F' ? 'F' : 'Q'];
  if (Number(cfg.cfg) === old.cfg) cfg.cfg = next.cfg;
  if (Number(cfg.cfgStart) === old.cfgStart) cfg.cfgStart = next.cfgStart;
});

// The other windows keep a current copy, so their later writes keep these settings.
watch(() => config.upscaleStudio, (value) => {
  void tauriEmit('upscale-studio-config-changed', JSON.parse(JSON.stringify(value)));
}, { deep: true });

const num = (value: any, fallback: number, min: number, max: number) => {
  const n = Number(value);
  return Number.isFinite(n) ? Math.min(Math.max(n, min), max) : fallback;
};
const fmt = (value: number) => String(Math.round(value * 1000) / 1000);

function jobParams() {
  const variant = cfg.variant === 'F' ? 'F' : 'Q';
  const defaults = SUPIR_VARIANT_DEFAULTS[variant];
  return {
    photo: photo.input,
    variant,
    scale: num(cfg.scale, 2, 1, 8),
    seed: Math.round(num(cfg.seed, 1234, 0, 2147483647)),
    steps: Math.round(num(cfg.steps, 50, 1, 500)),
    cfg: num(cfg.cfg, defaults.cfg, 0, 30),
    cfg_start: num(cfg.cfgStart, defaults.cfgStart, 0, 30),
    control: num(cfg.control, 1, 0, 3),
    stage1: num(cfg.stage1, -1, -1, 20),
    churn: num(cfg.churn, 5, 0, 100),
    noise: num(cfg.noise, 1.003, 0.5, 2),
    color_fix: ['Wavelet', 'AdaIn', 'None'].includes(cfg.colorFix) ? cfg.colorFix : 'Wavelet',
    tiled: ['auto', 'yes', 'no'].includes(cfg.tiled) ? cfg.tiled : 'auto',
    max_mp: num(cfg.maxMp, 16, 0.5, HARD_MAX_MP),
    min_size: 1024,
    caption: String(cfg.caption || '').trim(),
    a_prompt: aPrompt.value,
    n_prompt: nPrompt.value,
  };
}

// The job of the worker for these settings.
function jobFromParams(p: StudioParams) {
  if (p.engine === 'seedvr2') {
    return { engine: 'seedvr2', photo: photo.input, scale: p.scale, seed: p.seed, ...seedvr2JobFields(p) } as any;
  }
  return {
    photo: photo.input, variant: p.variant, scale: p.scale, seed: p.seed, steps: p.steps, cfg: p.cfg, cfg_start: p.cfgStart,
    control: p.control, stage1: p.stage1, churn: p.churn, noise: p.noise, color_fix: p.colorFix, tiled: p.tiled,
    max_mp: p.maxMp, min_size: 1024, caption: p.caption,
    a_prompt: p.aPrompt ?? SUPIR_DEFAULT_A_PROMPT, n_prompt: p.nPrompt ?? SUPIR_DEFAULT_N_PROMPT,
  };
}

function snapshotParams(): StudioParams {
  const p = jobParams();
  const sv = Object.fromEntries(SEEDVR2_KEYS.map((key) => [key, cfg[key] ?? SEEDVR2_DEFAULTS[key]]));
  return {
    engine: cfg.engine === 'seedvr2' ? 'seedvr2' : 'supir',
    variant: p.variant as 'Q' | 'F', scale: num(cfg.scale, 2, 1, 8), seed: p.seed, steps: p.steps, cfg: p.cfg, cfgStart: p.cfg_start,
    control: p.control, stage1: p.stage1, churn: p.churn, noise: p.noise, colorFix: p.color_fix, tiled: p.tiled, maxMp: p.max_mp,
    caption: p.caption, aPrompt: cfg.aPrompt ?? null, nPrompt: cfg.nPrompt ?? null,
    ...sv,
  } as StudioParams;
}

async function applyParams(params: Partial<StudioParams>) {
  applyingParams = true;
  for (const [key, value] of Object.entries(params)) {
    if (value !== undefined && key in PARAM_LABELS) (cfg as any)[key] = value;
  }
  await nextTick();
  applyingParams = false;
}

// ---- presets -----------------------------------------------------------------------------------------------------
const presets = computed<Preset[]>(() => (Array.isArray(cfg.presets) ? cfg.presets : []));
const currentPreset = computed(() => presets.value.find((preset) => preset.name === cfg.preset) ?? null);
const saveAs = reactive({ open: false, name: '', seed: false, scale: false });
const saveAsInput = ref<HTMLInputElement | null>(null);

function presetValues(withSeed: boolean, withScale: boolean): Partial<StudioParams> {
  const current = snapshotParams();
  const values: any = {};
  for (const key of PRESET_KEYS) values[key] = current[key];
  if (withSeed) values.seed = current.seed;
  if (withScale) values.scale = current.scale;
  return values;
}

const presetModified = computed(() => {
  const preset = currentPreset.value;
  if (!preset) return false;
  const current = snapshotParams() as any;
  return Object.entries(preset.params).some(([key, value]) => !sameValue(current[key], value));
});

async function loadPreset(name: string) {
  cfg.preset = name;
  const preset = presets.value.find((item) => item.name === name);
  if (preset) await applyParams({ engine: 'supir', ...preset.params });   // presets from before SeedVR2 are SUPIR ones
}

function savePreset() {
  const preset = currentPreset.value;
  if (!preset) return;
  const params = presetValues('seed' in preset.params, 'scale' in preset.params);
  cfg.presets = presets.value.map((item) => (item.name === preset.name ? { name: item.name, params } : item));
}

function openSaveAs() {
  const preset = currentPreset.value;
  saveAs.open = true;
  saveAs.name = preset?.name ?? '';
  saveAs.seed = !!preset && 'seed' in preset.params;
  saveAs.scale = !!preset && 'scale' in preset.params;
  void nextTick(() => saveAsInput.value?.select());
}

function confirmSaveAs() {
  const name = saveAs.name.trim();
  if (!name) return;
  const entry: Preset = { name, params: presetValues(saveAs.seed, saveAs.scale) };
  const others = presets.value.filter((item) => item.name !== name);
  const at = presets.value.findIndex((item) => item.name === name);
  cfg.presets = at >= 0 ? presets.value.map((item) => (item.name === name ? entry : item)) : [...others, entry];
  cfg.preset = name;
  saveAs.open = false;
}

async function deletePreset() {
  const preset = currentPreset.value;
  if (!preset) return;
  const confirmed = await ask(t('upscale_studio.preset_delete_confirm', { name: preset.name }), { kind: 'warning' });
  if (!confirmed) return;
  cfg.presets = presets.value.filter((item) => item.name !== preset.name);
  cfg.preset = '';
}

// The settings of an earlier result from its .txt (written next to every whole-photo result).
async function loadFromTxt() {
  const selected = await openDialog({
    multiple: false,
    directory: false,
    defaultPath: outDir.value || undefined,
    filters: [{ name: 'Upscale studio', extensions: ['txt'] }],
  });
  if (typeof selected !== 'string' || !selected) return;
  try {
    const text: string = await invoke('supir_read_text', { path: selected });
    const params = parseInfo(text);
    if (!Object.keys(params).length) {
      errorText.value = t('upscale_studio.load_txt_nothing');
      return;
    }
    await applyParams(params);
    cfg.preset = '';
    toast.success(t('upscale_studio.load_txt_done'));
  } catch (error) {
    errorText.value = String(error);
  }
}

function parseInfo(text: string): Partial<StudioParams> {
  const params: Partial<StudioParams> = {};
  const svFields = new Map(SEEDVR2_FIELDS.map((field) => [`sv_${field.job}`, field]));
  const numbers: Record<string, string> = {
    seed: 'seed', steps: 'steps', s_cfg: 'cfg', spt_linear_cfg: 'cfgStart', s_stage2: 'control', s_stage1: 'stage1',
    s_churn: 'churn', s_noise: 'noise', max_mp: 'maxMp',
  };
  for (const line of text.split(/\r?\n/)) {
    const at = line.indexOf(':');
    if (at <= 0) continue;
    const key = line.slice(0, at).trim().toLowerCase();
    const value = line.slice(at + 1).trim();
    if (key === 'engine' && (value === 'seedvr2' || value === 'supir')) {
      params.engine = value;
    } else if (key === 'sv_model' && SEEDVR2_MODELS.some((m) => m.id === value)) {
      params.svModel = value;
    } else if (key === 'sv_max_mp' && Number.isFinite(Number(value))) {
      params.svMaxMp = Number(value);
    } else if (svFields.has(key)) {
      const field = svFields.get(key) as SvField;
      if (field.kind === 'bool') params[field.key] = value === 'true';
      else if (field.kind === 'select') { if (field.options?.includes(value)) params[field.key] = value; }
      else if (Number.isFinite(Number(value))) params[field.key] = Number(value);
    } else if (key in numbers) {
      const n = Number(value);
      if (Number.isFinite(n)) (params as any)[numbers[key]] = n;
    } else if (key === 'variant') {
      const match = /v0([QF])/i.exec(value);
      if (match) params.variant = match[1].toUpperCase() as 'Q' | 'F';
    } else if (key === 'size') {
      const match = /scale\s+([\d.]+)/.exec(value);
      if (match) params.scale = Number(match[1]);
    } else if (key === 'color_fix' && ['Wavelet', 'AdaIn', 'None'].includes(value)) {
      params.colorFix = value;
    } else if (key === 'tiled' && ['auto', 'yes', 'no'].includes(value)) {
      params.tiled = value;
    } else if (key === 'caption') {
      params.caption = value;
    } else if (key === 'positive prompt') {
      params.aPrompt = value === SUPIR_DEFAULT_A_PROMPT ? null : value;
    } else if (key === 'negative prompt') {
      params.nPrompt = value === SUPIR_DEFAULT_N_PROMPT ? null : value;
    }
  }
  return params;
}

// <photo>_SUPIR-v0Q#1234@3_s0.85_c1.5 (+ _g<cfg> when not the default, _r<stage1>, _k<steps>, _cap with a caption)
function resultName(params: ReturnType<typeof jobParams>) {
  const stem = fileName.value.replace(/\.[^.]+$/, '') || 'photo';
  const defaults = SUPIR_VARIANT_DEFAULTS[params.variant as 'Q' | 'F'];
  let name = `${stem}_SUPIR-v0${params.variant}#${params.seed}@${fmt(outSize.value.scale)}_s${fmt(params.control)}_c${fmt(params.cfg_start)}`;
  if (params.cfg !== defaults.cfg) name += `_g${fmt(params.cfg)}`;
  if (params.stage1 >= 0) name += `_r${fmt(params.stage1)}`;
  if (params.steps !== 50) name += `_k${params.steps}`;
  if (params.caption) name += '_cap';
  return name;
}

// <photo>_seedvr2-7b-fp8#42~16g3@2: the grammar of the model names of Lap (the swap ~, the grain g)
function seedvr2ResultName(snapshot: StudioParams) {
  const stem = fileName.value.replace(/\.[^.]+$/, '') || 'photo';
  return `${stem}_${seedvr2NameBase(snapshot, snapshot.seed)}@${fmt(effectiveScale(snapshot.scale, snapshot))}`;
}

function seedvr2Info(snapshot: StudioParams) {
  const scale = effectiveScale(snapshot.scale, snapshot);
  const lines = [
    `photo: ${filePath.value}`,
    `size: ${photo.width}x${photo.height} -> ${Math.round(photo.width * scale)}x${Math.round(photo.height * scale)} (scale ${fmt(scale)})`,
    'engine: seedvr2',
    `sv_model: ${snapshot.svModel}`, `seed: ${snapshot.seed}`, `sv_max_mp: ${snapshot.svMaxMp}`,
    ...SEEDVR2_FIELDS.map((field) => `sv_${field.job}: ${snapshot[field.key]}`),
    `made: ${new Date().toLocaleString()}`,
  ];
  return lines.join('\n') + '\n';
}

const oneLine = (text: string) => String(text || '').replace(/\s*\r?\n\s*/g, ' ').trim();

function resultInfo(params: ReturnType<typeof jobParams>) {
  const lines = [
    `photo: ${filePath.value}`,
    `size: ${photo.width}x${photo.height} -> ${outSize.value.width}x${outSize.value.height} (scale ${fmt(outSize.value.scale)})`,
    `variant: SUPIR-v0${params.variant}`,
    `seed: ${params.seed}`, `steps: ${params.steps}`, `s_cfg: ${params.cfg}`, `spt_linear_CFG: ${params.cfg_start}`,
    `s_stage2: ${params.control}`, `s_stage1: ${params.stage1}`, `s_churn: ${params.churn}`, `s_noise: ${params.noise}`,
    `color_fix: ${params.color_fix}`, `tiled: ${params.tiled}`, `max_mp: ${params.max_mp}`,
    `caption: ${oneLine(params.caption)}`, `positive prompt: ${oneLine(params.a_prompt)}`, `negative prompt: ${oneLine(params.n_prompt)}`,
    `made: ${new Date().toLocaleString()}`,
  ];
  return lines.join('\n') + '\n';
}

// ---- jobs ------------------------------------------------------------------------------------------------------------
const job = ref<Job | null>(null);
const busyPreview = computed(() => job.value?.kind === 'preview');
const stopping = ref(false);
const phase = ref('');
const progress = reactive({ step: 0, total: 0 });
const errorText = ref('');
const lastResult = ref('');
const lastResultName = computed(() => lastResult.value.split(/[\\/]/).pop() || '');
// The result the buttons work with: the whole result shown, else the last one made.
const resultPath = computed(() => (showingFull.value && shownPreview.value?.full ? shownPreview.value.full.path : lastResult.value));
const resultFileName = computed(() => resultPath.value.split(/[\\/]/).pop() || '');
const addedResults = reactive(new Set<string>());
const adding = ref(false);

// The result becomes an upscaled version of the photo in Lap (JPEG q97 next to the photo, like "Add custom result").
async function addResultToPhoto() {
  const source = resultPath.value;
  const photoPath = filePath.value;
  if (!source || !photoPath || adding.value) return;
  adding.value = true;
  try {
    const results = await invoke<{ label: string; ok: boolean; error: string }[]>('upscale_add_custom', { filePath: photoPath, sources: [source] });
    const result = results[0];
    if (result?.ok) {
      addedResults.add(source);
      toast.success(t('upscale_studio.added_to_photo_done', { name: result.label }));
      void tauriEmit('upscale-level-changed', { path: photoPath, level: 2 });
      void tauriEmit('upscale-custom-added', { filePath: photoPath, label: result.label });
    } else {
      errorText.value = t('image_viewer.upscale_custom_failed', { name: result?.label || resultFileName.value, reason: result?.error || '' });
    }
  } catch (error) {
    errorText.value = String(error);
  } finally {
    adding.value = false;
  }
}
const startedAt = ref(0);
const now = ref(Date.now());
let clock: ReturnType<typeof setInterval> | null = null;

const elapsedText = computed(() => {
  if (!startedAt.value) return '';
  const seconds = Math.max(0, Math.round((now.value - startedAt.value) / 1000));
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
});
const swapBlocks = ref(0);   // BlockSwap blocks the worker chose (Auto) for the running SeedVR2 job
const phaseText = computed(() => {
  if (stopping.value) return t('upscale_studio.phase_stopping');
  const waiting = (swapBlocks.value > 0 ? ` · ${t('upscale_studio.swap_note', { blocks: swapBlocks.value })}` : '')
    + (queue.value.length ? ` · ${t('upscale_studio.queued', { n: queue.value.length })}` : '');
  if (progress.total && ['sampling', 'encoding', 'decoding'].includes(phase.value)) {
    return t(`upscale_studio.phase_${phase.value}_n`, { step: progress.step + 1, total: progress.total }) + waiting;
  }
  const sv = job.value?.params.engine === 'seedvr2' && ['', 'loading'].includes(phase.value) ? '_sv' : '';
  return (phase.value ? t(`upscale_studio.phase_${phase.value}${sv}`) : t(`upscale_studio.phase_starting${sv}`)) + waiting;
});

// Previews wait in a queue (several places, all previews); one job runs at a time.
const queue = ref<QueuedPreview[]>([]);

function enqueue(items: QueuedPreview[]) {
  queue.value = [...queue.value, ...items];
  startNext();
}

function startNext() {
  if (job.value || !queue.value.length) return;
  const [next, ...rest] = queue.value;
  queue.value = rest;
  void startJob('preview', next.rect, next.params, next.group);
}

async function startJob(kind: 'preview' | 'full', rect: Rect | null, snapshot: StudioParams = snapshotParams(), group = 0) {
  if (job.value || !photo.input) return;
  const params = jobFromParams(snapshot);
  errorText.value = '';
  phase.value = '';
  progress.step = 0;
  progress.total = 0;
  stopping.value = false;
  try {
    const sv = snapshot.engine === 'seedvr2';
    const started: any = await invoke('supir_run', {
      supirDir: String(config.settings.upscaleSupirDir || ''),
      upscalerArgs: String(config.settings.upscalerArgs || ''),
      outDir: outDir.value,
      outName: sv ? seedvr2ResultName(snapshot) : resultName(params),
      job: { ...params, crop: rect ? [rect.x, rect.y, rect.w, rect.h] : null, info: kind === 'full' ? (sv ? seedvr2Info(snapshot) : resultInfo(params)) : undefined },
      engine: sv ? 'seedvr2' : 'supir',
      upscalerProgram: String(config.settings.upscalerProgram || ''),
      gpu: String(config.settings.upscalerGpu || ''),
    });
    job.value = { id: Number(started.id), kind, rect, out: String(started.out), params: snapshot, group };
    startedAt.value = Date.now();
    now.value = Date.now();
    if (!clock) clock = setInterval(() => { now.value = Date.now(); }, 500);
  } catch (error) {
    errorText.value = String(error);
    queue.value = [];
  }
}

// Preview button: the panel's settings at the places of the shown preview (or the chosen place), as a new preview.
function runPreview() {
  const entry = shownPreview.value;
  const centers = entry?.patches.length
    ? entry.patches.map((patch) => ({ x: patch.rect.x + patch.rect.w / 2, y: patch.rect.y + patch.rect.h / 2 }))
    : regionCenter ? [regionCenter] : [];
  if (!centers.length) return;
  const params = snapshotParams();
  const group = ++groupCounter;
  showFull.value = false;
  enqueue(centers.map((c) => ({ rect: rectAt(c.x, c.y), params, group })));
}

function runFull() {
  queue.value = [];
  void startJob('full', null);
}

async function stopJob() {
  if (!job.value) return;
  stopping.value = true;
  queue.value = [];
  try {
    await invoke('supir_stop');
  } catch (error) {
    errorText.value = String(error);
  }
}

function finishJob() {
  job.value = null;
  swapBlocks.value = 0;
  stopping.value = false;
  startedAt.value = 0;
  if (clock) {
    clearInterval(clock);
    clock = null;
  }
  startNext();
}

async function onWorkerEvent(payload: any) {
  if (!payload || typeof payload !== 'object') return;
  if (payload.event === 'exit') {
    if (captionJob.value && !job.value) errorText.value = `${t('upscale_studio.worker_ended')}${payload.tail ? `\n${payload.tail}` : ''}`;
    captionJob.value = 0;
    if (job.value) {
      errorText.value = `${t('upscale_studio.worker_ended')}${payload.tail ? `\n${payload.tail}` : ''}`;
      queue.value = [];
      finishJob();
    }
    return;
  }
  if (captionJob.value && Number(payload.id) === captionJob.value) {
    if (payload.event === 'phase') captionPhase.value = String(payload.phase || '');
    else if (payload.event === 'caption') onCaption(payload);
    else if (payload.event === 'error') {
      errorText.value = String(payload.error || 'error');
      captionJob.value = 0;
    }
    return;
  }
  const current = job.value;
  if (!current || Number(payload.id) !== current.id) return;
  switch (payload.event) {
    case 'swap':
      swapBlocks.value = Number(payload.blocks) || 0;
      break;
    case 'phase':
      phase.value = String(payload.phase || '');
      if (current.params.engine === 'seedvr2') {       // the next phase of SeedVR2 starts without a count
        progress.step = 0;
        progress.total = 0;
      }
      break;
    case 'progress':
      phase.value = payload.phase ? String(payload.phase) : 'sampling';   // SeedVR2: tiles of the VAE
      progress.step = Number(payload.step) || 0;
      progress.total = Number(payload.total) || 0;
      break;
    case 'done':
      if (current.kind === 'preview' && current.rect) {
        try {
          const bytes: ArrayBuffer = await invoke('supir_read_png', { path: String(payload.path) });
          const url = URL.createObjectURL(new Blob([bytes], { type: 'image/png' }));
          addPatch(current.group, current.params, { rect: current.rect, url });
        } catch (error) {
          errorText.value = String(error);
        }
      } else {
        lastResult.value = String(payload.path);
        toast.success(t('upscale_studio.saved', { name: lastResultName.value, seconds: Math.round(Number(payload.seconds) || 0) }));
        try {
          const bytes: ArrayBuffer = await invoke('supir_read_png', { path: String(payload.path) });
          addFullResult(current.id, current.params, { url: URL.createObjectURL(new Blob([bytes], { type: 'image/png' })), path: String(payload.path) });
        } catch (error) {
          errorText.value = String(error);
        }
      }
      finishJob();
      break;
    case 'cancelled':
      queue.value = [];
      finishJob();
      break;
    case 'error':
      errorText.value = String(payload.error || 'error');
      queue.value = [];
      finishJob();
      break;
  }
}

// ---- window ---------------------------------------------------------------------------------------------------------
let unlistenEvents: UnlistenFn | null = null;
let unlistenOpen: UnlistenFn | null = null;
let unlistenClose: UnlistenFn | null = null;

function onKeyDown(event: KeyboardEvent) {
  if (event.key === 'Control') ctrlHeld.value = true;
  if (removeAsk.value) {
    if (event.key === 'Enter') confirmRemovePreview();
    else removeAsk.value = null;
    event.preventDefault();
    return;
  }
  const target = event.target as HTMLElement | null;
  if (target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.tagName === 'SELECT')) return;
  const digit = /^(?:Digit|Numpad)([1-9])$/.exec(event.code);
  if (event.code === 'Backquote' && !event.ctrlKey && !event.altKey && !event.metaKey) {
    event.preventDefault();
    showPreview(-1);                        // ` (left of 1): the original
  } else if (digit && !event.ctrlKey && !event.altKey && !event.metaKey) {
    event.preventDefault();
    showPreview(Number(digit[1]) - 1);
  } else if (event.code === 'Space' && previews.value.length) {
    event.preventDefault();
    comparing.value = true;
  } else if (event.key === 'Escape' && job.value) {
    void stopJob();
  }
}
function onKeyUp(event: KeyboardEvent) {
  if (event.key === 'Control') ctrlHeld.value = false;
  if (event.code === 'Space') comparing.value = false;
}

onMounted(async () => {
  window.addEventListener('keydown', onKeyDown);
  window.addEventListener('pointerdown', onWindowPointerDown, true);
  window.addEventListener('keyup', onKeyUp);
  window.addEventListener('resize', fitIfFitted);
  unlistenEvents = await listen('supir-event', (event: any) => { void onWorkerEvent(event.payload); });
  unlistenOpen = await listen('upscale-studio-open', (event: any) => { void loadPhoto(String(event.payload?.filePath || '')); });
  // Closing the studio frees the graphics card (SUPIR holds most of its memory).
  unlistenClose = await appWindow.onCloseRequested(() => { void invoke('supir_shutdown').catch(() => {}); });
  for (const key of SEEDVR2_KEYS) if (cfg[key] === undefined || cfg[key] === null) cfg[key] = SEEDVR2_DEFAULTS[key];   // settings saved before SeedVR2
  if (cfg.engine !== 'seedvr2') cfg.engine = 'supir';
  void appWindow.show();
  void loadClipTokenizer();
  await loadPhoto(String(router.currentRoute.value.query.filePath || ''));
});

let lastFit = { w: 0, h: 0 };
function fitIfFitted() {
  // keep the photo fitted while the window is resized, unless it was zoomed
  const box = stageRef.value?.getBoundingClientRect();
  if (!box || !photo.width) return;
  const fitted = Math.abs(view.s - Math.min(lastFit.w / photo.width, lastFit.h / photo.height) * 0.96) < 1e-3;
  lastFit = { w: box.width, h: box.height };
  if (fitted) fitView();
}
watch(() => photoUrl.value, () => {
  const box = stageRef.value?.getBoundingClientRect();
  if (box) lastFit = { w: box.width, h: box.height };
});

onUnmounted(() => {
  window.removeEventListener('keydown', onKeyDown);
  window.removeEventListener('pointerdown', onWindowPointerDown, true);
  window.removeEventListener('keyup', onKeyUp);
  window.removeEventListener('resize', fitIfFitted);
  unlistenEvents?.();
  unlistenOpen?.();
  unlistenClose?.();
  if (clock) clearInterval(clock);
  clearPreviews();
  if (photoUrl.value) URL.revokeObjectURL(photoUrl.value);
});
</script>
