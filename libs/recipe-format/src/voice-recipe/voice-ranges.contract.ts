/** The slowest and fastest speeds of a recipe. */
export const SPEED_RANGE = { min: 0.5, max: 2 } as const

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
