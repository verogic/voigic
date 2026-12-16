import type { ParlerVoice, VoiceLanguage, VoiceRecipe, VoiceTransformers } from '@voigic/recipe-format'
import { useCallback, useEffect, useMemo, useState } from 'react'

import { callCore, callCoreBytes, pickRecipeToOpen, pickRecipeToSave, type EngineInfo, type ParlerInfo } from '../../integrations/tauri-core'
import { playWav, stopPlayback } from '../../shared/audio-playback'
import { surpriseBlend } from './surprise-blend.algorithm'
import { designFromRecipe, recipeFileName, recipeFromDesign, START_PARLER_VOICE, withWeight, type DesignedVoice, type VoiceBlend } from './voice-blend.algorithm'
import { VOICE_DESIGNER_CONTENT as CONTENT } from './voice-designer.content'
import { recipeNameOfFile } from './recipe-file.policy'

/** The two slots of the A/B comparison. */
export type CompareSlot = 'A' | 'B'

/** What the designer reports after an action, for the window's toasts and status bar. */
export interface DesignerNotice {
  tone:    'success' | 'error'
  title:   string
  detail?: string
}

/** The voice that a new designer starts with. */
const START_VOICE: DesignedVoice = {
  name:     CONTENT.untitled,
  blend:    { bf_emma: 0.8, af_heart: 0.2 },
  language: 'en-gb',
  speed:    1,
}

/** The voice designer's state and actions. */
export interface VoiceDesigner {
  voice:           DesignedVoice
  sentence:        string
  file:            string | null
  dirty:           boolean
  speaking:        boolean
  lastFirstMs:     number | null
  slots:           Partial<Record<CompareSlot, VoiceRecipe>>
  recipe:          VoiceRecipe | null
  /** Whether Parler-TTS is installed, or null while voigic asks. */
  parler:          ParlerInfo | null
  /** Changes the engine: Kokoro, or the experimental Parler-TTS. */
  setEngine:       (engine: 'kokoro' | 'parler-tts') => void
  setParlerVoice:  (voice: ParlerVoice) => void
  /** Asks again whether Parler-TTS is installed, after an install. */
  refreshParler:   () => void
  setWeight:       (voice: string, weight: number) => void
  setLanguage:     (language: VoiceLanguage) => void
  setSpeed:        (speed: number) => void
  setTransformers: (transformers: VoiceTransformers | undefined) => void
  /** Sets the speed and the transformers together, as one change. */
  setSettings:     (settings: { speed: number, transformers?: VoiceTransformers }) => void
  setSentence:     (sentence: string) => void
  surprise:        () => void
  newVoice:        () => void
  play:            (recipe?: VoiceRecipe) => Promise<void>
  stop:            () => void
  keep:            (slot: CompareSlot) => void
  use:             (slot: CompareSlot) => void
  open:            (path?: string) => Promise<void>
  save:            (asNew: boolean) => Promise<void>
}

/**
 * The voice designer's state: the blend, the pronunciation, the speed, the transformers, the test sentence, the A/B
 * slots and the recipe file.
 *
 * @param engine - The engine, once it is open.
 * @param notify - Called after an action with something to tell the user.
 * @returns The state and the actions.
 */
