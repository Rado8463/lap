// Prompt pairs of the Upscale studio for different kinds of photos. SUPIR adds the positive prompt after the caption;
// the negative one steers away from the listed looks. For paintings, 3D renders and anime the default negative prompt
// (which pushes everything toward a photograph) must not forbid the very style of the picture.
// The text encoders read only 75 tokens of the caption and the positive prompt together, so each positive prompt has a
// short form (25-35 tokens) for a photo with a caption (up to about 35 tokens); without a caption the long one says more.
import { SUPIR_DEFAULT_A_PROMPT, SUPIR_DEFAULT_N_PROMPT } from '@/common/upscaleStudio';

export type PromptStyle = { id: string; label: string; aPrompt: string; aPromptShort: string; nPrompt: string };

const PHOTO_NEGATIVE = 'painting, oil painting, illustration, drawing, art, sketch, cartoon, anime, CG Style, 3D render, '
  + 'blurry, out of focus, over-smooth, plastic texture, smudged details, oversharpened, halos, noise, '
  + 'worst quality, low quality, jpeg artifacts, deformed, watermark, signature, text, frame';

export const BUILTIN_PROMPT_STYLES: PromptStyle[] = [
  {
    id: 'default',
    label: 'upscale_studio.style_default',
    aPrompt: SUPIR_DEFAULT_A_PROMPT,
    aPromptShort: 'Cinematic, high contrast, hyper detailed photo-realistic image, maximum detail, ultra HD, skin pore detailing, '
      + 'hyper sharpness, perfect without deformations.',
    nPrompt: SUPIR_DEFAULT_N_PROMPT,
  },
  {
    id: 'portrait',
    label: 'upscale_studio.style_portrait',
    aPrompt: 'High quality portrait photograph of a person, natural detailed skin texture with visible pores and fine '
      + 'vellus hair, individual hair strands, sharp detailed eyes with clear iris and eyelashes, natural lips, realistic '
      + 'skin tones, soft natural lighting, shallow depth of field, sharp focus, ultra detailed, 8k.',
    aPromptShort: 'Portrait photograph, detailed skin texture with pores, individual hair strands, sharp detailed eyes and '
      + 'eyelashes, natural skin tones, soft light, sharp focus, ultra detailed.',
    nPrompt: 'plastic skin, waxy skin, airbrushed, over-smoothed skin, doll-like face, beauty filter, deformed face, '
      + 'asymmetric eyes, cross-eyed, extra teeth, ' + PHOTO_NEGATIVE,
  },
  {
    id: 'figure',
    label: 'upscale_studio.style_figure',
    aPrompt: 'Full body photograph of a person, natural body proportions, detailed hands and fingers, realistic skin, '
      + 'detailed clothing with fabric texture, stitching and natural folds, detailed hair, natural lighting, sharp focus, '
      + 'professional photography, ultra detailed.',
    aPromptShort: 'Full body photograph, natural proportions, detailed hands and fingers, realistic skin, fabric texture with '
      + 'natural folds, detailed hair, sharp focus, ultra detailed.',
    nPrompt: 'bad anatomy, deformed hands, extra fingers, missing fingers, extra limbs, distorted body, plastic skin, '
      + 'melted fabric, ' + PHOTO_NEGATIVE,
  },
  {
    id: 'landscape',
    label: 'upscale_studio.style_landscape',
    aPrompt: 'Landscape photography, highly detailed natural scenery, crisp foliage with individual leaves, detailed grass, '
      + 'rocks and tree bark, natural clouds, realistic water, rich natural colors, sharp from foreground to background, '
      + 'golden hour light, ultra HD, extreme detail.',
    aPromptShort: 'Landscape photography, crisp foliage with individual leaves, detailed grass, rocks and tree bark, natural '
      + 'clouds, rich natural colors, sharp throughout, ultra detailed.',
    nPrompt: 'haze, oversaturated, posterized, mushy foliage, repeated patterns, ' + PHOTO_NEGATIVE,
  },
  {
    id: 'architecture',
    label: 'upscale_studio.style_architecture',
    aPrompt: 'Architectural photography, sharp straight lines, detailed building facades, crisp windows, bricks, stone '
      + 'and roof tiles, clean geometry, realistic materials, natural daylight, highly detailed city, ultra HD.',
    aPromptShort: 'Architectural photography, sharp straight lines, crisp windows, bricks, stone and roof tiles, clean geometry, '
      + 'realistic materials, natural daylight, ultra detailed.',
    nPrompt: 'warped lines, bent walls, distorted perspective, melted buildings, garbled windows, ' + PHOTO_NEGATIVE,
  },
  {
    id: 'animal',
    label: 'upscale_studio.style_animal',
    aPrompt: 'Wildlife photography, detailed fur with individual hairs, feathers with fine barbs, scales, sharp detailed '
      + 'eyes with catchlight, natural textures, realistic lighting, shallow depth of field, sharp focus, ultra detailed.',
    aPromptShort: 'Wildlife photography, detailed fur with individual hairs, fine feathers, scales, sharp eyes with catchlight, '
      + 'natural textures, sharp focus, ultra detailed.',
    nPrompt: 'matted fur, plastic texture, deformed animal, extra legs, ' + PHOTO_NEGATIVE,
  },
  {
    id: 'fantasy',
    label: 'upscale_studio.style_fantasy',
    aPrompt: 'Highly detailed digital painting, fantasy concept art, intricate details, rich textures, crisp clean edges, '
      + 'dramatic lighting, vibrant colors, masterpiece, best quality, ultra detailed, 8k.',
    aPromptShort: 'Detailed digital painting, intricate details, rich textures, crisp clean edges, dramatic lighting, vibrant '
      + 'colors, best quality, ultra detailed.',
    nPrompt: 'photograph, blurry, out of focus, smudged, muddy colors, washed out, low contrast, worst quality, '
      + 'low quality, jpeg artifacts, noise, deformed, watermark, signature, text, frame',
  },
  {
    id: 'render',
    label: 'upscale_studio.style_render',
    aPrompt: 'High quality 3D render, physically based materials, detailed high resolution textures, clean sharp edges, '
      + 'realistic global illumination, subsurface scattering, ray tracing, ultra detailed, 8k.',
    aPromptShort: 'High quality 3D render, physically based materials, detailed high resolution textures, clean sharp edges, '
      + 'global illumination, ultra detailed.',
    nPrompt: 'blurry, low poly, low resolution textures, texture smearing, noise, grain, jpeg artifacts, aliasing, '
      + 'deformed, painting, sketch, watermark, signature, text',
  },
  {
    id: 'anime',
    label: 'upscale_studio.style_anime',
    aPrompt: 'Anime illustration, clean sharp line art, clean flat color fills, smooth gradients, detailed eyes, '
      + 'crisp details, high quality, best quality, masterpiece.',
    aPromptShort: 'Anime illustration, clean sharp line art, flat color fills, smooth gradients, detailed eyes, crisp details, '
      + 'best quality, masterpiece.',
    nPrompt: 'photograph, realistic, 3D render, blurry, noise, grain, jpeg artifacts, color banding, messy lines, '
      + 'sketchy, low quality, worst quality, watermark, signature, text',
  },
];

/** The positive prompt of a pair for a photo with a caption (the short form) or without one. */
export function positiveOf(style: { aPrompt: string; aPromptShort?: string }, withCaption: boolean): string {
  return withCaption && style.aPromptShort ? style.aPromptShort : style.aPrompt;
}

/** A built-in positive prompt in the other form when the caption came or went, else null (own text stays as it is). */
export function positiveForCaption(prompt: string, withCaption: boolean): string | null {
  const text = prompt.trim();
  for (const style of BUILTIN_PROMPT_STYLES) {
    if (withCaption && text === style.aPrompt && style.aPromptShort !== style.aPrompt) return style.aPromptShort;
    if (!withCaption && text === style.aPromptShort && style.aPromptShort !== style.aPrompt) return style.aPrompt;
  }
  return null;
}
