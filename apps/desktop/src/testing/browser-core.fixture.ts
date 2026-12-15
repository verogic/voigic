import type { BrowserCore } from '../integrations/tauri-core'

/**
 * A stand-in for the Rust side of the window, for `npm run start` in a plain browser. It answers
 * the commands with fixed data and a tone in place of speech, so the screens can be looked at
 * without the model. Release builds never load this file.
 */

/** The voice names of Kokoro v1.0. */
const VOICES = [
  'af_alloy', 'af_aoede', 'af_bella', 'af_heart', 'af_jessica', 'af_kore', 'af_nicole', 'af_nova', 'af_river',
  'af_sarah', 'af_sky', 'am_adam', 'am_echo', 'am_eric', 'am_fenrir', 'am_liam', 'am_michael', 'am_onyx', 'am_puck',
  'am_santa', 'bf_alice', 'bf_emma', 'bf_isabella', 'bf_lily', 'bm_daniel', 'bm_fable', 'bm_george', 'bm_lewis',
  'ef_dora', 'em_alex', 'em_santa', 'ff_siwis', 'hf_alpha', 'hf_beta', 'hm_omega', 'hm_psi', 'if_sara', 'im_nicola',
  'jf_alpha', 'jf_gongitsune', 'jf_nebula', 'jf_tebukuro', 'jm_kumo', 'pf_dora', 'pm_alex', 'pm_santa', 'zf_xiaobei',
  'zf_xiaoni', 'zf_xiaoxiao', 'zf_xiaoyi', 'zm_yunjian', 'zm_yunxi', 'zm_yunxia', 'zm_yunyang',
]

const MODEL_SHA256 = '7d5df8ecf7d4b1878015a32686053fd0eebe2bc377234608764cc0ef3636a6c5'

const installed = new Set<string>(['kokoro'])

/**
 * A short tone as a 16-bit PCM WAV file at 24 kHz.
 *
 * @param seconds - The length.
 * @returns The file's bytes.
 */
function toneWav (seconds: number): ArrayBuffer {
  const rate = 24_000
  const count = Math.round(seconds * rate)
  const buffer = new ArrayBuffer(44 + count * 2)
  const view = new DataView(buffer)
  const text = (offset: number, value: string): void => {
    for (let i = 0; i < value.length; i++) view.setUint8(offset + i, value.codePointAt(i) ?? 0)
  }
  text(0, 'RIFF')
  view.setUint32(4, 36 + count * 2, true)
  text(8, 'WAVE')
  text(12, 'fmt ')
  view.setUint32(16, 16, true)
  view.setUint16(20, 1, true)
  view.setUint16(22, 1, true)
  view.setUint32(24, rate, true)
  view.setUint32(28, rate * 2, true)
  view.setUint16(32, 2, true)
  view.setUint16(34, 16, true)
  text(36, 'data')
  view.setUint32(40, count * 2, true)
  for (let i = 0; i < count; i++) {
    const fade = Math.min(1, i / 2400, (count - i) / 2400)
    view.setInt16(44 + i * 2, Math.round(Math.sin(2 * Math.PI * 220 * i / rate) * 8000 * fade), true)
  }

  return buffer
}

function plan (runtime: string, title: string, version: string, licence: string, files: Array<[string, number]>) {
  return {
    runtime,
    title,
    version,
    licence,
    licenceUrl:         'https://example.org/licence',
    requiresAcceptance: false,
    source:             'https://github.com/example/release',
    files:              files.map(([name, sizeBytes]) => ({ name, url: `https://github.com/example/${name}`, sha256: '0'.repeat(64), sizeBytes })),
    sizeBytes:          files.reduce((sum, [, size]) => sum + size, 0),
    platform:           'windows-x86_64',
    folder:             `C:\\Users\\you\\.voigic\\runtimes\\${runtime}\\${version}`,
    command:            `voigic install ${runtime} --yes`,
    otherCommands:      runtime === 'espeak-ng' ? ['winget install --id eSpeak-NG.eSpeak-NG --version 1.52.0'] : [],
    needsAdmin:         false,
    packageCommands:    [],
  }
}

