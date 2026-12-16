import type { InstallStep } from '../../../integrations/tauri-core'

/** The words of the Parler-TTS install card. */
export const PARLER_INSTALL_CONTENT = {
  title:      'Parler-TTS (experimental)',
  about:      (gigabytes: string) => `Make an English voice from a description: speaker, pitch, pace, room and noise. voigic downloads the official model from Hugging Face (${gigabytes} GB) and builds it in your own folder (about 1.7 GB).`,
  gpu:        'On Windows, voigic also installs ONNX Runtime with DirectML, so that the graphics card runs the model.',
  install:    'Install Parler-TTS',
  installing: 'Installing Parler-TTS…',
  cancel:     'Stop',
  failed:     'voigic could not install Parler-TTS',
  step:       (step: InstallStep, file: string, percent: number) => `${STEP_NAMES[step]} ${file}: ${percent}%`,
} as const

const STEP_NAMES: Readonly<Record<InstallStep, string>> = {
  downloading: 'Downloading',
  copying:     'Copying',
  verifying:   'Checking',
  extracting:  'Building',
  installing:  'Installing',
}
