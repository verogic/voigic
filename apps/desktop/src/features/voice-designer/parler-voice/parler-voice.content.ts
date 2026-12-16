import type { ParlerStep, ParlerVoice } from '@voigic/recipe-format'

/** The five Parler-TTS controls with steps. */
export type ParlerControl = keyof Pick<ParlerVoice, 'pitch' | 'rate' | 'expressiveness' | 'reverberation' | 'clarity'>

/** One control: its label, and the words of its steps from -3 to 3, as the model learned them. */
export interface ParlerControlContent {
  label: string
  steps: readonly [string, string, string, string, string, string, string]
}

/** The controls, in the order the panel shows them. */
export const PARLER_CONTROLS: Readonly<Record<ParlerControl, ParlerControlContent>> = {
  pitch:          { label: 'Pitch', steps: ['Very low', 'Quite low', 'Slightly low', 'Moderate', 'Slightly high', 'Quite high', 'Very high'] },
  rate:           { label: 'Speaking rate', steps: ['Very slow', 'Quite slow', 'Slightly slow', 'Moderate', 'Slightly fast', 'Quite fast', 'Very fast'] },
  expressiveness: { label: 'Expressiveness', steps: ['Very monotone', 'Quite monotone', 'Slightly monotone', 'Moderate', 'Slightly expressive', 'Quite expressive', 'Very expressive'] },
  reverberation:  { label: 'Room', steps: ['Very roomy', 'Quite roomy', 'Slightly roomy', 'Moderate', 'Slightly confined', 'Quite confined', 'Very confined'] },
  clarity:        { label: 'Audio', steps: ['Very noisy', 'Quite noisy', 'Slightly noisy', 'Moderate ambient sound', 'Slightly clear', 'Quite clear', 'Very clear'] },
}

/**
 * The word of a step.
 *
 * @param control - The control.
 * @param step - The step, from -3 to 3.
 * @returns The word, such as `Quite fast`.
 */
export function stepWord (control: ParlerControl, step: ParlerStep): string {
  return PARLER_CONTROLS[control].steps[step + 3]
}

/** The panel's copy. */
export const PARLER_VOICE_CONTENT = {
  experimental:    'Parler-TTS is experimental. It makes a voice from a description, in English only.',
  slowWithoutGpu:  'Parler-TTS runs on the processor here, about 7 times slower than real time. Install the DirectML runtime to use the graphics card.',
  speakerLabel:    'Speaker',
  speakerHint:     'A named speaker keeps the voice the same from sentence to sentence.',
  noSpeaker:       'No named speaker',
  noSpeakerDetail: 'A new voice from the description',
  genderLabel:     'Voice',
  female:          'Female',
  male:            'Male',
  seedLabel:       'Seed',
  seedHint:        'The same seed and text give the same speech.',
  newSeed:         'New seed',
} as const
