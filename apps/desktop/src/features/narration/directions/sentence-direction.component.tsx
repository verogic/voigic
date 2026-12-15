import { Button, Code, Combobox, Field, Text, Textarea } from '@verogic/react'
import { Sparkles } from 'lucide-react'
import type { JSX } from 'react'

import { DIRECTION_CONTENT as CONTENT } from './sentence-direction.content'
import { useSentenceDirection } from './sentence-direction.hook'

/** Props of {@link SentenceDirectionPanel}. */
export interface SentenceDirectionPanelProps {
  /** Puts a tag into the script at the cursor. */
  onInsert: (tag: string) => void
}

/**
 * The Directions tab: the person says how one sentence should sound, a local Ollama model
 * writes the direction tag, and the person puts it into the script at the cursor.
 *
 * @param props - The way to put a tag into the script.
 * @returns The tab content.
 */
export function SentenceDirectionPanel ({ onInsert }: SentenceDirectionPanelProps): JSX.Element {
  const direction = useSentenceDirection()
  const { ollama } = direction
  if (ollama.models === null) return <Text size='sm' tone='muted'>…</Text>
  if (ollama.models.length === 0) {
    return (
      <div className='flex flex-col gap-3'>
        <Text size='sm'>{CONTENT.noOllama}</Text>
        <Button size='sm' variant='outline' onClick={ollama.lookAgain}>{CONTENT.retry}</Button>
        <Text size='xs' tone='muted'>{CONTENT.keys}</Text>
      </div>
    )
  }
  const options = ollama.models.map((model) => ({ value: model, label: model }))

  return (
    <div className='flex flex-col gap-4'>
      <Text size='sm' tone='muted'>{CONTENT.intro}</Text>
      <Field label={CONTENT.modelLabel}>
        <Combobox
          options={options}
          value={options.find((option) => option.value === ollama.model) ?? null}
          onValueChange={(option) => { if (option !== null) ollama.setModel(option.value) }}
        />
      </Field>
      <Field label={CONTENT.promptLabel}>
        <Textarea rows={2} placeholder={CONTENT.placeholder} value={direction.description} onChange={(event) => { direction.setDescription(event.target.value) }} />
      </Field>
      <Button disabled={direction.asking || direction.description.trim() === ''} onClick={() => { void direction.ask() }}>
        <Sparkles aria-hidden />{direction.asking ? CONTENT.asking : CONTENT.ask}
      </Button>
      {direction.failure !== null && <Text size='sm' tone='muted'>{CONTENT.failed}: {direction.failure}</Text>}
      {direction.tag !== null && (
        <div className='flex flex-col gap-2'>
          <Text size='sm' weight='medium'>{CONTENT.tagLabel}</Text>
          {direction.tag === ''
            ? <Text size='sm' tone='muted'>{CONTENT.noChange}</Text>
            : <Code className='selectable break-all'>{direction.tag}</Code>}
          <div className='flex gap-2'>
            <Button
              size='sm'
              disabled={direction.tag === ''}
              onClick={() => {
                if (direction.tag !== null) onInsert(direction.tag)
                direction.discard()
              }}
            >
              {CONTENT.insert}
            </Button>
            <Button size='sm' variant='outline' onClick={direction.discard}>{CONTENT.discard}</Button>
          </div>
        </div>
      )}
      <Text size='xs' tone='muted'>{CONTENT.keys}</Text>
    </div>
  )
}
