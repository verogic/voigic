/** The extensions of voice recipe files: `voigic`, and `json` for recipes saved before voigic had its own extension. */
export const RECIPE_EXTENSIONS = ['voigic', 'json'] as const

/** The extension of the recipes that voigic saves. */
export const RECIPE_EXTENSION = 'voigic'

/**
 * Whether a path names a voice recipe file.
 *
 * @param path - The path.
 * @returns `true` for a `.voigic` or a `.json` file.
 */
export function isRecipeFile (path: string): boolean {
  const extension = /\.([^.\\/]+)$/.exec(path)?.[1].toLowerCase()

  return RECIPE_EXTENSIONS.some((known) => known === extension)
}

/**
 * The recipe's name that a file name gives: the name without its recipe extension.
 *
 * @param fileName - The file's name, such as `narrator.voigic`.
 * @returns The name, such as `narrator`.
 */
export function recipeNameOfFile (fileName: string): string {
  return fileName.replace(/\.(?:voigic|json)$/i, '')
}
