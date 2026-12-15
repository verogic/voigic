/**
 * A size in megabytes for people, with one decimal.
 *
 * @param bytes - The size in bytes.
 * @returns For example `325.5 MB`.
 */
export function megabytes (bytes: number): string {
  return `${(bytes / 1_000_000).toFixed(1)} MB`
}

/**
 * The part of a file that is done, in whole percent from 0 to 100.
 *
 * @param done - The bytes done.
 * @param total - The size of the file.
 * @returns The percent.
 */
export function percentDone (done: number, total: number): number {
  return total <= 0 ? 0 : Math.min(100, Math.max(0, Math.floor(done / total * 100)))
}
