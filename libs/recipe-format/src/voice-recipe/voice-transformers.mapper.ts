import type { Melody, VoiceTransformers } from './voice-recipe.contract.ts'

/** Voice transformers with every value present, and the melody when there is one. */
export type FullTransformers = Required<Omit<VoiceTransformers, 'melody'>> & { melody?: Melody }

/** The transformers that leave the voice as it is. */
export const NEUTRAL_TRANSFORMERS: FullTransformers = {
  pitchSemitones:   0,
  formantSemitones: 0,
  equaliserDb:      [0, 0, 0, 0, 0],
  attack:           0,
  sustain:          0,
  compression:      0,
}

/**
 * Fills in the missing values of transformers with 0.
 *
 * @param transformers - The transformers of a recipe, or none.
 * @returns Every value.
 */
export function fullTransformers (transformers: VoiceTransformers | undefined): FullTransformers {
  return { ...NEUTRAL_TRANSFORMERS, ...transformers }
}

/**
 * Keeps only the values that change the voice, as a recipe stores them.
 *
 * @param transformers - The transformers, or none.
 * @returns The values that are not 0, or `undefined` when no value changes the voice.
 */
export function compactTransformers (transformers: VoiceTransformers | undefined): VoiceTransformers | undefined {
  const full = fullTransformers(transformers)
  const compact: VoiceTransformers = {}
  if (full.pitchSemitones !== 0) compact.pitchSemitones = full.pitchSemitones
  if (full.formantSemitones !== 0) compact.formantSemitones = full.formantSemitones
  if (full.equaliserDb.some((gain) => gain !== 0)) compact.equaliserDb = [...full.equaliserDb]
  if (full.attack !== 0) compact.attack = full.attack
  if (full.sustain !== 0) compact.sustain = full.sustain
  if (full.compression !== 0) compact.compression = full.compression
  if (full.melody !== undefined) compact.melody = full.melody

  return Object.keys(compact).length === 0 ? undefined : compact
}
