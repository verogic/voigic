import type { VoiceLanguage } from '@voigic/recipe-format'

import { describeVoice } from './voice-catalogue.algorithm'
import type { VoiceBlend } from './voice-blend.algorithm'

/**
 * A random blend of 2 or 3 voices of one pronunciation, for exploration ("Surprise me"). The
 * weights run from 0.2 to 1 in steps of 0.05.
 *
 * @param voices - The voice names of the voices file.
 * @param language - The pronunciation whose voices to pick.
 * @param random - A source of numbers from 0 (included) to 1 (excluded), such as `Math.random`.
 * @returns The blend. It is empty when no voice has that pronunciation.
 */
export function surpriseBlend (voices: readonly string[], language: VoiceLanguage, random: () => number): VoiceBlend {
  const pool = voices.filter((voice) => describeVoice(voice).language === language)
  const count = Math.min(pool.length, 2 + Math.floor(random() * 2))
  const picked: string[] = []
  while (picked.length < count) {
    const left = pool.filter((voice) => !picked.includes(voice))
    const index = Math.floor(random() * left.length)
    picked.push(left[Math.min(left.length - 1, index)])
  }

  return Object.fromEntries(picked.map((voice) => [voice, Math.round((0.2 + random() * 0.8) * 20) / 20]))
}
