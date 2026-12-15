import { compactTransformers, SPEED_RANGE, VOICE_RECIPE_FORMAT, VOICE_RECIPE_FORMAT_V2, type BlendEntry, type VoiceLanguage, type VoiceRecipe, type VoiceTransformers } from '@voigic/recipe-format'
import { RECIPE_EXTENSION } from './recipe-file.policy'

/** The weight of each voice, from 0 (not in the blend) to 1. */
export type VoiceBlend = Readonly<Record<string, number>>

/** Everything the designer needs to make a recipe. */
export interface DesignedVoice {
  name:          string
  blend:         VoiceBlend
  language:      VoiceLanguage
  speed:         number
  /** The voice transformers, or none. */
  transformers?: VoiceTransformers
}

/** The slowest and fastest speeds of a recipe. */
export { SPEED_RANGE } from '@voigic/recipe-format'

/**
 * The voices in the blend, the heaviest first, with weights rounded to 3 decimals.
 *
 * @param blend - The weights.
 * @returns One entry for each voice with a weight above 0.
 */
export function blendEntries (blend: VoiceBlend): BlendEntry[] {
  return Object.entries(blend)
    .filter(([, weight]) => weight > 0)
    .sort(([a, wa], [b, wb]) => wb - wa || a.localeCompare(b))
    .map(([voice, weight]) => ({ voice, weight: Math.round(weight * 1000) / 1000 }))
}

/**
 * The share of each voice in whole percent, as voigic normalises the weights to a sum of 1. The
 * shares add up to 100 (largest remainder).
 *
 * @param blend - The weights.
 * @returns The percent of each voice in the blend.
 */
export function blendShares (blend: VoiceBlend): Record<string, number> {
  const entries = blendEntries(blend)
  const total = entries.reduce((sum, entry) => sum + entry.weight, 0)
  if (total === 0) return {}
  const exact = entries.map((entry) => ({ voice: entry.voice, value: entry.weight / total * 100 }))
  const shares = Object.fromEntries(exact.map((entry) => [entry.voice, Math.floor(entry.value)]))
  let left = 100 - Object.values(shares).reduce((sum, share) => sum + share, 0)
  const byRemainder = [...exact].sort((a, b) => (b.value % 1) - (a.value % 1))
  for (const entry of byRemainder) {
    if (left === 0) break
    shares[entry.voice] += 1
    left -= 1
  }

  return shares
}

/**
 * Sets the weight of one voice.
 *
 * @param blend - The weights.
 * @param voice - The voice.
 * @param weight - The new weight, from 0 to 1. 0 takes the voice out.
 * @returns The new weights.
 */
export function withWeight (blend: VoiceBlend, voice: string, weight: number): VoiceBlend {
  const next = { ...blend }
  const clamped = Math.min(1, Math.max(0, weight))
  if (clamped === 0) delete next[voice]
  else next[voice] = clamped

  return next
}

/**
 * Makes a voice recipe from the designer's state: `voigic.voice/1`, or `voigic.voice/2` when a
 * transformer changes the voice.
 *
 * @param voice - The designed voice.
 * @param modelSha256 - The sha256 of the engine's model file.
 * @returns The recipe.
 * @throws When the blend is empty.
 */
export function recipeFromDesign (voice: DesignedVoice, modelSha256: string): VoiceRecipe {
  const blend = blendEntries(voice.blend)
  if (blend.length === 0) throw new Error('the blend has no voice')

  const base = {
    name:     voice.name.trim() === '' ? 'untitled voice' : voice.name.trim(),
    engine:   { id: 'kokoro', version: '1.0', modelSha256 } as const,
    blend,
    language: voice.language,
    speed:    Math.round(Math.min(SPEED_RANGE.max, Math.max(SPEED_RANGE.min, voice.speed)) * 100) / 100,
  }
  const transformers = compactTransformers(voice.transformers)

  // A recipe with no transformers stays version 1, so that every voigic version reads it.
  return transformers === undefined
    ? { format: VOICE_RECIPE_FORMAT, ...base, pitchSemitones: 0 }
    : { format: VOICE_RECIPE_FORMAT_V2, ...base, transformers }
}

/**
 * Reads the designer's state from a recipe.
 *
 * @param recipe - The recipe.
 * @returns The designed voice.
 */
export function designFromRecipe (recipe: VoiceRecipe): DesignedVoice {
  return {
    name:         recipe.name,
    blend:        Object.fromEntries(recipe.blend.map((entry) => [entry.voice, entry.weight])),
    language:     recipe.language,
    speed:        recipe.speed,
    transformers: compactTransformers(recipe.transformers),
  }
}

/**
 * A file name for a recipe, from its name.
 *
 * @param name - The recipe's name.
 * @returns A name such as `verogic-narrator.voigic`.
 */
export function recipeFileName (name: string): string {
  const slug = name.toLowerCase().normalize('NFKD').replaceAll(/[^a-z0-9]+/g, '-').replaceAll(/^-|-$/g, '')

  return `${slug === '' ? 'voice' : slug}.${RECIPE_EXTENSION}`
}
