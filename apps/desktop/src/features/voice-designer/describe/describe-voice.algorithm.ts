import { EQUALISER_BANDS_HZ, fullTransformers, SPEED_RANGE, TRANSFORMER_RANGES, type Melody, type MusicalScale, type VoiceTransformers } from '@voigic/recipe-format'

import { DESCRIBE_CONTENT as CONTENT } from './describe-voice.content'

/** The settings that the model may change: the speed and the transformers. */
export interface VoiceSettings {
  speed:         number
  transformers?: VoiceTransformers
}

/** One change that the model made, to show before the person keeps it. */
export interface SettingChange {
  label:  string
  before: string
  after:  string
}

const SCALES: MusicalScale[] = ['pentatonic', 'major', 'minor', 'blues', 'chromatic']
const range = (limits: { min: number, max: number }): { type: 'number', minimum: number, maximum: number } => ({ type: 'number', minimum: limits.min, maximum: limits.max })

/** The JSON schema of the model's answer: every setting, with its absolute new value. */
export const ANSWER_SCHEMA = {
  type:       'object',
  properties: {
    speed:                range(SPEED_RANGE),
    pitchSemitones:       range(TRANSFORMER_RANGES.pitchSemitones),
    formantSemitones:     range(TRANSFORMER_RANGES.formantSemitones),
    equaliserDb:          { type: 'array', items: range(TRANSFORMER_RANGES.equaliserDb), minItems: 5, maxItems: 5 },
    attack:               range(TRANSFORMER_RANGES.attack),
    sustain:              range(TRANSFORMER_RANGES.sustain),
    compression:          range(TRANSFORMER_RANGES.compression),
    melody:               { type: 'string', enum: ['keep', 'off', 'notes'] },
    melodyScale:          { type: 'string', enum: SCALES },
    melodyRangeSemitones: range(TRANSFORMER_RANGES.rangeSemitones),
    melodyNotesPerSecond: range(TRANSFORMER_RANGES.notesPerSecond),
    melodyAmount:         range(TRANSFORMER_RANGES.melodyAmount),
    melodyGlideMs:        range(TRANSFORMER_RANGES.glideMs),
  },
  required: ['speed', 'pitchSemitones', 'formantSemitones', 'equaliserDb', 'attack', 'sustain', 'compression', 'melody', 'melodyScale', 'melodyRangeSemitones', 'melodyNotesPerSecond', 'melodyAmount', 'melodyGlideMs'],
} as const

