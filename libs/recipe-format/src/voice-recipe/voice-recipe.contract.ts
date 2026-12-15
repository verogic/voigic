/** The format id of a voice recipe with no voice transformers. Every voigic version reads it. */
export const VOICE_RECIPE_FORMAT = 'voigic.voice/1'

/** The format id of a voice recipe with voice transformers. */
export const VOICE_RECIPE_FORMAT_V2 = 'voigic.voice/2'

/** The centre frequencies of the equaliser bands, in hertz: a low shelf, three peaks and a high shelf. */
export const EQUALISER_BANDS_HZ = [120, 500, 1500, 4000, 9000] as const

/** The pronunciations of version 1. The code is also the espeak-ng voice name. */
export type VoiceLanguage = 'en-gb' | 'en-us' | 'pt-br'

/** One voice of the blend and its weight. */
export interface BlendEntry {
  /** The voice name, such as `bf_emma`. */
  voice:  string
  /** Its weight, more than 0. voigic normalises the weights to a sum of 1. */
  weight: number
}

/** The engine that a recipe speaks with. */
export interface EngineRef {
  /** The engine id: `kokoro` in version 1. */
  id:          'kokoro'
  /** The engine version: `1.0` in version 1. */
  version:     '1.0'
  /** The sha256 of the model file, 64 lower-case hex digits. */
  modelSha256: string
}

/**
 * The voice transformers: signal processing that makes the blend a different voice. voigic
 * applies them in this order: pitch and formants, equaliser, envelope, compressor. A missing
 * value is 0.
 */
export interface VoiceTransformers {
  /** The pitch shift in semitones, from -12 to 12. The formants and the speed do not change. */
  pitchSemitones?:   number
  /** The formant shift in semitones, from -6 to 6. The pitch and the speed do not change. */
  formantSemitones?: number
  /** The gain of each band of {@link EQUALISER_BANDS_HZ} in decibels, from -12 to 12. */
  equaliserDb?:      [number, number, number, number, number]
  /** The envelope attack, from -100 (soft consonants) to 100 (sharp consonants). */
  attack?:           number
  /** The envelope sustain, from -100 (dry, short vowels) to 100 (full, long vowels). */
  sustain?:          number
  /** The compression, from 0 (none) to 100. */
  compression?:      number
}

/**
 * A voice recipe: the JSON file that fixes a voice completely. `voigic.voice/1` has no
 * transformers, `voigic.voice/2` has them.
 */
export interface VoiceRecipe {
  /** {@link VOICE_RECIPE_FORMAT}, or {@link VOICE_RECIPE_FORMAT_V2} when the recipe has transformers. */
  format:          typeof VOICE_RECIPE_FORMAT | typeof VOICE_RECIPE_FORMAT_V2
  /** The name a person gave the voice. */
  name:            string
  /** The engine, its version and the sha256 of its model file. */
  engine:          EngineRef
  /** The voices and their weights, at least one, each voice once. */
  blend:           BlendEntry[]
  /** The pronunciation. */
  language:        VoiceLanguage
  /** The speed, from 0.5 to 2.0. */
  speed:           number
  /** A field of version 1 that must be 0. The pitch is in {@link VoiceRecipe.transformers}. */
  pitchSemitones?: 0
  /** The voice transformers. Only `voigic.voice/2` has them. */
  transformers?:   VoiceTransformers
}
