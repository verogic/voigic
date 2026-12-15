/**
 * Turns base64 text into bytes.
 *
 * @param text - The base64 text.
 * @returns The bytes.
 */
export function bytesFromBase64 (text: string): ArrayBuffer {
  const binary = atob(text)
  const bytes = new Uint8Array(binary.length)
  for (let i = 0; i < binary.length; i++) bytes[i] = binary.codePointAt(i) ?? 0

  return bytes.buffer
}
