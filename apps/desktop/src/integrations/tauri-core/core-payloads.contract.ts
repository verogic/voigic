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
}

/** The report of the `runtime_report` command. */
export interface RuntimeReport {
  ready:    boolean
  missing:  string[]
  runtimes: RuntimeStatus[]
  plans:    InstallPlan[]
}

/** A step of an installation. */
export type InstallStep = 'downloading' | 'copying' | 'verifying' | 'extracting'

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

/** The ids of the native menu items that the window answers. */
export type MenuCommand =
  | 'new-voice' |
  'open-recipe' |
  'save-recipe' |
  'save-recipe-as' |
  'check-computer' |
  'show-designer' |
  'show-narration'
