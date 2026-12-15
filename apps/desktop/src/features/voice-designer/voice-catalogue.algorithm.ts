import type { VoiceLanguage } from '@voigic/recipe-format'

/** The accent of a Kokoro voice, from the first letter of its name. */
export type VoiceAccent = 'a' | 'b' | 'e' | 'f' | 'h' | 'i' | 'j' | 'p' | 'z'

/** A Kokoro voice, described from its name, such as `bf_emma`. */
export interface VoiceInfo {
  /** The voice name in the voices file. */
  id:       string
  /** The name to show, such as `Emma`. */
  name:     string
  /** The accent code. */
  accent:   VoiceAccent | null
  /** The pronunciation that the voice was made for, or `null` when voigic does not speak its accent. */
  language: VoiceLanguage | null
  /** `female`, `male`, or `null` when the name does not say. */
  gender:   'female' | 'male' | null
}

/** The pronunciation for each accent that voigic speaks. */
const LANGUAGE_OF: Partial<Record<VoiceAccent, VoiceLanguage>> = { a: 'en-us', b: 'en-gb', p: 'pt-br', e: 'es', f: 'fr-fr', i: 'it', h: 'hi', z: 'zh', j: 'ja' }

/** The order of the accents in lists: the languages that voigic speaks first. */
const ACCENT_ORDER: readonly string[] = ['b', 'a', 'p', 'e', 'f', 'i', 'h', 'z', 'j']

/**
 * Describes a Kokoro voice from its name: `<accent><gender>_<name>`.
 *
 * @param id - The voice name, such as `bf_emma`.
 * @returns The description.
 */
export function describeVoice (id: string): VoiceInfo {
  const match = /^([a-z])([fm])_(.+)$/.exec(id)
  if (match === null) return { id, name: id, accent: null, language: null, gender: null }
  const [, accentLetter, genderLetter, rest] = match
  const accent = ACCENT_ORDER.includes(accentLetter) ? accentLetter as VoiceAccent : null

  return {
    id,
    name:     rest.charAt(0).toUpperCase() + rest.slice(1),
    accent,
    language: accent === null ? null : LANGUAGE_OF[accent] ?? null,
    gender:   genderLetter === 'f' ? 'female' : 'male',
  }
}

/**
 * Describes every voice and sorts them: the accents that voigic speaks first, then the others,
 * each by name.
 *
 * @param ids - The voice names of the voices file.
 * @returns The voices, sorted.
 */
export function voiceCatalogue (ids: readonly string[]): VoiceInfo[] {
  const rank = (voice: VoiceInfo): number => voice.accent === null ? ACCENT_ORDER.length : ACCENT_ORDER.indexOf(voice.accent)

  return ids.map((id) => describeVoice(id)).sort((a, b) => rank(a) - rank(b) || a.name.localeCompare(b.name))
}
