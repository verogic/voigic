/** A sound that plays. */
export interface Playback {
  /** Stops the sound. */
  stop:  () => void
  /** Settles when the sound ends or stops. */
  ended: Promise<void>
}

let context: AudioContext | null = null
let current: Playback | null = null

/**
 * Plays a WAV file through the default audio output. A new sound stops the one before it.
 *
 * @param wav - The file's bytes.
 * @returns The playback.
 * @throws When the bytes are not audio that the web view can decode.
 */
export async function playWav (wav: ArrayBuffer): Promise<Playback> {
  context ??= new AudioContext()
  if (context.state === 'suspended') await context.resume()
  const audio = await context.decodeAudioData(structuredClone(wav))
  current?.stop()
  const source = context.createBufferSource()
  source.buffer = audio
  source.connect(context.destination)
  const ended = new Promise<void>((resolve) => {
    source.addEventListener('ended', () => { resolve() })
  })
  source.start()
  const playback: Playback = {
    stop: () => {
      try {
        source.stop()
      } catch {
        // It ended already.
      }
    },
    ended,
  }
  current = playback

  return playback
}

/** Stops the sound that plays, if any. */
export function stopPlayback (): void {
  current?.stop()
  current = null
}
