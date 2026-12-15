import { useCallback, useEffect, useState } from 'react'

import {
  callCore,
  onInstallProgress,
  pickFolder,
  type DeviceCheck,
  type InstallProgress,
  type RuntimeReport,
} from '../../integrations/tauri-core'
import { bytesFromBase64, playWav } from '../../shared/audio-playback'
import { SETUP_CONTENT as CONTENT } from './setup.content'

/** What the user chose for a missing part. */
export type RuntimeChoice = 'install' | 'command' | 'have' | 'later'

/** Where the installation of one part is. */
export type InstallState = 'waiting' | 'installing' | 'installed' | 'failed'

/** The first-start wizard's state and actions. */
export interface SetupWizard {
  step:         number
  report:       RuntimeReport | null
  error:        string | null
  choices:      Record<string, RuntimeChoice>
  folders:      Record<string, string>
  progress:     Record<string, InstallProgress>
  states:       Record<string, InstallState>
  failures:     Record<string, string>
  running:      boolean
  check:        DeviceCheck | null
  checking:     boolean
  checkError:   string | null
  toInstall:    string[]
  refresh:      () => Promise<void>
  choose:       (runtime: string, choice: RuntimeChoice) => void
  chooseFolder: (runtime: string) => Promise<void>
  goTo:         (step: number) => void
  install:      () => Promise<void>
  stop:         () => void
  runCheck:     () => Promise<void>
}

/**
 * The state of the first-start wizard: the report, the user's choices, the installs and the
 * device check.
 *
 * @returns The state and the actions.
 */
export function useSetupWizard (): SetupWizard {
  const [step, setStep] = useState(0)
  const [report, setReport] = useState<RuntimeReport | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [choices, setChoices] = useState<Record<string, RuntimeChoice>>({})
  const [folders, setFolders] = useState<Record<string, string>>({})
  const [progress, setProgress] = useState<Record<string, InstallProgress>>({})
  const [states, setStates] = useState<Record<string, InstallState>>({})
  const [failures, setFailures] = useState<Record<string, string>>({})
  const [running, setRunning] = useState(false)
  const [check, setCheck] = useState<DeviceCheck | null>(null)
  const [checking, setChecking] = useState(false)
  const [checkError, setCheckError] = useState<string | null>(null)

  const refresh = useCallback(async () => {
    try {
      setReport(await callCore<RuntimeReport>('runtime_report'))
      setError(null)
    } catch (error_) {
      setError(String(error_))
    }
  }, [])

  useEffect(() => { void refresh() }, [refresh])

  useEffect(() => {
    const stopListening = onInstallProgress((event) => {
      setProgress((current) => ({ ...current, [event.runtime]: event }))
    })

    return () => {
      void stopListening.then((unlisten) => { unlisten() })
    }
  }, [])

  const missing = report?.runtimes.filter((status) => !status.found).map((status) => status.runtime) ?? []
  const choiceOf = (runtime: string): RuntimeChoice => choices[runtime] ?? 'install'
  const toInstall = missing.filter((runtime) => choiceOf(runtime) === 'install' || (choiceOf(runtime) === 'have' && folders[runtime] !== undefined))

  async function install (): Promise<void> {
    setStep(1)
    setRunning(true)
    for (const runtime of toInstall) {
      if (states[runtime] === 'installed') continue
      setStates((current) => ({ ...current, [runtime]: 'installing' }))
      try {
        await callCore('install_runtime', { runtime, from: choiceOf(runtime) === 'have' ? folders[runtime] : null })
        setStates((current) => ({ ...current, [runtime]: 'installed' }))
      } catch (error_) {
        setStates((current) => ({ ...current, [runtime]: 'failed' }))
        setFailures((current) => ({ ...current, [runtime]: String(error_) }))
      }
    }
    setRunning(false)
    await refresh()
  }

  const runCheck = useCallback(async () => {
    setChecking(true)
    setCheckError(null)
    try {
      const result = await callCore<DeviceCheck>('check_device')
      setCheck(result)
      if (result.passed) await playWav(bytesFromBase64(result.wav))
    } catch (error_) {
      setCheckError(String(error_))
    } finally {
      setChecking(false)
    }
  }, [])

  return {
    step,
    report,
    error:        error === null ? null : `${CONTENT.reportFailed}: ${error}`,
    choices,
    folders,
    progress,
    states,
    failures,
    running,
    check,
    checking,
    checkError,
    toInstall,
    refresh,
    choose:       (runtime, choice) => { setChoices((current) => ({ ...current, [runtime]: choice })) },
    chooseFolder: async (runtime) => {
      const folder = await pickFolder(CONTENT.folderTitle)
      if (folder !== null) setFolders((current) => ({ ...current, [runtime]: folder }))
    },
    goTo: setStep,
    install,
    stop: () => { void callCore('cancel_install') },
    runCheck,
  }
}
