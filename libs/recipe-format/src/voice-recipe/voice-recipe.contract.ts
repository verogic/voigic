/** The format id of a voice recipe with no voice transformers. Every voigic version reads it. */
export const VOICE_RECIPE_FORMAT = 'voigic.voice/1'

/** The format id of a voice recipe with voice transformers. */
export const VOICE_RECIPE_FORMAT_V2 = 'voigic.voice/2'

/** The format of a recipe that speaks with Parler-TTS. Older voigic versions refuse it. */
export const VOICE_RECIPE_FORMAT_V3 = 'voigic.voice/3'

/** The named speakers that parler-tts-mini-v1 learned. A named speaker keeps the voice the same from sentence to sentence. */
export const PARLER_SPEAKERS = [
  'Laura', 'Gary', 'Jon', 'Lea', 'Karen', 'Rick', 'Brenda', 'David', 'Eileen', 'Jordan', 'Mike', 'Yann', 'Joy', 'James',
  'Eric', 'Lauren', 'Rose', 'Will', 'Jason', 'Aaron', 'Naomie', 'Alisa', 'Patrick', 'Jerry', 'Tina', 'Jenna', 'Bill',
  'Tom', 'Carol', 'Barbara', 'Rebecca', 'Anna', 'Bruce', 'Emily',
] as const

/** A named Parler-TTS speaker. */
export type ParlerSpeaker = typeof PARLER_SPEAKERS[number]

/** A step of a Parler-TTS control, from -3 (for example very low) to 3 (very high). */
export type ParlerStep = -3 | -2 | -1 | 0 | 1 | 2 | 3

/** A Parler-TTS voice: the words of its description, as steps. voigic writes the description from them. */
export interface ParlerVoice {
  /** A named speaker, or none for a voice from the description only. */
  speaker?:       ParlerSpeaker
  /** The gender of a voice without a named speaker. */
  gender?:        'female' | 'male'
  /** From very low pitch to very high pitch. */
  pitch:          ParlerStep
  /** From very slowly to very fast. */
  rate:           ParlerStep
  /** From very monotone to very expressive. */
  expressiveness: ParlerStep
  /** From very roomy sounding to very confined sounding. */
  reverberation:  ParlerStep
  /** From very noisy audio to very clear audio. */
  clarity:        ParlerStep
  /** The seed of the random choices, from 0 to 4294967295. */
  seed:           number
}

/** The centre frequencies of the equaliser bands, in hertz: a low shelf, three peaks and a high shelf. */
export const EQUALISER_BANDS_HZ = [120, 500, 1500, 4000, 9000] as const

/** The pronunciations of version 1. The code is also the espeak-ng voice name. */
export type VoiceLanguage = 'en-gb' | 'en-us' | 'pt-br' | 'es' | 'fr-fr' | 'it' | 'hi' | 'zh' | 'ja'

/** One voice of the blend and its weight. */
export interface BlendEntry {
  /** The voice name, such as `bf_emma`. */
  voice:  string
  /** Its weight, more than 0. voigic normalises the weights to a sum of 1. */
  weight: number
}

/** The engine that a recipe speaks with. */
export interface EngineRef {
  /** The engine id: `kokoro` in versions 1 and 2, `parler-tts` in version 3. */
  id:          'kokoro' | 'parler-tts'
  /** The engine version: `1.0` for Kokoro, `mini-1` for Parler-TTS. */
  version:     '1.0' | 'mini-1'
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
  /** A melody that the pitch follows, applied with the pitch shift. */
  melody?:           Melody
}

/** The scales that melody notes come from. */
export type MusicalScale = 'chromatic' | 'major' | 'minor' | 'pentatonic' | 'blues'

/**
 * A melody that the pitch of the voice follows: notes from a seed (`notes`), or the pitch line of
 * another voice that speaks the same text (`voice`). The notes are relative to the voice's own
 * middle pitch, so the voice keeps its register.
 */
export interface Melody {
  /** Where the melody comes from. */
  source:          'notes' | 'voice'
  /** How far the pitch moves to the melody, from 0 (not at all) to 100 (exactly on it). */
  amount:          number
  /** The time that the pitch takes to slide to a new note, from 0 to 200 ms. */
  glideMs:         number
  /** Notes only: the seed of the note sequence, a whole number from 0 to 4294967295. */
  seed?:           number
  /** Notes only: the scale of the notes. */
  scale?:          MusicalScale
  /** Notes only: the span of the notes in semitones, from 1 to 24, centred on the voice. */
  rangeSemitones?: number
  /** Notes only: how many notes come each second, from 0.5 to 12. */
  notesPerSecond?: number
  /** Voice only: the Kokoro voice whose pitch line the melody takes, such as `am_michael`. */
  voice?:          string
  /** Voice only: how much of that pitch line's movement the melody keeps, from 0 to 300 %. */
  depth?:          number
}

/**
 * A voice recipe: the JSON file that fixes a voice completely. `voigic.voice/1` has no
 * transformers, `voigic.voice/2` has them.
 */
export interface VoiceRecipe {
  /** {@link VOICE_RECIPE_FORMAT}, or {@link VOICE_RECIPE_FORMAT_V2} when the recipe has transformers. */
  format:          typeof VOICE_RECIPE_FORMAT | typeof VOICE_RECIPE_FORMAT_V2 | typeof VOICE_RECIPE_FORMAT_V3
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
  /** The Parler-TTS voice: only version 3 has it. */
  parler?:         ParlerVoice
}