function report () {
  const runtimes = [
    ['kokoro', 'Kokoro v1.0 model and voices'],
    ['onnxruntime', 'ONNX Runtime'],
    ['espeak-ng', 'espeak-ng'],
  ].map(([runtime, title]) => ({
    runtime,
    title,
    found:   installed.has(runtime),
    path:    installed.has(runtime) ? `C:\\Users\\you\\.voigic\\runtimes\\${runtime}` : null,
    origin:  installed.has(runtime) ? 'managed' : null,
    version: null,
    command: `voigic install ${runtime} --yes`,
  }))
  const missing = runtimes.filter((status) => !status.found).map((status) => status.runtime)

  return {
    ready: missing.length === 0,
    missing,
    runtimes,
    plans: [
      plan('espeak-ng', 'espeak-ng', '1.52.0', 'GPL-3.0-or-later', [['espeak-ng.msi', 12_765_862]]),
      plan('kokoro', 'Kokoro v1.0 model and voices', '1.0', 'Apache-2.0', [['kokoro-v1.0.onnx', 325_532_387], ['voices-v1.0.bin', 28_214_398]]),
      plan('onnxruntime', 'ONNX Runtime', '1.32.0', 'MIT', [['onnxruntime-win-x64-1.32.0.zip', 96_945_131]]),
    ],
  }
}

const SAMPLE_SCRIPT = 'Meet pargic.\n\npargic turns a folder of photos into a story. [0.5s] It runs on your own computer.\n'

/**
 * A narration summary with made-up times: two seconds for each sentence.
 *
 * @param script - The script text.
 * @returns The summary, as the core gives it.
 */
function narrationSummary (script: string): unknown {
  const paragraphs = script.split(/\n\s*\n/).map((text) => text.replaceAll(/\[[\d.]+\s*s\]/g, '').replaceAll(/\s+/g, ' ').trim()).filter((text) => text !== '')
  let time = 0
  const blocks = paragraphs.map((text, index) => {
    const sentences = text.split(/(?<=[.!?])\s+/).length
    const start = time
    time += sentences * 2
    const block = { index: index + 1, text, start, end: time, sentences }
    time += 0.8

    return block
  })

  return { seconds: Math.max(0, time - 0.8), spoken: blocks.length, blocks }
}

async function wait (ms: number): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, ms))
}

function base64 (buffer: ArrayBuffer): string {
  let binary = ''
  const bytes = new Uint8Array(buffer)
  for (const byte of bytes) binary += String.fromCodePoint(byte)

  return btoa(binary)
}

/** The stand-in core. */
export const browserCore: BrowserCore = {
  async call (command, args) {
    switch (command) {
      case 'runtime_report': { return report()
      }
      case 'install_runtime': {
        await wait(800)
        installed.add(String(args?.runtime))

        return 'C:\\Users\\you\\.voigic\\runtimes'
      }
      case 'cancel_install': { return null
      }
      case 'ollama_models': { return ['qwen3:8b']
      }
      case 'describe_voice': {
        await wait(600)

        return { speed: 0.9, pitchSemitones: 0, formantSemitones: -1, equaliserDb: [0, 3, 0, -3, -2], attack: -20, sustain: 10, compression: 0, melody: 'keep', melodyScale: 'pentatonic', melodyRangeSemitones: 6, melodyNotesPerSecond: 3, melodyAmount: 70, melodyGlideMs: 40 }
      }
      case 'optional_runtime': {
        const runtime = String(args?.runtime)

        return { installed: installed.has(runtime), plan: plan(runtime, 'Japanese dictionary (UniDic 2.1.2, Lindera build)', '7.4.2', 'BSD-3-Clause', [['lindera-unidic-7.4.2.zip', 46_359_995]]) }
      }
      case 'check_device': {
        await wait(400)

        return { passed: true, sentence: 'voigic is ready.', seconds: 1.37, peak: 0.72, firstSoundMs: 1240, silent: false, advice: null, wav: base64(toneWav(1)) }
      }
      case 'engine_info': {
        await wait(300)

        return { engine: 'kokoro', version: '1.0', modelSha256: MODEL_SHA256, voices: VOICES, readyMs: 2100 }
      }
      case 'speak_text': {
        await wait(250)

        return toneWav(1.2)
      }
      case 'read_recipe_file':
      case 'write_recipe_file':
      case 'write_pronunciations_file':
      case 'stop_narration': {
        return null
      }
      case 'narration_tools': {
        return { ffmpeg: null, ffmpegCommand: 'winget install --id Gyan.FFmpeg -e' }
      }
      case 'read_text_file': {
        return SAMPLE_SCRIPT
      }
      case 'narrate_script': {
        await wait(500)

        return narrationSummary(String(args?.script))
      }
      case 'narration_audio': {
        return toneWav(args?.block === null || args?.block === undefined ? 3 : 1)
      }
      case 'export_narration': {
        const stem = `${String(args?.folder)}\\${String(args?.name)}`
        const extensions = ['wav', 'vtt', 'srt', 'txt', 'timing.json', ...(args?.mp3 === true ? ['mp3'] : [])]

        return extensions.map((extension) => `${stem}.${extension}`)
      }
      default: {
        throw new Error(`the stand-in core does not know ${command}`)
      }
    }
  },
}
