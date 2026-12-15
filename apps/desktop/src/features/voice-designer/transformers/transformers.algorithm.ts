import type { FullTransformers, Melody } from '@voigic/recipe-format'

/** The smallest and largest value of each transformer, as the recipe format allows. */
export const TRANSFORMER_RANGES = {
  pitchSemitones:   { min: -12, max: 12 },
  formantSemitones: { min: -6, max: 6 },
  equaliserDb:      { min: -12, max: 12 },
  attack:           { min: -100, max: 100 },
  sustain:          { min: -100, max: 100 },
  compression:      { min: 0, max: 100 },
  melodyAmount:     { min: 0, max: 100 },
  glideMs:          { min: 0, max: 200 },
  rangeSemitones:   { min: 1, max: 24 },
  notesPerSecond:   { min: 0.5, max: 12 },
  depth:            { min: 0, max: 300 },
} as const

/** The voice that a new voice melody borrows its pitch line from. */
export const START_MELODY_VOICE = 'am_michael'

/**
 * A melody to start from when the person picks its source.
 *
 * @param source - Notes from a seed, or the pitch line of another voice.
 * @param seed - The seed of the notes.
 * @returns The melody, with the source's own fields.
 */
export function startMelody (source: Melody['source'], seed: number): Melody {
  return source === 'notes'
    ? { source, amount: 100, glideMs: 30, seed, scale: 'pentatonic', rangeSemitones: 12, notesPerSecond: 4 }
    : { source, amount: 100, glideMs: 20, voice: START_MELODY_VOICE, depth: 150 }
}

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
