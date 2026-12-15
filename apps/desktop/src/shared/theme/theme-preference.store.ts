/** How the window picks its colours: as the system does, or always light or dark. */
export type ThemePreference = 'system' | 'light' | 'dark'

const STORAGE_KEY = 'voigic.theme'

/**
 * Reads the theme that the user chose last.
 *
 * @returns The stored choice, or `system` when there is none.
 */
export function readThemePreference (): ThemePreference {
  const stored = localStorage.getItem(STORAGE_KEY)

  return stored === 'light' || stored === 'dark' ? stored : 'system'
}

/**
 * Keeps the theme that the user chose, for the next start.
 *
 * @param preference - The choice.
 */
export function writeThemePreference (preference: ThemePreference): void {
  localStorage.setItem(STORAGE_KEY, preference)
}