export function useVoiceDesigner (engine: EngineInfo | null, notify: (notice: DesignerNotice) => void): VoiceDesigner {
  const [voice, setVoice] = useState<DesignedVoice>(START_VOICE)
  const [sentence, setSentence] = useState<string>(CONTENT.sentence)
  const [file, setFile] = useState<string | null>(null)
  const [dirty, setDirty] = useState(false)
  const [speaking, setSpeaking] = useState(false)
  const [lastFirstMs, setLastFirstMs] = useState<number | null>(null)
  const [slots, setSlots] = useState<Partial<Record<CompareSlot, VoiceRecipe>>>({})
  const [parler, setParler] = useState<ParlerInfo | null>(null)

  const refreshParler = useCallback(() => {
    const ask = async (): Promise<void> => {
      try {
        setParler(await callCore<ParlerInfo>('parler_info'))
      } catch {
        setParler({ installed: false })
      }
    }
    void ask()
  }, [])

  useEffect(() => { refreshParler() }, [refreshParler])

  const recipe = useMemo(() => {
    const modelSha256 = voice.engine === 'parler-tts'
      ? (parler?.installed === true ? parler.modelSha256 : null)
      : engine?.modelSha256 ?? null
    if (modelSha256 === null) return null
    try {
      return recipeFromDesign(voice, modelSha256)
    } catch {
      return null
    }
  }, [voice, engine, parler])

  const change = useCallback((patch: (current: DesignedVoice) => DesignedVoice) => {
    setVoice(patch)
    setDirty(true)
  }, [])

  const play = useCallback(async (chosen?: VoiceRecipe) => {
    const target = chosen ?? recipe
    if (target === null) {
      notify({ tone: 'error', title: CONTENT.needBlend })

      return
    }
    setSpeaking(true)
    const started = performance.now()
    try {
      const wav = await callCoreBytes('speak_text', { recipe: target, text: sentence })
      const playback = await playWav(wav)
      setLastFirstMs(Math.round(performance.now() - started))
      await playback.ended
    } catch (error) {
      notify({ tone: 'error', title: CONTENT.speakFailed, detail: String(error) })
    } finally {
      setSpeaking(false)
    }
  }, [recipe, sentence, notify])

  const open = useCallback(async (path?: string) => {
    const chosen = path ?? await pickRecipeToOpen()
    if (chosen === null) return
    try {
      const opened = await callCore<VoiceRecipe>('read_recipe_file', { path: chosen })
      setVoice(designFromRecipe(opened))
      setFile(chosen)
      setDirty(false)
      notify({ tone: 'success', title: CONTENT.openedToast(opened.name) })
    } catch (error) {
      notify({ tone: 'error', title: CONTENT.openFailed, detail: String(error) })
    }
  }, [notify])

  const save = useCallback(async (asNew: boolean) => {
    if (recipe === null) {
      notify({ tone: 'error', title: CONTENT.needBlend })

      return
    }
    const target = asNew || file === null ? await pickRecipeToSave(recipeFileName(recipe.name)) : file
    if (target === null) return
    const fileName = target.split(/[\\/]/).pop() ?? target
    const name = recipeNameOfFile(fileName)
    try {
      await callCore('write_recipe_file', { path: target, recipe: { ...recipe, name } })
      setVoice((current) => ({ ...current, name }))
      setFile(target)
      setDirty(false)
      notify({ tone: 'success', title: CONTENT.savedToast(fileName) })
    } catch (error) {
      notify({ tone: 'error', title: CONTENT.saveFailed, detail: String(error) })
    }
  }, [recipe, file, notify])

  return {
    voice,
    sentence,
    file,
    dirty,
    speaking,
    lastFirstMs,
    slots,
    recipe,
    parler,
    setEngine: (chosen) => {
      change((current) => chosen === 'parler-tts'
        ? { ...current, engine: 'parler-tts', parler: current.parler ?? START_PARLER_VOICE, language: current.language === 'en-us' ? 'en-us' : 'en-gb' }
        : { ...current, engine: undefined })
    },
    refreshParler,
    setParlerVoice:  (parlerVoice) => { change((current) => ({ ...current, parler: parlerVoice })) },
    setWeight:       (id, weight) => { change((current) => ({ ...current, blend: withWeight(current.blend, id, weight) })) },
    setLanguage:     (language) => { change((current) => ({ ...current, language })) },
    setSpeed:        (speed) => { change((current) => ({ ...current, speed })) },
    setTransformers: (transformers) => { change((current) => ({ ...current, transformers })) },
    setSettings:     ({ speed, transformers }) => { change((current) => ({ ...current, speed, transformers })) },
    setSentence,
    surprise:        () => {
      if (engine === null) return
      const blend: VoiceBlend = surpriseBlend(engine.voices, voice.language, Math.random)
      change((current) => ({ ...current, blend }))
    },
    newVoice: () => {
      setVoice(START_VOICE)
      setFile(null)
      setDirty(false)
    },
    play,
    stop: () => { stopPlayback(); setSpeaking(false) },
    keep: (slot) => { if (recipe !== null) setSlots((current) => ({ ...current, [slot]: recipe })) },
    use:  (slot) => {
      const kept = slots[slot]
      if (kept !== undefined) change(() => designFromRecipe(kept))
    },
    open,
    save,
  }
}
