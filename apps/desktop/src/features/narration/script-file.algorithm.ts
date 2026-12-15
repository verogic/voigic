/**
 * True when a script file is Markdown.
 *
 * @param path - The file path.
 * @returns Whether it ends with `.md` or `.markdown`.
 */
export function isMarkdownPath (path: string): boolean {
  return /\.(?:md|markdown)$/i.test(path)
}

/**
 * The file name of a path without its folder and its extension.
 *
 * @param path - A Windows or POSIX path.
 * @returns The name, such as `intro` for `C:\videos\intro.md`.
 */
export function fileStem (path: string): string {
  const name = path.split(/[\\/]/).pop() ?? path
  const dot = name.lastIndexOf('.')

  return dot > 0 ? name.slice(0, dot) : name
}

/**
 * The folder of a path.
 *
 * @param path - A Windows or POSIX path.
 * @returns The folder, or an empty text when the path has none.
 */
export function folderOf (path: string): string {
  const cut = Math.max(path.lastIndexOf('\\'), path.lastIndexOf('/'))

  return cut > 0 ? path.slice(0, cut) : ''
}

/**
 * A time in seconds as minutes and seconds, such as `1:05.3`.
 *
 * @param seconds - The time.
 * @returns The text.
 */
export function clockTime (seconds: number): string {
  const tenths = Math.round(seconds * 10)
  const minutes = Math.floor(tenths / 600)
  const rest = (tenths % 600) / 10

  return `${minutes}:${rest.toFixed(1).padStart(4, '0')}`
}