/** The instructions for the model: what each setting does to the sound. */
export const INSTRUCTIONS = `You are a voice sound designer. You change the settings of a synthetic voice so that it sounds as the user describes.
Answer only with the JSON object. Give every setting its new absolute value. Copy the current value of every setting that the description does not ask to change. Small words ("a bit", "slightly") mean small steps; strong words ("very", "much") mean large steps. Change as few settings as the description needs.

The settings:
- speed: 1 is normal, 0.5 to 2. "Faster" 1.1 to 1.3, "slower" 0.8 to 0.9.
- pitchSemitones: -12 to 12. Higher or lower voice, the throat stays the same. Subtle ±1 to 2, clear ±3 to 5.
- formantSemitones: -6 to 6. The size of the throat and body. NEGATIVE means a BIGGER body: large, heavy, deep, dark, old, a giant, a monster, a bear. POSITIVE means a SMALLER body: small, light, young, a child, a mouse, a fairy, a cartoon character. A small creature always gets a positive value.
- equaliserDb: five gains, -12 to 12 dB, at 120 Hz, 500 Hz, 1500 Hz, 4000 Hz and 9000 Hz. 120 Hz is boom and weight; 500 Hz is warmth and body (too much is muddy); 1500 Hz is nasal or boxy (a "telephone" or "radio" voice boosts it and cuts 120 Hz and 9000 Hz); 4000 Hz is presence and clarity (too much is harsh or hard); 9000 Hz is air, breath and sparkle (too much is hissy). "Warmer": +500 Hz, -4000 Hz. "Smoother" or "softer tone": -4000 Hz and -9000 Hz. "Harder", "harsher" or "edgier": +4000 Hz. "Brighter": +4000 Hz and +9000 Hz. "Darker": -4000 Hz and -9000 Hz.
- attack: -100 to 100. Consonants: positive makes them sharper, crisper, punchier, harder; negative makes them softer and gentler.
- sustain: -100 to 100. Vowels: positive makes them fuller, longer and more resonant; negative makes them drier, shorter and more clipped.
- compression: 0 to 100. Evens out loud and quiet syllables: 30 to 60 sounds like radio or a podcast, "louder", "punchier" or "steadier"; 0 is natural.
- melody: "keep" leaves the current melody as it is, "off" removes it, "notes" makes the pitch follow notes of a scale: sing-song, musical, melodic, robotic or strange. With "notes", set melodyScale (pentatonic, major, minor, blues or chromatic), melodyRangeSemitones (1 to 24, how far the notes go: 3 to 6 is gentle, 12 is wide), melodyNotesPerSecond (0.5 to 12: 2 to 4 is song-like, 8 or more is jittery), melodyAmount (0 to 100, how strongly the pitch follows) and melodyGlideMs (0 to 200: 0 to 10 jumps like a robot, 60 to 150 slides smoothly). With "keep" or "off", copy the current melody values.

Examples of the direction (not exact values): "a giant" pitch -5, formant -5, 120 Hz +4. "A small cartoon mouse" pitch +6, formant +5, speed 1.15. "A robot" melody notes with chromatic scale, glide 0, 8 notes per second, amount 100, compression 50. "Calm and soothing" speed 0.9, attack -30, 4000 Hz -3.`

function melodyNumbers (melody: Melody | undefined): { scale: MusicalScale, rangeSemitones: number, notesPerSecond: number, amount: number, glideMs: number } {
  return {
    scale:          melody?.scale ?? 'pentatonic',
    rangeSemitones: melody?.rangeSemitones ?? 6,
    notesPerSecond: melody?.notesPerSecond ?? 3,
    amount:         melody?.amount ?? 70,
    glideMs:        melody?.glideMs ?? 40,
  }
}

/**
 * The question for the model: the current settings and the description.
 *
 * @param description - What the person wants.
 * @param current - The current settings.
 * @returns The question.
 */
export function describeQuestion (description: string, current: VoiceSettings): string {
  const full = fullTransformers(current.transformers)
  const melody = melodyNumbers(full.melody)
  const settings = {
    speed:                current.speed,
    pitchSemitones:       full.pitchSemitones,
    formantSemitones:     full.formantSemitones,
    equaliserDb:          full.equaliserDb,
    attack:               full.attack,
    sustain:              full.sustain,
    compression:          full.compression,
    melody:               full.melody === undefined ? 'off' : (full.melody.source === 'notes' ? 'notes' : 'keep'),
    melodyScale:          melody.scale,
    melodyRangeSemitones: melody.rangeSemitones,
    melodyNotesPerSecond: melody.notesPerSecond,
    melodyAmount:         melody.amount,
    melodyGlideMs:        melody.glideMs,
  }

  return `Current settings:\n${JSON.stringify(settings)}\n\nHow the voice should sound:\n${description.trim()}`
}

function number (value: unknown, fallback: number, limits: { min: number, max: number }, step: number): number {
  const raw = typeof value === 'number' && Number.isFinite(value) ? value : fallback
  const clamped = Math.min(limits.max, Math.max(limits.min, raw))

  return Number((Math.round(clamped / step) * step).toFixed(2))
}

/**
 * The new settings from the model's answer. Each value is checked: a missing or wrong value
 * keeps the current one, and every number is kept inside the recipe's limits and rounded to the
 * steps of the sliders.
 *
 * @param answer - The model's JSON answer.
 * @param current - The current settings.
 * @param newSeed - Gives the seed of a new note melody.
 * @returns The new settings.
 */
