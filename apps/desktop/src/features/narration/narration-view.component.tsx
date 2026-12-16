import { Badge, Button, Inspector, Progress, SplitView, Switch, Text, Textarea } from '@verogic/react'
import { FolderOpen, Play, ScrollText, Square } from 'lucide-react'
import { useId, useState, type JSX } from 'react'

import type { EngineInfo } from '../../integrations/tauri-core'
import { SentenceDirectionPanel, withTag } from './directions'
import { NarrationBlocks } from './narration-blocks.component'
import { NarrationExport } from './narration-export.component'
import { NARRATION_CONTENT as CONTENT } from './narration.content'
import type { NarrationState } from './narration.hook'
import { PronunciationEditor } from './pronunciation-editor.component'
import { clockTime, fileStem } from './script-file.algorithm'

/** Props of {@link NarrationView}. */
export interface NarrationViewProps {
  narration: NarrationState
  engine:    EngineInfo | null
  /** The name of the designer's voice, or `null` when it has no valid blend. */
  voiceName: string | null
}

/**
 * The narration: the script on the left; the blocks, the pronunciation list and the export on
 * the right. The one primary button narrates the script, or stops the narration that runs.
 *
 * @param props - The narration state, the engine and the voice name.
 * @returns The narration view.
 */
export function NarrationView ({ narration, engine, voiceName }: NarrationViewProps): JSX.Element {
  const markdownId = useId()
  const [cursor, setCursor] = useState(0)
  const { summary, progress, running, stale } = narration
  const canNarrate = engine !== null && voiceName !== null && narration.script.trim() !== ''
  const blocker = engine === null ? CONTENT.needEngine : (voiceName === null ? CONTENT.needRecipe : null)

  const scriptPane = (
    <div className='flex flex-col gap-2'>
      <Textarea
        aria-label={CONTENT.scriptLabel}
        className='h-[calc(100vh-15rem)] min-h-40 resize-none font-mono text-sm'
        placeholder={CONTENT.scriptPlaceholder}
        value={narration.script}
        onChange={(event) => { narration.setScript(event.target.value) }}
        onSelect={(event) => { setCursor(event.currentTarget.selectionStart) }}
      />
      <Text size='xs' tone='muted'>{CONTENT.scriptHint}</Text>
    </div>
  )

  const footer = (
    <div className='flex flex-col gap-2'>
      {running && progress !== null && (
        <div className='flex flex-col gap-1'>
          {'sentence' in progress
            ? (
                <>
                  <Text size='xs' tone='muted'>{CONTENT.sentenceProgress(progress.sentence, progress.sentences)}</Text>
                  <Progress value={progress.sentence / progress.sentences * 100} />
                </>
              )
            : (
                <>
                  <Text size='xs' tone='muted'>{CONTENT.progress(progress.block, progress.blocks)}</Text>
                  <Progress value={(progress.block - 1) / progress.blocks * 100} />
                </>
              )}
        </div>
      )}
      {!running && summary !== null && !stale && (
        <Text size='xs' tone='muted'>{CONTENT.done(clockTime(summary.seconds), summary.spoken, summary.blocks.length)}</Text>
      )}
      {blocker !== null && <Text size='xs' tone='muted'>{blocker}</Text>}
      <div className='flex gap-2'>
        {running && <Button variant='destructive' onClick={narration.stop}><Square aria-hidden />{CONTENT.stop}</Button>}
        {!running && stale && (
          <Button disabled={!canNarrate} onClick={() => { void narration.narrate() }}>
            <ScrollText aria-hidden />{summary === null ? CONTENT.narrate : CONTENT.narrateAgain}
          </Button>
        )}
        {!running && !stale && (
          <Button onClick={() => { if (narration.playing === 'all') narration.stopPlaying(); else void narration.play(null) }}>
            {narration.playing === 'all' ? <Square aria-hidden /> : <Play aria-hidden />}
            {narration.playing === 'all' ? CONTENT.stopPlaying : CONTENT.playAll}
          </Button>
        )}
      </div>
    </div>
  )

  const detail = (
    <Inspector
      title={voiceName ?? CONTENT.detailLabel}
      subtitle={summary === null ? undefined : clockTime(summary.seconds)}
      tabs={[
        { value: 'blocks', label: CONTENT.blocksTab, content: <NarrationBlocks narration={narration} /> },
        { value: 'directions', label: CONTENT.directionsTab, content: <SentenceDirectionPanel onInsert={(tag) => { narration.setScript(withTag(narration.script, cursor, tag)) }} /> },
        { value: 'words', label: CONTENT.wordsTab, content: <PronunciationEditor narration={narration} /> },
        { value: 'export', label: CONTENT.exportTab, content: <NarrationExport narration={narration} /> },
      ]}
      footer={footer}
    />
  )

  return (
    <div className='flex h-full min-h-0 flex-col'>
      <div className='flex items-center gap-2 border-b border-border px-3 py-2'>
        <Text weight='medium' truncate className='max-w-72'>
          {narration.scriptFile === null ? CONTENT.untitledScript : fileStem(narration.scriptFile)}
        </Text>
        {summary !== null && (stale
          ? <Badge variant='warning' dot>{CONTENT.stale}</Badge>
          : <Badge variant='success' dot>{CONTENT.current}</Badge>)}
        <div className='ms-auto flex items-center gap-3'>
          <div className='flex items-center gap-2'>
            <Switch id={markdownId} checked={narration.markdown} onCheckedChange={narration.setMarkdown} />
            <label htmlFor={markdownId} className='text-sm'>{CONTENT.markdown}</label>
          </div>
          <Button variant='ghost' onClick={() => { void narration.openScript() }}><FolderOpen aria-hidden />{CONTENT.openScript}</Button>
        </div>
      </div>
      <div className='flex min-h-0 flex-1'>
        <SplitView
          listLabel={CONTENT.scriptLabel}
          detailLabel={CONTENT.detailLabel}
          listDefaultSize={560}
          listMinSize={360}
          list={scriptPane}
          detail={detail}
        />
      </div>
    </div>
  )
}
