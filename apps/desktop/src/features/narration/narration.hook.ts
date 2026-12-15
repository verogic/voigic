import type { VoiceRecipe } from '@voigic/recipe-format'
import { useCallback, useEffect, useMemo, useState } from 'react'

import {
  callCore,
  callCoreBytes,
  onNarrationProgress,
  pickFolder,
  pickPronunciationsToOpen,
  pickPronunciationsToSave,
  pickScriptToOpen,
  type NarrationProgress,
  type NarrationSummary,
  type NarrationTools,
  type Pronunciation,
} from '../../integrations/tauri-core'
import { playWav, stopPlayback } from '../../shared/audio-playback'
import { NARRATION_CONTENT as CONTENT } from './narration.content'
import { entriesFromJson, pronunciationList } from './pronunciation-list.algorithm'
import { fileStem, folderOf, isMarkdownPath } from './script-file.algorithm'

/** What the narration tells the window, for its toasts. */
export interface NarrationNotice {
  tone:    'success' | 'error'
  title:   string
  detail?: string
}

/** What plays now: the whole narration, one block (from 1), or nothing. */
export type NarrationPlaying = 'all' | number | null

/** The state and the actions of the narration view. */
export interface NarrationState {
  script:             string
  scriptFile:         string | null
  markdown:           boolean
  entries:            Pronunciation[]
  summary:            NarrationSummary | null
  /** True when the script, the list or the voice changed after the last narration. */
  stale:              boolean
  progress:           NarrationProgress | null
  running:            boolean
  playing:            NarrationPlaying
  tools:              NarrationTools | null
  exportFolder:       string | null
  exportName:         string
  mp3:                boolean
  exported:           string[] | null
  setScript:          (script: string) => void
  setMarkdown:        (markdown: boolean) => void
  setEntry:           (index: number, entry: Pronunciation) => void
  addEntry:           () => void
  removeEntry:        (index: number) => void
  setExportName:      (name: string) => void
  setMp3:             (mp3: boolean) => void
  narrate:            () => Promise<void>
  stop:               () => void
  play:               (block: number | null) => Promise<void>
  stopPlaying:        () => void
  openScript:         (path?: string) => Promise<void>
  openPronunciations: () => Promise<void>
  savePronunciations: () => Promise<void>
  exportFiles:        () => Promise<void>
}

/**
 * The narration state: the script, the pronunciation list, the last narration and the export.
 * It lives in the window frame, so that a switch to the voice designer keeps it.
 *
 * @param recipe - The voice of the designer, or `null` when it has no valid blend.
 * @param notify - Shows a toast.
 * @returns The state and the actions.
 */
