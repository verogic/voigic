import { useCallback, useState } from 'react'

import { callCore } from '../../../integrations/tauri-core'
import { useOllamaModels } from '../../../shared/ollama-models'
import { ANSWER_SCHEMA, describeQuestion, INSTRUCTIONS, settingChanges, settingsFromAnswer, type SettingChange, type VoiceSettings } from './describe-voice.algorithm'

/** What {@link useDescribeVoice} gives. */
export interface DescribeVoice {
  /** The Ollama models; empty when Ollama does not run. `null` while voigic looks. */
  models:         string[] | null
  model:          string | null
  setModel:       (model: string) => void
  description:    string
  setDescription: (description: string) => void
  asking:         boolean
  failure:        string | null
  /** The changes of the last answer, until the person keeps or undoes them. */
  changes:        SettingChange[] | null
  ask:            () => Promise<void>
  keep:           () => void
  undo:           () => void
  lookAgain:      () => void
}

/**
 * Asks a local Ollama model to change the voice as the person describes it. The new settings
 * apply at once, so the person can play them; they stay until the person keeps or undoes them.
 *
 * @param current - The current speed and transformers.
 * @param apply - Puts settings into the voice.
 * @returns The state and the actions of the Describe tab.
 */
export function useDescribeVoice (current: VoiceSettings, apply: (settings: VoiceSettings) => void): DescribeVoice {
  const ollama = useOllamaModels()
  const [description, setDescription] = useState('')
  const [asking, setAsking] = useState(false)
  const [failure, setFailure] = useState<string | null>(null)
  const [changes, setChanges] = useState<SettingChange[] | null>(null)
  const [undoTo, setUndoTo] = useState<VoiceSettings | null>(null)
  const chosen = ollama.model

  const ask = useCallback(async () => {
    if (chosen === null || description.trim() === '') return
    setAsking(true)
    setFailure(null)
    try {
      const answer = await callCore<unknown>('describe_voice', { model: chosen, system: INSTRUCTIONS, question: describeQuestion(description, current), schema: ANSWER_SCHEMA })
      const next = settingsFromAnswer(answer, current, () => Math.floor(Math.random() * 4_294_967_296))
      setUndoTo((previous) => previous ?? current)
      setChanges(settingChanges(undoTo ?? current, next))
      apply(next)
    } catch (error) {
      setFailure(String(error))
    } finally {
      setAsking(false)
    }
  }, [chosen, description, current, apply, undoTo])

  return {
    models:   ollama.models,
    model:    chosen,
    setModel: ollama.setModel,
    description,
    setDescription,
    asking,
    failure:  failure ?? ollama.failure,
    changes,
    ask,
    keep:     () => {
      setChanges(null)
      setUndoTo(null)
    },
    undo: () => {
      if (undoTo !== null) apply(undoTo)
      setChanges(null)
      setUndoTo(null)
    },
    lookAgain: ollama.lookAgain,
  }
}
