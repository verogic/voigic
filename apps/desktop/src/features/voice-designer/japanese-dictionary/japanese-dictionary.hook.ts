import { useCallback, useEffect, useState } from 'react'

import { callCore, type InstallPlan, type OptionalRuntime } from '../../../integrations/tauri-core'

/** The runtime name of the Japanese dictionary. */
const RUNTIME = 'japanese-dictionary'

/** Where the Japanese dictionary is: unknown yet, missing, installing, installed or failed. */
export type DictionaryState = 'checking' | 'missing' | 'installing' | 'installed' | 'failed'

/** What {@link useJapaneseDictionary} gives. */
export interface JapaneseDictionary {
  state:   DictionaryState
  plan:    InstallPlan | null
  failure: string | null
  install: () => Promise<void>
}

/**
 * Whether the Japanese dictionary is installed, and a way to install it. It checks only while
 * `needed` is true, so the other languages cost nothing.
 *
 * @param needed - `true` when the voice speaks Japanese.
 * @returns The state, the plan and the install action.
 */
export function useJapaneseDictionary (needed: boolean): JapaneseDictionary {
  const [state, setState] = useState<DictionaryState>('checking')
  const [plan, setPlan] = useState<InstallPlan | null>(null)
  const [failure, setFailure] = useState<string | null>(null)

  useEffect(() => {
    if (!needed) return
    let current = true
    const check = async (): Promise<void> => {
      try {
        const found = await callCore<OptionalRuntime>('optional_runtime', { runtime: RUNTIME })
        if (!current) return
        setPlan(found.plan)
        setState(found.installed ? 'installed' : 'missing')
      } catch (error) {
        if (!current) return
        setFailure(String(error))
        setState('failed')
      }
    }
    void check()

    return () => { current = false }
  }, [needed])

  const install = useCallback(async () => {
    setState('installing')
    setFailure(null)
    try {
      await callCore('install_runtime', { runtime: RUNTIME, from: null })
      setState('installed')
    } catch (error) {
      setFailure(String(error))
      setState('failed')
    }
  }, [])

  return { state, plan, failure, install }
}