export function useNarration (recipe: VoiceRecipe | null, notify: (notice: NarrationNotice) => void): NarrationState {
  const [script, setScript] = useState('')
  const [scriptFile, setScriptFile] = useState<string | null>(null)
  const [markdown, setMarkdown] = useState(false)
  const [entries, setEntries] = useState<Pronunciation[]>([])
  const [summary, setSummary] = useState<NarrationSummary | null>(null)
  const [narratedKey, setNarratedKey] = useState<string | null>(null)
  const [progress, setProgress] = useState<NarrationProgress | null>(null)
  const [running, setRunning] = useState(false)
  const [playing, setPlaying] = useState<NarrationPlaying>(null)
  const [tools, setTools] = useState<NarrationTools | null>(null)
  const [exportFolder, setExportFolder] = useState<string | null>(null)
  const [exportName, setExportName] = useState('narration')
  const [mp3, setMp3] = useState(false)
  const [exported, setExported] = useState<string[] | null>(null)

  const list = useMemo(() => pronunciationList(entries), [entries])
  const key = JSON.stringify({ recipe, script, markdown, list })

  useEffect(() => {
    void callCore<NarrationTools>('narration_tools').then(setTools).catch(() => { setTools(null) })
    const stopListening = onNarrationProgress(setProgress)

    return () => {
      void stopListening.then((unlisten) => { unlisten() })
    }
  }, [])

  const fail = useCallback((title: string, error: unknown) => {
    notify({ tone: 'error', title, detail: String(error) })
  }, [notify])

  const narrate = async (): Promise<void> => {
    if (recipe === null) {
      notify({ tone: 'error', title: CONTENT.needRecipe })

      return
    }
    stopPlayback()
    setRunning(true)
    setExported(null)
    try {
      const result = await callCore<NarrationSummary>('narrate_script', { recipe, script, markdown, pronunciations: list })
      setSummary(result)
      setNarratedKey(key)
    } catch (error) {
      const stopped = String(error).includes('stopped')
      fail(stopped ? CONTENT.stopped : CONTENT.failed, error)
    } finally {
      setRunning(false)
      setProgress(null)
    }
  }

  const play = async (block: number | null): Promise<void> => {
    setPlaying(block ?? 'all')
    try {
      const wav = await callCoreBytes('narration_audio', { block })
      const playback = await playWav(wav)
      await playback.ended
    } catch (error) {
      fail(CONTENT.failed, error)
    } finally {
      setPlaying(null)
    }
  }

  const openScript = async (path?: string): Promise<void> => {
    const chosen = path ?? await pickScriptToOpen()
    if (chosen === null) return
    try {
      setScript(await callCore<string>('read_text_file', { path: chosen }))
      setScriptFile(chosen)
      setMarkdown(isMarkdownPath(chosen))
      setExportName(fileStem(chosen))
      setExportFolder(folderOf(chosen) || null)
    } catch (error) {
      fail(CONTENT.readFailed, error)
    }
  }

  const openPronunciations = async (): Promise<void> => {
    const chosen = await pickPronunciationsToOpen()
    if (chosen === null) return
    try {
      setEntries(entriesFromJson(await callCore<string>('read_text_file', { path: chosen })))
    } catch (error) {
      fail(CONTENT.readFailed, error)
    }
  }

  const savePronunciations = async (): Promise<void> => {
    const chosen = await pickPronunciationsToSave(CONTENT.wordsFileName)
    if (chosen === null) return
    try {
      await callCore('write_pronunciations_file', { path: chosen, list })
      notify({ tone: 'success', title: CONTENT.wordsSaved, detail: chosen })
    } catch (error) {
      fail(CONTENT.failed, error)
    }
  }

  const exportFiles = async (): Promise<void> => {
    if (summary === null) {
      notify({ tone: 'error', title: CONTENT.narrateFirst })

      return
    }
    const folder = await pickFolder(CONTENT.exportFiles) ?? exportFolder
    if (folder === null) return
    setExportFolder(folder)
    try {
      const files = await callCore<string[]>('export_narration', { folder, name: exportName, mp3 })
      setExported(files)
      notify({ tone: 'success', title: CONTENT.exported, detail: CONTENT.exportedText(files.length) })
    } catch (error) {
      fail(CONTENT.failed, error)
    }
  }

  return {
    script,
    scriptFile,
    markdown,
    entries,
    summary,
    stale:       summary === null || narratedKey !== key,
    progress,
    running,
    playing,
    tools,
    exportFolder,
    exportName,
    mp3,
    exported,
    setScript,
    setMarkdown,
    setEntry:    (index, entry) => { setEntries((current) => current.map((row, at) => at === index ? entry : row)) },
    addEntry:    () => { setEntries((current) => [...current, { word: '', say: '' }]) },
    removeEntry: (index) => { setEntries((current) => current.filter((_, at) => at !== index)) },
    setExportName,
    setMp3,
    narrate,
    stop:        () => { void callCore('stop_narration') },
    play,
    stopPlaying: () => {
      stopPlayback()
      setPlaying(null)
    },
    openScript,
    openPronunciations,
    savePronunciations,
    exportFiles,
  }
}
