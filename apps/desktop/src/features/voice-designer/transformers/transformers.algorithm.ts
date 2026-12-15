import type { FullTransformers } from '@voigic/recipe-format'

/** The smallest and largest value of each transformer, as the recipe format allows. */
export const TRANSFORMER_RANGES = {
  pitchSemitones:   { min: -12, max: 12 },
  formantSemitones: { min: -6, max: 6 },
  equaliserDb:      { min: -12, max: 12 },
  attack:           { min: -100, max: 100 },
  sustain:          { min: -100, max: 100 },
  compression:      { min: 0, max: 100 },
} as const

/**
 * Sets the gain of one equaliser band.
 *
 * @param gains - The gains of the five bands.
 * @param band - The band, from 0 to 4.
 * @param gain - The new gain in decibels.
 * @returns The new gains.
 */
export function withBandGain (gains: FullTransformers['equaliserDb'], band: number, gain: number): FullTransformers['equaliserDb'] {
  const next: FullTransformers['equaliserDb'] = [...gains]
  next[band] = gain

  return next
}
