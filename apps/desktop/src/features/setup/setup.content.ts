import type { InstallStep } from '../../integrations/tauri-core'

import type { RuntimeChoice } from './setup-wizard.hook'

/** The words of the first-start wizard. */
export const SETUP_CONTENT = {
  title:        'Set up voigic',
  steps:        ['What voigic needs', 'Install', 'Device check'],
  intro:        'voigic speaks with three parts from other projects. Each comes from its official source, onto this computer only, after you agree. On Linux, espeak-ng comes from your package manager, which asks for the administrator password.',
  found:        'Found',
  missing:      'Missing',
  choiceLabel:  (title: string) => `What to do about ${title}`,
  licence:      'Licence',
  source:       'Source',
  folder:       'Folder',
  files:        'Files',
  package:      'Installs with',
  adminNote:    'Your package manager asks for the administrator password.',
  commandIntro: 'Run this command, then choose Check again.',
  orCommand:    'Or with the package manager:',
  haveIntro:    (files: string) => `Choose a folder that holds ${files}. voigic copies the files and checks their sha256.`,
  haveSystem:   'Install it with your package manager, then choose Check again. voigic finds it there.',
  chooseFolder: 'Choose folder…',
  folderTitle:  'The folder with the files',
  noFolder:     'No folder chosen',
  laterIntro:   'voigic cannot speak until this is there. Open this wizard again from File, Check this computer.',
  checkAgain:   'Check again',
  install:      'Install',
  continue:     'Continue',
  stop:         'Stop',
  tryAgain:     'Try again',
  skip:         'Skip for now',
  waiting:      'Waiting',
  installing:   'Installing',
  installed:    'Installed',
  failed:       'Failed',
  checkIntro:   'voigic speaks a short test sentence and checks that the audio is not silent. Silent output is the failure that other tools hide.',
  runCheck:     'Run the check',
  checking:     'Checking…',
  passed:       'Passed',
  checkResult:  (seconds: number, peak: number, ms: number) => `${seconds.toFixed(2)} s of audio, peak ${peak.toFixed(2)}, first sound in ${(ms / 1000).toFixed(1)} s.`,
  heardIt:      'You should hear the sentence now.',
  checkFailed:  'The check failed',
  missingFirst: 'Install what is missing first. voigic cannot speak without it.',
  openDesigner: 'Open the voice designer',
  reportFailed: 'voigic could not look at this computer',
} as const

/** The labels of the four choices for a missing part. */
export const CHOICE_NAMES: Record<RuntimeChoice, string> = {
  install: 'Install for me',
  command: 'Show the command',
  have:    'I have it',
  later:   'Not now',
}

/** The words for the steps of an installation. */
export const STEP_NAMES: Record<InstallStep, string> = {
  downloading: 'Downloading',
  copying:     'Copying',
  verifying:   'Checking the sha256',
  extracting:  'Extracting',
  installing:  'Installing with the package manager',
}
