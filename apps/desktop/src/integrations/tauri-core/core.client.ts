import { invoke, isTauri } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { open, save } from '@tauri-apps/plugin-dialog'

import type { InstallProgress, MenuCommand, NarrationProgress } from './core-payloads.contract'

/** A stand-in for the Rust side, for a page that runs in a plain browser during development. */
export interface BrowserCore {
  call: (command: string, args?: Record<string, unknown>) => Promise<unknown>
}

let browserCore: Promise<BrowserCore> | null = null

/**
 * The stand-in core of a development page in a plain browser. A release build has none.
 *
 * @returns The stand-in.
 * @throws When the page runs outside the voigic window in a release build.
 */
async function loadStandIn (): Promise<BrowserCore> {
  const module = await import('../../testing/browser-core.fixture')

  return module.browserCore
}

/**
 * The stand-in core, loaded once.
 *
 * @returns The stand-in.
 * @throws When the page runs outside the voigic window in a release build.
 */
async function standIn (): Promise<BrowserCore> {
  if (!import.meta.env.DEV) throw new Error('voigic runs in its own window')
  browserCore ??= loadStandIn()

  return await browserCore
}

/**
 * Calls a command of the voigic core (the Rust side of the window).
 *
 * @param command - The command name, as the core registers it.
 * @param args - The command arguments, with camelCase keys.
 * @returns What the command returns.
 * @throws The core's error message, as a string, when the command fails.
 */
export async function callCore<T> (command: string, args?: Record<string, unknown>): Promise<T> {
  if (isTauri()) return await invoke<T>(command, args)
  const core = await standIn()

  return await core.call(command, args) as T
}

/**
 * Calls a command that answers with raw bytes, such as a WAV file.
 *
 * @param command - The command name.
 * @param args - The command arguments, with camelCase keys.
 * @returns The bytes.
 * @throws The core's error message, as a string, when the command fails.
 */
export async function callCoreBytes (command: string, args?: Record<string, unknown>): Promise<ArrayBuffer> {
  return await callCore<ArrayBuffer>(command, args)
}

/**
 * Listens to the progress of installations.
 *
 * @param onProgress - Called with each progress event.
 * @returns A function that stops listening.
 */
export async function onInstallProgress (onProgress: (progress: InstallProgress) => void): Promise<UnlistenFn> {
  if (!isTauri()) return () => {}

  return await listen<InstallProgress>('install-progress', ({ payload }) => { onProgress(payload) })
}

/**
 * Listens to the native menu items that the window answers.
 *
 * @param onCommand - Called with the item's id.
 * @returns A function that stops listening.
 */
export async function onMenuCommand (onCommand: (command: MenuCommand) => void): Promise<UnlistenFn> {
  if (!isTauri()) return () => {}

  return await listen<MenuCommand>('menu-command', ({ payload }) => { onCommand(payload) })
}

/**
 * Takes the recipe files that the system asked voigic to open (a double-click, "Open with"), which
 * wait until the window is ready. Each file is given once.
 *
 * @returns The paths, oldest first. In a browser there are none.
 */
export async function takeLaunchFiles (): Promise<string[]> {
  return isTauri() ? await invoke<string[]>('take_launch_files') : []
}

/**
 * Listens to recipe files that the system asks the open window to open.
 *
 * @param onFiles - Called with the paths, oldest first.
 * @returns A function that stops listening.
 */
export async function onLaunchFiles (onFiles: (paths: string[]) => void): Promise<UnlistenFn> {
  if (!isTauri()) return () => {}

  return await listen('launch-files', () => { void takeLaunchFiles().then(onFiles) })
}

/**
 * Listens to files that the user drops on the window. The web view never opens them.
 *
 * @param onFiles - Called with the paths of the dropped files.
 * @returns A function that stops listening.
 */
