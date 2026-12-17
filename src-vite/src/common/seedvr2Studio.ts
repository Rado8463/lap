// SeedVR2 in the Upscale studio: the models, and every setting of the SeedVR2 program (inference_cli.py) that makes
// sense for one photo. The table drives the panel of the studio, the defaults in the config, the job for the worker
// (tools/upscaler/seedvr2_studio.py) and the settings written next to a result (sv_<job name>: value).

export type Engine = 'supir' | 'seedvr2';

// The models of the studio (the names lap_upscale.py knows); the first is the default.
export const SEEDVR2_MODELS = [
  { id: 'seedvr2-7b-fp8', label: 'SeedVR2 7B fp8' },
  { id: 'seedvr2-7b', label: 'SeedVR2 7B' },
  { id: 'seedvr2-7b-sharp', label: 'SeedVR2 7B sharp' },
  { id: 'seedvr2-3b', label: 'SeedVR2 3B' },
] as const;

// Most megapixels of a result that can be chosen (the graphics card and the VAE tiles decide what really fits).
export const SEEDVR2_HARD_MAX_MP = 40;

export type SvGroup = 'quality' | 'memory' | 'vae' | 'speed';
export type SvField = {
  key: string;                 // in config.upscaleStudio
  job: string;                 // in the job of the worker
  kind: 'number' | 'select' | 'bool';
  def: number | string | boolean;
  group: SvGroup;
  label: string;               // i18n keys of upscale_studio
  hint: string;
  min?: number;
  max?: number;
  step?: number;
  options?: string[];
  factor?: number;             // the job gets value * factor (a percentage of memory -> a fraction)
  needs?: string;              // shown only while this boolean field (key) is on
  unless?: string;             // shown only while this boolean field (key) is off
};

const f = (field: SvField): SvField => field;

export const SEEDVR2_FIELDS: SvField[] = [
  // quality
  f({ key: 'svColor', job: 'color_correction', kind: 'select', def: 'lab', group: 'quality', label: 'sv_color', hint: 'sv_color_hint',
    options: ['lab', 'wavelet', 'wavelet_adaptive', 'hsv', 'adain', 'none'] }),
  f({ key: 'svInputNoise', job: 'input_noise', kind: 'number', def: 0, group: 'quality', label: 'sv_input_noise', hint: 'sv_input_noise_hint', min: 0, max: 1, step: 0.01 }),
  f({ key: 'svLatentNoise', job: 'latent_noise', kind: 'number', def: 0, group: 'quality', label: 'sv_latent_noise', hint: 'sv_latent_noise_hint', min: 0, max: 1, step: 0.01 }),
  f({ key: 'svGrain', job: 'grain', kind: 'number', def: 0, group: 'quality', label: 'sv_grain', hint: 'sv_grain_hint', min: 0, max: 30, step: 0.5 }),
  f({ key: 'svGrainSize', job: 'grain_size', kind: 'number', def: 0.8, group: 'quality', label: 'sv_grain_size', hint: 'sv_grain_size_hint', min: 0, max: 10, step: 0.1 }),
  // memory
  f({ key: 'svSwapAuto', job: 'swap_auto', kind: 'bool', def: true, group: 'memory', label: 'sv_swap_auto', hint: 'sv_swap_auto_hint' }),
  f({ key: 'svSwap', job: 'blocks_to_swap', kind: 'number', def: 0, group: 'memory', label: 'sv_swap', hint: 'sv_swap_hint', min: 0, max: 36, step: 1, unless: 'svSwapAuto' }),
  f({ key: 'svSwapIo', job: 'swap_io', kind: 'bool', def: false, group: 'memory', label: 'sv_swap_io', hint: 'sv_swap_io_hint' }),
  f({ key: 'svDitOffload', job: 'dit_offload', kind: 'select', def: 'cpu', group: 'memory', label: 'sv_dit_offload', hint: 'sv_dit_offload_hint', options: ['cpu', 'none'] }),
  f({ key: 'svVaeOffload', job: 'vae_offload', kind: 'select', def: 'cpu', group: 'memory', label: 'sv_vae_offload', hint: 'sv_vae_offload_hint', options: ['cpu', 'none'] }),
  f({ key: 'svTensorOffload', job: 'tensor_offload', kind: 'select', def: 'cpu', group: 'memory', label: 'sv_tensor_offload', hint: 'sv_tensor_offload_hint', options: ['cpu', 'none'] }),
  f({ key: 'svMemory', job: 'memory', kind: 'number', def: 90, group: 'memory', label: 'sv_memory', hint: 'sv_memory_hint', min: 50, max: 100, step: 1, factor: 0.01 }),
  // VAE tiling
  f({ key: 'svEncTiled', job: 'vae_encode_tiled', kind: 'bool', def: true, group: 'vae', label: 'sv_enc_tiled', hint: 'sv_enc_tiled_hint' }),
  f({ key: 'svEncTile', job: 'vae_encode_tile_size', kind: 'number', def: 1024, group: 'vae', label: 'sv_enc_tile', hint: 'sv_tile_hint', min: 64, max: 8192, step: 64, needs: 'svEncTiled' }),
  f({ key: 'svEncOverlap', job: 'vae_encode_tile_overlap', kind: 'number', def: 128, group: 'vae', label: 'sv_enc_overlap', hint: 'sv_overlap_hint', min: 0, max: 2048, step: 16, needs: 'svEncTiled' }),
  f({ key: 'svDecTiled', job: 'vae_decode_tiled', kind: 'bool', def: true, group: 'vae', label: 'sv_dec_tiled', hint: 'sv_dec_tiled_hint' }),
  f({ key: 'svDecTile', job: 'vae_decode_tile_size', kind: 'number', def: 1024, group: 'vae', label: 'sv_dec_tile', hint: 'sv_tile_hint', min: 64, max: 8192, step: 64, needs: 'svDecTiled' }),
  f({ key: 'svDecOverlap', job: 'vae_decode_tile_overlap', kind: 'number', def: 128, group: 'vae', label: 'sv_dec_overlap', hint: 'sv_overlap_hint', min: 0, max: 2048, step: 16, needs: 'svDecTiled' }),
  f({ key: 'svTileDebug', job: 'tile_debug', kind: 'select', def: 'false', group: 'vae', label: 'sv_tile_debug', hint: 'sv_tile_debug_hint', options: ['false', 'encode', 'decode'] }),
  // speed
  f({ key: 'svAttention', job: 'attention_mode', kind: 'select', def: 'sdpa', group: 'speed', label: 'sv_attention', hint: 'sv_attention_hint',
    options: ['sdpa', 'flash_attn_2', 'flash_attn_3', 'sageattn_2', 'sageattn_3'] }),
  f({ key: 'svCompileDit', job: 'compile_dit', kind: 'bool', def: false, group: 'speed', label: 'sv_compile_dit', hint: 'sv_compile_hint' }),
  f({ key: 'svCompileVae', job: 'compile_vae', kind: 'bool', def: false, group: 'speed', label: 'sv_compile_vae', hint: 'sv_compile_hint' }),
  f({ key: 'svCompileBackend', job: 'compile_backend', kind: 'select', def: 'inductor', group: 'speed', label: 'sv_compile_backend', hint: 'sv_compile_backend_hint', options: ['inductor', 'cudagraphs'] }),
  f({ key: 'svCompileMode', job: 'compile_mode', kind: 'select', def: 'default', group: 'speed', label: 'sv_compile_mode', hint: 'sv_compile_mode_hint',
    options: ['default', 'reduce-overhead', 'max-autotune', 'max-autotune-no-cudagraphs'] }),
  f({ key: 'svCompileFullgraph', job: 'compile_fullgraph', kind: 'bool', def: false, group: 'speed', label: 'sv_compile_fullgraph', hint: 'sv_compile_fullgraph_hint' }),
  f({ key: 'svCompileDynamic', job: 'compile_dynamic', kind: 'bool', def: false, group: 'speed', label: 'sv_compile_dynamic', hint: 'sv_compile_dynamic_hint' }),
  f({ key: 'svCompileCache', job: 'compile_cache_limit', kind: 'number', def: 64, group: 'speed', label: 'sv_compile_cache', hint: 'sv_compile_cache_hint', min: 1, max: 4096, step: 1 }),
  f({ key: 'svCompileRecompile', job: 'compile_recompile_limit', kind: 'number', def: 128, group: 'speed', label: 'sv_compile_recompile', hint: 'sv_compile_recompile_hint', min: 1, max: 4096, step: 1 }),
];