export function settingsFromAnswer (answer: unknown, current: VoiceSettings, newSeed: () => number): VoiceSettings {
  const given = (typeof answer === 'object' && answer !== null ? answer : {}) as Record<string, unknown>
  const full = fullTransformers(current.transformers)
  const gains = Array.isArray(given.equaliserDb) ? given.equaliserDb : []
  const before = melodyNumbers(full.melody)
  const r = TRANSFORMER_RANGES
  let melody: Melody | undefined = full.melody
  if (given.melody === 'off') {
    melody = undefined
  } else if (given.melody === 'notes') {
    melody = {
      source:         'notes',
      seed:           full.melody?.source === 'notes' && full.melody.seed !== undefined ? full.melody.seed : newSeed(),
      scale:          SCALES.includes(given.melodyScale as MusicalScale) ? given.melodyScale as MusicalScale : before.scale,
      rangeSemitones: number(given.melodyRangeSemitones, before.rangeSemitones, r.rangeSemitones, 1),
      notesPerSecond: number(given.melodyNotesPerSecond, before.notesPerSecond, r.notesPerSecond, 0.5),
      amount:         number(given.melodyAmount, before.amount, r.melodyAmount, 5),
      glideMs:        number(given.melodyGlideMs, before.glideMs, r.glideMs, 5),
    }
  }

  return {
    speed:        number(given.speed, current.speed, SPEED_RANGE, 0.05),
    transformers: {
      pitchSemitones:   number(given.pitchSemitones, full.pitchSemitones, r.pitchSemitones, 0.5),
      formantSemitones: number(given.formantSemitones, full.formantSemitones, r.formantSemitones, 0.5),
      equaliserDb:      [0, 1, 2, 3, 4].map((band) => number(gains[band], full.equaliserDb[band], r.equaliserDb, 0.5)) as [number, number, number, number, number],
      attack:           number(given.attack, full.attack, r.attack, 5),
      sustain:          number(given.sustain, full.sustain, r.sustain, 5),
      compression:      number(given.compression, full.compression, r.compression, 5),
      ...(melody !== undefined && { melody }),
    },
  }
}

const signed = (value: number, unit: string): string => `${value > 0 ? '+' : ''}${value}${unit}`

function melodyText (melody: Melody | undefined): string {
  if (melody === undefined) return CONTENT.melodyOff
  if (melody.source === 'voice') return CONTENT.melodyVoice(melody.voice ?? '?')

  return CONTENT.melodyNotes(melody.scale ?? 'pentatonic', melody.notesPerSecond ?? 4, melody.amount)
}

/**
 * The settings that differ between two versions of the voice, in words.
 *
 * @param before - The settings before the model.
 * @param after - The settings after the model.
 * @returns One line for each changed setting.
 */
export function settingChanges (before: VoiceSettings, after: VoiceSettings): SettingChange[] {
  const a = fullTransformers(before.transformers)
  const b = fullTransformers(after.transformers)
  const rows: Array<[string, string, string]> = [
    [CONTENT.speed, `${before.speed}×`, `${after.speed}×`],
    [CONTENT.pitch, signed(a.pitchSemitones, ' st'), signed(b.pitchSemitones, ' st')],
    [CONTENT.formant, signed(a.formantSemitones, ' st'), signed(b.formantSemitones, ' st')],
    ...EQUALISER_BANDS_HZ.map((hz, band): [string, string, string] => [CONTENT.band(hz), signed(a.equaliserDb[band], ' dB'), signed(b.equaliserDb[band], ' dB')]),
    [CONTENT.attack, signed(a.attack, ''), signed(b.attack, '')],
    [CONTENT.sustain, signed(a.sustain, ''), signed(b.sustain, '')],
    [CONTENT.compression, String(a.compression), String(b.compression)],
    [CONTENT.melody, melodyText(a.melody), melodyText(b.melody)],
  ]

  return rows.filter(([, from, to]) => from !== to).map(([label, from, to]) => ({ label, before: from, after: to }))
}
