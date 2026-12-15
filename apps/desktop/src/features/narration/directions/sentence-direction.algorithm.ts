import { EQUALISER_BANDS_HZ, SPEED_RANGE, TRANSFORMER_RANGES, type MusicalScale } from '@voigic/recipe-format'

const SCALES: MusicalScale[] = ['pentatonic', 'major', 'minor', 'blues', 'chromatic']
const number = (min: number, max: number): { type: 'number', minimum: number, maximum: number } => ({ type: 'number', minimum: min, maximum: max })
const offset = (limits: { min: number, max: number }): { type: 'number', minimum: number, maximum: number } => number(-(limits.max - limits.min), limits.max - limits.min)

/** The largest volume change of a direction, in decibels, as the core allows. */
const GAIN_DB = 12

/** The JSON schema of the model's answer: every change, 0 (or a speed factor of 1) for none. */
export const DIRECTION_SCHEMA = {
  type:       'object',
  properties: {
    speedFactor:          number(SPEED_RANGE.min, SPEED_RANGE.max),
    gainDb:               number(-GAIN_DB, GAIN_DB),
    pitchSemitones:       offset({ min: 0, max: TRANSFORMER_RANGES.pitchSemitones.max }),
    formantSemitones:     offset({ min: 0, max: TRANSFORMER_RANGES.formantSemitones.max }),
    equaliserDb:          { type: 'array', items: offset({ min: 0, max: TRANSFORMER_RANGES.equaliserDb.max }), minItems: 5, maxItems: 5 },
    attack:               offset({ min: 0, max: TRANSFORMER_RANGES.attack.max }),
    sustain:              offset({ min: 0, max: TRANSFORMER_RANGES.sustain.max }),
    compression:          offset({ min: 0, max: TRANSFORMER_RANGES.compression.max }),
    melody:               { type: 'string', enum: ['keep', 'off', 'notes'] },
    melodyScale:          { type: 'string', enum: SCALES },
    melodyRangeSemitones: number(TRANSFORMER_RANGES.rangeSemitones.min, TRANSFORMER_RANGES.rangeSemitones.max),
    melodyNotesPerSecond: number(TRANSFORMER_RANGES.notesPerSecond.min, TRANSFORMER_RANGES.notesPerSecond.max),
    melodyAmount:         number(TRANSFORMER_RANGES.melodyAmount.min, TRANSFORMER_RANGES.melodyAmount.max),
    melodyGlideMs:        number(TRANSFORMER_RANGES.glideMs.min, TRANSFORMER_RANGES.glideMs.max),
  },
  required: ['speedFactor', 'gainDb', 'pitchSemitones', 'formantSemitones', 'equaliserDb', 'attack', 'sustain', 'compression', 'melody', 'melodyScale', 'melodyRangeSemitones', 'melodyNotesPerSecond', 'melodyAmount', 'melodyGlideMs'],
} as const

/** The instructions for the model: a direction is a change from the voice, for one sentence. */
export const DIRECTION_INSTRUCTIONS = `You direct a synthetic voice actor. The user says how ONE sentence should sound, compared with the actor's normal voice. Answer only with the JSON object of CHANGES: 0 means no change, and speedFactor 1 means no change. Change only what the description asks. Small words ("a bit", "slightly") mean small changes; strong words ("very", "much") mean large ones.

The changes:
- speedFactor: 1 is normal speed. "Faster" 1.1 to 1.3, "much faster" 1.4 to 1.6, "slower" 0.8 to 0.9.
- gainDb: volume, -12 to 12. "Louder" +3 to +6, "quieter" or "whisper-soft" -4 to -8.
- pitchSemitones: higher or lower voice. "Higher", "excited" or "surprised" +1 to +3, "lower" or "serious" -1 to -3.
- formantSemitones: throat size. Negative sounds bigger and darker, positive sounds smaller and brighter. Usually 0 for one sentence.
- equaliserDb: five changes in dB at 120 Hz, 500 Hz, 1500 Hz, 4000 Hz and 9000 Hz. "Warmer": +3 at 500 Hz, -2 at 4000 Hz. "Harder", "harsher", "edgier" or "more urgent": +3 to +6 at 4000 Hz. "Smoother" or "softer tone": -3 at 4000 Hz and -3 at 9000 Hz. "Brighter": +3 at 4000 Hz and 9000 Hz. "Muffled" or "telephone": -6 at 120 Hz, +4 at 1500 Hz, -6 at 9000 Hz.
- attack: consonants, positive is sharper and punchier ("harder", "firm", "angry" +30 to +50), negative is softer ("gentle", "smooth" -20 to -40).
- sustain: vowels, positive is fuller and longer ("smooth", "dreamy", "singing" +20 to +40), negative is drier and clipped ("curt", "staccato" -20 to -40).
- compression: positive evens out loud and quiet ("louder", "punchier", "radio" +20 to +50).
- melody: "keep" for no change, "off" to remove a melody, "notes" for a sing-song, melodic, musical or robotic sentence. With "notes", set melodyScale, melodyRangeSemitones (3 to 6 gentle, 12 wide), melodyNotesPerSecond (2 to 4 song-like, 8 robotic), melodyAmount (0 to 100) and melodyGlideMs (60 to 150 smooth, 0 to 10 robotic). Otherwise give melodyScale "pentatonic", 6, 3, 70 and 40.`

