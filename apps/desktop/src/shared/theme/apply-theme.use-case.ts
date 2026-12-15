import { themeAttributes } from '@verogic/react'

import { setWindowTheme } from '../../integrations/tauri-core'
import { THEME } from './theme.config'
import { readThemePreference, writeThemePreference, type ThemePreference } from './theme-preference.store'

const systemDark = (): MediaQueryList => globalThis.matchMedia('(prefers-color-scheme: dark)')

let themedRoot: HTMLElement | null = null
let preference: ThemePreference = 'system'

/** Puts the theme attributes of the current choice on the themed root. */
function paint (): void {
  if (themedRoot === null) return
  const scheme = preference === 'system' ? (systemDark().matches ? 'dark' : 'light') : preference
  const attributes = themeAttributes({ ...THEME, scheme })
  themedRoot.className = attributes.className
  for (const name of ['data-product', 'data-hue'] as const) {
    const value = attributes[name]
    themedRoot.toggleAttribute(name, value !== undefined)
    if (value !== undefined) themedRoot.setAttribute(name, value)
  }
}

/**
 * Themes `<html>`, so that menus, dialogs and toasts in portals follow the theme too. It uses the
 * theme that the user chose last, and follows the system while that choice is `system`.
 *
 * @param root - The element to theme, usually `document.documentElement`.
 */
export function applyTheme (root: HTMLElement): void {
  themedRoot = root
  preference = readThemePreference()
  void setWindowTheme(preference)
  paint()
  systemDark().addEventListener('change', paint)
}

/**
 * Gives the window the theme that the user chose, keeps the choice and themes the window frame.
 *
 * @param choice - The new theme.
 */
export function chooseTheme (choice: ThemePreference): void {
  preference = choice
  writeThemePreference(choice)
  void setWindowTheme(choice)
  paint()
}

/**
 * Tells which theme the user chose.
 *
 * @returns The current choice.
 */
export function currentTheme (): ThemePreference {
  return preference
}
