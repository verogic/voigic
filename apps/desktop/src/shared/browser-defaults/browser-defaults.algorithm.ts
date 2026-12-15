/** A key press, as far as the browser's own shortcuts need it. */
export interface KeyChord {
  key:      string
  ctrlKey:  boolean
  metaKey:  boolean
  altKey:   boolean
  shiftKey: boolean
}

/**
 * Ctrl (⌘) keys the web view answers itself: reload, print, view source, find, find again, downloads, history, new
 * window, and the browser zoom. voigic has no find of its own, so Ctrl+F is blocked too. Ctrl+O and Ctrl+S are left to
 * the app: its own menu opens and saves recipes.
 */
const CTRL_KEYS = new Set(['r', 'p', 'u', 'f', 'g', 'j', 'h', 'n', '+', '=', '-', '0'])

/** Ctrl+Shift (⌘⇧) keys that open the developer tools. */
const DEV_TOOLS_KEYS = new Set(['i', 'j', 'c'])

/** Keys alone that the web view answers itself: find again, reload, caret browsing, back and forward. */
const PLAIN_KEYS = new Set(['F3', 'F5', 'F7', 'BrowserBack', 'BrowserForward', 'BrowserRefresh'])

/**
 * Whether a key press would make the web view act as a browser (reload, print, go back, open
 * the developer tools) in place of the app. Copy, paste, undo and select all stay.
 *
 * @param event - The key press.
 * @param devTools - Whether the developer tools may open (a development build).
 * @returns `true` when the key press must not reach the web view.
 */
export function isBrowserShortcut (event: KeyChord, devTools: boolean): boolean {
  const key = event.key.length === 1 ? event.key.toLowerCase() : event.key
  if (PLAIN_KEYS.has(key)) return true
  if (key === 'F12') return !devTools
  if (event.altKey && (key === 'ArrowLeft' || key === 'ArrowRight')) return true
  if (!(event.ctrlKey || event.metaKey)) return false
  if (event.shiftKey && DEV_TOOLS_KEYS.has(key)) return !devTools

  return CTRL_KEYS.has(key)
}