export const SEEDVR2_GROUPS: SvGroup[] = ['quality', 'memory', 'vae', 'speed'];

// Keys of config.upscaleStudio that belong to SeedVR2 (the scale and the seed are shared with SUPIR).
export const SEEDVR2_KEYS: string[] = ['svModel', 'svMaxMp', ...SEEDVR2_FIELDS.map((field) => field.key)];

export const SEEDVR2_DEFAULTS: Record<string, number | string | boolean> = {
  svModel: SEEDVR2_MODELS[0].id,
  svMaxMp: 26,
  ...Object.fromEntries(SEEDVR2_FIELDS.map((field) => [field.key, field.def])),
};

/** The SeedVR2 part of the job of the worker, from the settings of the panel (or of a stored preview). */
export function seedvr2JobFields(params: Record<string, any>): Record<string, any> {
  const model = SEEDVR2_MODELS.some((m) => m.id === params.svModel) ? String(params.svModel) : SEEDVR2_MODELS[0].id;
  const maxMp = Number(params.svMaxMp);
  const job: Record<string, any> = {
    model,
    max_mp: Math.min(Math.max(Number.isFinite(maxMp) ? maxMp : 26, 0.5), SEEDVR2_HARD_MAX_MP),
  };
  for (const field of SEEDVR2_FIELDS) {
    const raw = params[field.key] === undefined || params[field.key] === null ? field.def : params[field.key];
    if (field.kind === 'bool') {
      job[field.job] = !!raw;
    } else if (field.kind === 'select') {
      job[field.job] = field.options?.includes(String(raw)) ? String(raw) : String(field.def);
    } else {
      let n = Number(raw);
      if (!Number.isFinite(n)) n = Number(field.def);
      n = Math.min(Math.max(n, field.min ?? -Infinity), field.max ?? Infinity);
      job[field.job] = field.factor ? Math.round(n * field.factor * 1e6) / 1e6 : n;
    }
  }
  return job;
}

/** The part of a name of a result that tells the settings, in the grammar of Lap: seedvr2-7b-fp8#42~16g3 (+@scale). */
export function seedvr2NameBase(params: Record<string, any>, seed: number): string {
  const job = seedvr2JobFields(params);
  let name = `${job.model}#${seed}`;
  if (!job.swap_auto && Number(job.blocks_to_swap) > 0) name += `~${job.blocks_to_swap}`;   // Auto: the blocks do not change the result
  if (Number(job.grain) > 0) name += `g${job.grain}`;
  return name;
}
