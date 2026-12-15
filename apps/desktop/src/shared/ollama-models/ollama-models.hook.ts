import { useEffect, useState } from 'react'

import { callCore } from '../../integrations/tauri-core'

/** Where the model choice is kept between starts. */
const MODEL_KEY = 'voigic.describe.model'

/** What {@link useOllamaModels} gives. */
export interface OllamaModels {
  /** The Ollama models; empty when Ollama does not run. `null` while voigic looks. */
  models:    string[] | null
  /** The chosen model, or the first one. */
  model:     string | null
  setModel:  (model: string) => void
  /** The reason when Ollama runs but fails. */
  failure:   string | null
  lookAgain: () => void
}

/**
 * The models of Ollama on this computer and the one the person chose, kept between starts.
 *
 * @returns The models, the choice and a way to look again.
 */
export function useOllamaModels (): OllamaModels {
  const [models, setModels] = useState<string[] | null>(null)
  const [model, setChosen] = useState<string | null>(() => globalThis.localStorage?.getItem(MODEL_KEY) ?? null)
  const [failure, setFailure] = useState<string | null>(null)
  const [looks, setLooks] = useState(0)

  useEffect(() => {
    let live = true
    const look = async (): Promise<void> => {
      try {
        const found = await callCore<string[]>('ollama_models')
        if (live) setModels(found)
      } catch (error) {
        if (!live) return
        setModels([])
        setFailure(String(error))
      }
    }
    void look()

    return () => { live = false }
  }, [looks])

  const chosen = models !== null && models.length > 0 ? (model !== null && models.includes(model) ? model : models[0]) : null

  return {
    models,
    model:    chosen,
    setModel: (next) => {
      setChosen(next)
      globalThis.localStorage?.setItem(MODEL_KEY, next)
    },
    failure,
    lookAgain: () => {
      setModels(null)
      setFailure(null)
      setLooks((count) => count + 1)
    },
  }
}
