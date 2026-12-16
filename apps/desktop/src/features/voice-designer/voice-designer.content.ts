import type { VoiceLanguage } from '@voigic/recipe-format'

import type { VoiceAccent } from './voice-catalogue.algorithm'

/** The words of the voice designer. */
export const VOICE_DESIGNER_CONTENT = {
  untitled:        'Untitled',
  surprise:        'Surprise me',
  engineLabel:     'Engine',
  engineKokoro:    'Kokoro',
  engineParler:    'Parler-TTS (experimental)',
  voicesLabel:     'Voices',
  designLabel:     'Voice',
  filterLabel:     'Show voices',
  filterBlend:     'In the blend',
  filterAll:       'All',
  emptyBlendTitle: 'No voice in the blend yet',
  emptyBlendText:  'Move a slider to add a voice, or choose Surprise me.',
  weightLabel:     (name: string) => `Weight of ${name}`,
  share:           (percent: number) => `${percent} %`,
  out:             'off',
  tabVoice:        'Voice',
  tabCompare:      'Compare',
  tabTransformers: 'Transformers',
  tabDescribe:     'Describe',
  tabRecipe:       'Recipe',
  languageLabel:   'Pronunciation',
  speedLabel:      'Speed',
  speedValue:      (speed: number) => `${speed.toFixed(2)}×`,
  blendLabel:      'Blend',
  sentenceLabel:   'Test sentence',
  sentence:        'Give your videos a consistent, original voice that runs on your own computer.',
  play:            'Play',
  stop:            'Stop',
  speaking:        'Speaking…',
  subtitle:        (voices: number, language: string, speed: string) => `${voices} ${voices === 1 ? 'voice' : 'voices'} · ${language} · ${speed}`,
  compareIntro:    'Keep two versions, then play both on the same sentence.',
  keepAs:          (slot: string) => `Keep as ${slot}`,
  playSlot:        (slot: string) => `Play ${slot}`,
  applySlot:       (slot: string) => `Use ${slot}`,
  emptySlot:       'Nothing kept yet',
  recipeFile:      'File',
  recipeNoFile:    'Not saved to a file yet',
  modelSha:        'Model sha256',
  engine:          'Engine',
  savedToast:      (file: string) => `Saved ${file}`,
  openedToast:     (name: string) => `Opened ${name}`,
  speakFailed:     'voigic could not speak this text',
  saveFailed:      'voigic could not save the recipe',
  openFailed:      'voigic could not open the recipe',
  needBlend:       'Add a voice to the blend first.',
} as const

/** The names of the pronunciations that voigic speaks. */
export const LANGUAGE_NAMES: Record<VoiceLanguage, string> = {
  'en-gb': 'British English',
  'en-us': 'American English',
  'pt-br': 'Brazilian Portuguese',
  'es':    'Spanish',
  'fr-fr': 'French',
  'it':    'Italian',
  'hi':    'Hindi',
  'zh':    'Mandarin Chinese',
  'ja':    'Japanese',
}

/** The short names of the pronunciations, for segmented controls. */
export const LANGUAGE_SHORT_NAMES: Record<VoiceLanguage, string> = {
  'en-gb': 'British',
  'en-us': 'American',
  'pt-br': 'Portuguese',
  'es':    'Spanish',
  'fr-fr': 'French',
  'it':    'Italian',
  'hi':    'Hindi',
  'zh':    'Mandarin',
  'ja':    'Japanese',
}

/** The names of the accents of Kokoro's voices. */
export const ACCENT_NAMES: Record<VoiceAccent, string> = {
  a: 'American English',
  b: 'British English',
  e: 'Spanish',
  f: 'French',
  h: 'Hindi',
  i: 'Italian',
  j: 'Japanese',
  p: 'Brazilian Portuguese',
  z: 'Mandarin',
}

/** The words for the voices' genders. */
export const GENDER_NAMES = { female: 'female', male: 'male' } as const