function value (given: Record<string, unknown>, key: string, fallback: number, min: number, max: number, step: number): number {
  const raw = given[key]
  const number_ = typeof raw === 'number' && Number.isFinite(raw) ? raw : fallback
  const clamped = Math.min(max, Math.max(min, number_))

  return Number((Math.round(clamped / step) * step).toFixed(2))
}

const signed = (number_: number): string => (number_ > 0 ? `+${number_}` : String(number_))

/**
 * The direction tag from the model's answer, with only the keys that change something. Every
 * value is kept inside its limits and rounded.
 *
 * @param answer - The model's JSON answer.
 * @param seed - The seed of new melody notes.
 * @returns The tag, such as `[speed=1.2 gain=+4 eq4000=+5]`, or `''` when nothing changes.
 */
export function directionTag (answer: unknown, seed: number): string {
  const given = (typeof answer === 'object' && answer !== null ? answer : {}) as Record<string, unknown>
  const gains = Array.isArray(given.equaliserDb) ? given.equaliserDb as unknown[] : []
  const r = TRANSFORMER_RANGES
  const pairs: string[] = []
  const speed = value(given, 'speedFactor', 1, SPEED_RANGE.min, SPEED_RANGE.max, 0.05)
  if (speed !== 1) pairs.push(`speed=${speed}`)
  const add = (key: string, from: string, limit: number, step: number): void => {
    const change = value(given, from, 0, -limit, limit, step)
    if (change !== 0) pairs.push(`${key}=${signed(change)}`)
  }
  add('gain', 'gainDb', GAIN_DB, 0.5)
  add('pitch', 'pitchSemitones', r.pitchSemitones.max * 2, 0.5)
  add('formant', 'formantSemitones', r.formantSemitones.max * 2, 0.5)
  for (const [band, hz] of EQUALISER_BANDS_HZ.entries()) {
    const change = value({ gain: gains[band] }, 'gain', 0, -r.equaliserDb.max * 2, r.equaliserDb.max * 2, 0.5)
    if (change !== 0) pairs.push(`eq${hz}=${signed(change)}`)
  }
  add('attack', 'attack', 200, 5)
  add('sustain', 'sustain', 200, 5)
  add('compression', 'compression', 100, 5)
  if (given.melody === 'off') {
    pairs.push('melody=off')
  } else if (given.melody === 'notes') {
    const scale = SCALES.includes(given.melodyScale as MusicalScale) ? given.melodyScale as MusicalScale : 'pentatonic'
    pairs.push(
      'melody=notes',
      `scale=${scale}`,
      `range=${value(given, 'melodyRangeSemitones', 6, r.rangeSemitones.min, r.rangeSemitones.max, 1)}`,
      `rate=${value(given, 'melodyNotesPerSecond', 3, r.notesPerSecond.min, r.notesPerSecond.max, 0.5)}`,
      `amount=${value(given, 'melodyAmount', 70, r.melodyAmount.min, r.melodyAmount.max, 5)}`,
      `glide=${value(given, 'melodyGlideMs', 40, r.glideMs.min, r.glideMs.max, 5)}`,
      `seed=${seed}`,
    )
  }

  return pairs.length === 0 ? '' : `[${pairs.join(' ')}]`
}

/**
 * The script with a tag put in at the cursor, with one space after it.
 *
 * @param script - The script.
 * @param cursor - The position of the cursor, in UTF-16 code units.
 * @param tag - The direction tag.
 * @returns The new script.
 */
export function withTag (script: string, cursor: number, tag: string): string {
  const at = Math.min(Math.max(0, cursor), script.length)
  const before = script.slice(0, at)
  const after = script.slice(at).replace(/^ +/, '')
  const gap = before === '' || /\s$/.test(before) ? '' : ' '

  return `${before}${gap}${tag} ${after}`
}
