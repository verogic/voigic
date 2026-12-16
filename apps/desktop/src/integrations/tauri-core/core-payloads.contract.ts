/** Where voigic found a runtime. */
export type RuntimeOrigin = 'named' | 'environment' | 'managed' | 'system'

/** What voigic knows about one runtime (`voigic doctor --json`). */
export interface RuntimeStatus {
  runtime: string
  title:   string
  found:   boolean
  path:    string | null
  origin:  RuntimeOrigin | null
  version: string | null
  command: string
}

/** One file of an install plan. */
export interface PlannedFile {
  name:      string
  url:       string
  sha256:    string
  sizeBytes: number
}

/** What installing a runtime would do (`voigic install --plan --json`). */
export interface InstallPlan {
  runtime:            string
  title:              string
  version:            string
  licence:            string
  licenceUrl:         string
  requiresAcceptance: boolean
  source:             string
  files:              PlannedFile[]
  sizeBytes:          number
  platform:           string
  folder:             string
  command:            string
  otherCommands:      string[]
  needsAdmin:         boolean
  /** The package manager commands that install it, on a system with no download (espeak-ng on macOS and Linux). Empty when files install it. */
  packageCommands:    string[]
}

/** The report of the `runtime_report` command. */
export interface RuntimeReport {
  ready:    boolean
  missing:  string[]
  runtimes: RuntimeStatus[]
  plans:    InstallPlan[]
}

/** A step of an installation. */
/** Whether an optional runtime, such as the Japanese dictionary, is installed, and its plan. */
export interface OptionalRuntime {
  installed: boolean
  plan:      InstallPlan
}

export type InstallStep = 'downloading' | 'copying' | 'verifying' | 'extracting' | 'installing'

/** The payload of the `install-progress` event. */
export interface InstallProgress {
  runtime:    string
  step:       InstallStep
  file:       string
  fileNumber: number
  fileCount:  number
  doneBytes:  number
  totalBytes: number
}

/** The result of the `check_device` command. */
export interface DeviceCheck {
  passed:       boolean
  sentence:     string
  seconds:      number
  peak:         number
  firstSoundMs: number
  silent:       boolean
  advice:       string | null
  /** The test sentence as a base64 WAV file. */
  wav:          string
}

/** The result of the `engine_info` command. */
export interface EngineInfo {
  engine:      'kokoro'
  version:     '1.0'
  modelSha256: string
  voices:      string[]
  readyMs:     number
}

/** The result of the `parler_info` command: whether Parler-TTS is installed, without loading it. */
export type ParlerInfo =
  | { installed: false } |
  {
    installed:   true
    engine:      'parler-tts'
    version:     'mini-1'
    modelSha256: string
    speakers:    string[]
    /** True when the DirectML build of ONNX Runtime is installed, so Parler-TTS runs on the graphics card. */
    gpu:         boolean
  }

/** One block of a narration, as `narrate_script` describes it. Times are in seconds. */
export interface NarrationBlock {
  index:     number
  text:      string
  start:     number
  end:       number
  sentences: number
}

/** The result of the `narrate_script` command. */
export interface NarrationSummary {
  seconds: number
  /** The blocks that were spoken now; the others came from the cache. */
  spoken:  number
  blocks:  NarrationBlock[]
}

/** The `narration-progress` event: the block that is spoken now. */
export type NarrationProgress =
  | { block: number, blocks: number } |
  /** Parler-TTS makes every sentence first, in batches: the sentences done. */
  { sentence: number, sentences: number }

/** The result of the `narration_tools` command. */
export interface NarrationTools {
  ffmpeg:        string | null
  ffmpegCommand: string
}

/** One entry of a pronunciation list: IPA between slashes, or a respelling. */
export interface Pronunciation {
  word: string
  say:  string
}

/** A pronunciation list file (`voigic.pronunciations/1`). */
export interface PronunciationList {
  format:  'voigic.pronunciations/1'
  entries: Pronunciation[]
}

/** The ids of the native menu items that the window answers. */
export type MenuCommand =
  | 'new-voice' |
  'open-recipe' |
  'save-recipe' |
  'save-recipe-as' |
  'open-settings' |
  'check-computer' |
  'show-designer' |
  'show-narration'
