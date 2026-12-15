import { themeAttributes } from '@verogic/react'

import { THEME } from './theme.config'

/**
 * Themes `<html>`, so that menus, dialogs and toasts in portals follow the theme too, and keeps the
 * colour scheme in step with the system.
 *
 * @param root - The element to theme, usually `document.documentElement`.
 */
export function applyTheme (root: HTMLElement): void {
  const dark = globalThis.matchMedia('(prefers-color-scheme: dark)')
  const apply = (): void => {
    const attributes = themeAttributes({ ...THEME, scheme: dark.matches ? 'dark' : 'light' })
    root.className = attributes.className
    for (const name of ['data-product', 'data-hue'] as const) {
      const value = attributes[name]
      root.toggleAttribute(name, value !== undefined)
      if (value !== undefined) root.setAttribute(name, value)
    }
  }
  apply()
  dark.addEventListener('change', apply)
}
