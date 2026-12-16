import { useCallback, useEffect, useState } from 'react'

import { callCore, onInstallProgress, type InstallProgress, type OptionalRuntime } from '../../../integrations/tauri-core'

/** The runtimes that Parler-TTS needs, in install order. The DirectML runtime is pinned for x64 Windows only. */
const RUNTIMES = ['onnxruntime-directml', 'parler-tts'] as const

/** Where the Parler-TTS install is. */
export type ParlerInstallState = 'idle' | 'installing' | 'failed'

/** What {@link useParlerInstall} gives. */
export interface ParlerInstall {
  state:     ParlerInstallState
  /** The bytes to download, once known. */
  sizeBytes: number
  progress:  InstallProgress | null
  failure:   string | null
  install:   () => Promise<void>
  cancel:    () => void
}

/**
 * Installs Parler-TTS: the DirectML build of ONNX Runtime where it has a pinned download, then the model, which voigic
 * builds from the official Hugging Face files.
 *
 * @param onInstalled - Called when both are installed.
 * @returns The state and the actions.
 */
export function useParlerInstall (onInstalled: () => void): ParlerInstall {
  const [state, setState] = useState<ParlerInstallState>('idle')
  const [plans, setPlans] = useState<OptionalRuntime[]>([])
  const [progress, setProgress] = useState<InstallProgress | null>(null)
  const [failure, setFailure] = useState<string | null>(null)

  useEffect(() => {
    let current = true
    const check = async (): Promise<void> => {
      const found: OptionalRuntime[] = []
      for (const runtime of RUNTIMES) {
        try {
          found.push(await callCore<OptionalRuntime>('optional_runtime', { runtime }))
        } catch {
          // No pinned download on this platform: Parler-TTS runs on the processor.
        }
      }
      if (current) setPlans(found)
    }
    void check()

    return () => { current = false }
  }, [])

  useEffect(() => {
    const listening = onInstallProgress((next) => {
      if ((RUNTIMES as readonly string[]).includes(next.runtime)) setProgress(next)
    })

    return () => {
      void listening.then((stop) => { stop() })
    }
  }, [])

  const install = useCallback(async () => {
    setState('installing')
    setFailure(null)
    try {
      for (const found of plans) {
        if (!found.installed) await callCore('install_runtime', { runtime: found.plan.runtime, from: null })
      }
      setState('idle')
      setProgress(null)
      onInstalled()
    } catch (error) {
      setFailure(String(error))
      setState('failed')
    }
  }, [plans, onInstalled])

  const cancel = useCallback(() => { void callCore('cancel_install') }, [])
  const sizeBytes = plans.filter((found) => !found.installed).reduce((sum, found) => sum + found.plan.sizeBytes, 0)

  return { state, sizeBytes, progress, failure, install, cancel }
}
