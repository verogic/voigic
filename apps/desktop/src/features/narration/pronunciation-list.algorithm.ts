import type { Pronunciation, PronunciationList } from '../../integrations/tauri-core'

/** The `format` of a pronunciation list file. */
export const PRONUNCIATIONS_FORMAT = 'voigic.pronunciations/1'

/**
 * The list that the core gets: rows with an empty word or an empty "say as" are left out.
 *
 * @param entries - The rows of the editor.
 * @returns The pronunciation list.
 */
export function pronunciationList (entries: readonly Pronunciation[]): PronunciationList {
  return {
    format:  PRONUNCIATIONS_FORMAT,
    entries: entries
      .map((entry) => ({ word: entry.word.trim(), say: entry.say.trim() }))
      .filter((entry) => entry.word !== '' && entry.say !== ''),
  }
}

/**
 * Reads the rows of a pronunciation list file.
 *
 * @param json - The file text.
 * @returns The rows.
 * @throws When the text is not a pronunciation list.
 */
export function entriesFromJson (json: string): Pronunciation[] {
  const value = JSON.parse(json) as Partial<PronunciationList>
  if (value.format !== PRONUNCIATIONS_FORMAT || !Array.isArray(value.entries)) {
    throw new Error(`this file is not a ${PRONUNCIATIONS_FORMAT} list`)
  }

  return value.entries.map((entry) => ({ word: entry.word, say: entry.say }))
}

/**
 * True when "say as" is IPA (between slashes), not a respelling.
 *
 * @param say - The "say as" text.
 * @returns Whether it is IPA.
 */
export function isIpa (say: string): boolean {
  const trimmed = say.trim()

  return trimmed.length > 2 && trimmed.startsWith('/') && trimmed.endsWith('/')
}