export async function onFilesDropped (onFiles: (paths: string[]) => void): Promise<UnlistenFn> {
  if (!isTauri()) return () => {}

  return await getCurrentWebview().onDragDropEvent((event) => {
    if (event.payload.type === 'drop') onFiles(event.payload.paths)
  })
}

/**
 * Listens to the progress of a narration.
 *
 * @param onProgress - Called before each block.
 * @returns A function that stops listening.
 */
export async function onNarrationProgress (onProgress: (progress: NarrationProgress) => void): Promise<UnlistenFn> {
  if (!isTauri()) return () => {}

  return await listen<NarrationProgress>('narration-progress', ({ payload }) => { onProgress(payload) })
}

/** The file filter of voice recipes in the open dialog: `.voigic`, and `.json` for older recipes. */
const RECIPE_OPEN_FILTER = [{ name: 'voigic voice recipe', extensions: ['voigic', 'json'] }]

/** The file filter of voice recipes in the save dialog. */
const RECIPE_SAVE_FILTER = [{ name: 'voigic voice recipe', extensions: ['voigic'] }]

/**
 * Gives the native window frame a light or a dark theme, or the system's theme.
 *
 * @param theme - `light`, `dark`, or `system` to follow the system.
 */
export async function setWindowTheme (theme: 'system' | 'light' | 'dark'): Promise<void> {
  if (isTauri()) await getCurrentWindow().setTheme(theme === 'system' ? null : theme)
}

/**
 * Sets the window title. In a browser it sets the page title.
 *
 * @param title - The new title.
 */
export async function setWindowTitle (title: string): Promise<void> {
  if (isTauri()) await getCurrentWindow().setTitle(title)
  else document.title = title
}

/**
 * Asks the user for a voice recipe to open.
 *
 * @returns The path, or `null` when the user cancelled.
 */
export async function pickRecipeToOpen (): Promise<string | null> {
  return isTauri() ? (await open({ multiple: false, directory: false, filters: RECIPE_OPEN_FILTER })) : null
}

/**
 * Asks the user where to save a voice recipe.
 *
 * @param suggestedName - The file name to suggest.
 * @returns The path, or `null` when the user cancelled.
 */
export async function pickRecipeToSave (suggestedName: string): Promise<string | null> {
  return isTauri() ? (await save({ defaultPath: suggestedName, filters: RECIPE_SAVE_FILTER })) : null
}

/**
 * Asks the user for a folder, such as one that holds files they downloaded already.
 *
 * @param title - The dialog's title.
 * @returns The path, or `null` when the user cancelled.
 */
export async function pickFolder (title: string): Promise<string | null> {
  return isTauri() ? (await open({ multiple: false, directory: true, title })) : null
}

/** The file filters of scripts and pronunciation lists. */
const SCRIPT_FILTER = [{ name: 'Script', extensions: ['txt', 'md'] }]
const PRONUNCIATIONS_FILTER = [{ name: 'voigic pronunciation list', extensions: ['json'] }]

/**
 * Asks the user for a script to open.
 *
 * @returns The path, or `null` when the user cancelled.
 */
export async function pickScriptToOpen (): Promise<string | null> {
  return isTauri() ? (await open({ multiple: false, directory: false, filters: SCRIPT_FILTER })) : null
}

/**
 * Asks the user for a pronunciation list to open.
 *
 * @returns The path, or `null` when the user cancelled.
 */
export async function pickPronunciationsToOpen (): Promise<string | null> {
  return isTauri() ? (await open({ multiple: false, directory: false, filters: PRONUNCIATIONS_FILTER })) : null
}

/**
 * Asks the user where to save a pronunciation list.
 *
 * @param suggestedName - The file name to suggest.
 * @returns The path, or `null` when the user cancelled.
 */
export async function pickPronunciationsToSave (suggestedName: string): Promise<string | null> {
  return isTauri() ? (await save({ defaultPath: suggestedName, filters: PRONUNCIATIONS_FILTER })) : null
}
