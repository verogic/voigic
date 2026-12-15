/** The format id of a voice recipe of this version. */
export const VOICE_RECIPE_FORMAT = 'voigic.voice/1'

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

/** A voice recipe (`voigic.voice/1`): the JSON file that fixes a voice completely. */
export interface VoiceRecipe {
  /** Always {@link VOICE_RECIPE_FORMAT}. */
  format:          typeof VOICE_RECIPE_FORMAT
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
  /** The pitch shift in semitones. Version 1 accepts only 0. */
  pitchSemitones?: 0
}
