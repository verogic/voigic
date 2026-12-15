import { useCallback, useState } from 'react'

import { callCore } from '../../../integrations/tauri-core'
import { useOllamaModels, type OllamaModels } from '../../../shared/ollama-models'
import { DIRECTION_INSTRUCTIONS, DIRECTION_SCHEMA, directionTag } from './sentence-direction.algorithm'

/** What {@link useSentenceDirection} gives. */
export interface SentenceDirection {
  ollama:         OllamaModels
  description:    string
  setDescription: (description: string) => void
  asking:         boolean
  failure:        string | null
  /** The tag of the last answer, until the person puts it in or discards it. `''` for no change. */
  tag:            string | null
  ask:            () => Promise<void>
  discard:        () => void
}

/**
 * Asks a local Ollama model for the direction tag of one sentence.
 *
 * @returns The state and the actions of the Directions tab.
 */
export function useSentenceDirection (): SentenceDirection {
  const ollama = useOllamaModels()
  const [description, setDescription] = useState('')
  const [asking, setAsking] = useState(false)
  const [failure, setFailure] = useState<string | null>(null)
  const [tag, setTag] = useState<string | null>(null)

  const ask = useCallback(async () => {
    if (ollama.model === null || description.trim() === '') return
    setAsking(true)
    setFailure(null)
    try {
      const answer = await callCore<unknown>('describe_voice', { model: ollama.model, system: DIRECTION_INSTRUCTIONS, question: description.trim(), schema: DIRECTION_SCHEMA })
      const seed = Math.floor(Math.random() * 4_294_967_296)
      setTag(directionTag(answer, seed))
    } catch (error) {
      setFailure(String(error))
    } finally {
      setAsking(false)
    }
  }, [ollama.model, description])

  return { ollama, description, setDescription, asking, failure: failure ?? ollama.failure, tag, ask, discard: () => { setTag(null) } }
}
