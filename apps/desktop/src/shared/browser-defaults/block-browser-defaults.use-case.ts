import { isBrowserShortcut } from './browser-defaults.algorithm'

/** The mouse buttons for back and forward. */
const HISTORY_BUTTONS = new Set([3, 4])

/**
 * Stops the web view from acting as a browser in this window: its right-click menu (text fields show
 * the app's own menu, `TextFieldMenu`), its own shortcuts (reload, print, find, zoom, go back), Ctrl and the wheel, dropped files, and the mouse's back and
 * forward buttons. The app's own shortcuts still run.
 *
 * @param devTools - Whether F12 and Ctrl+Shift+I may still open the developer tools.
 */
export function blockBrowserDefaults (devTools: boolean): void {
  globalThis.addEventListener('contextmenu', (event) => {
    event.preventDefault()
  })
  globalThis.addEventListener('keydown', (event) => {
    if (isBrowserShortcut(event, devTools)) event.preventDefault()
  })
  // Ctrl and the mouse wheel zoom the page in a browser.
  globalThis.addEventListener('wheel', (event) => {
    if (event.ctrlKey) event.preventDefault()
  }, { passive: false })
  // A file dropped outside a drop zone must not open in the web view.
  for (const type of ['dragover', 'drop'] as const) {
    globalThis.addEventListener(type, (event) => {
      event.preventDefault()
    })
  }
  for (const type of ['mouseup', 'auxclick'] as const) {
    globalThis.addEventListener(type, (event) => {
      if (HISTORY_BUTTONS.has(event.button)) event.preventDefault()
    })
  }
}
