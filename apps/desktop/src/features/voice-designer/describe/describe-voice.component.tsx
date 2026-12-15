import { Button, Combobox, Field, Text, Textarea } from '@verogic/react'
import { Sparkles } from 'lucide-react'
import type { JSX } from 'react'

import type { VoiceSettings } from './describe-voice.algorithm'
import { DESCRIBE_CONTENT as CONTENT } from './describe-voice.content'
import { useDescribeVoice } from './describe-voice.hook'

/** Props of {@link DescribePanel}. */
export interface DescribePanelProps {
  /** The current speed and transformers. */
  value:    VoiceSettings
  /** Puts new settings into the voice. */
  onChange: (settings: VoiceSettings) => void
}

/**
 * The Describe tab: the person says how the voice should sound, and a local Ollama model
 * changes the speed and the transformers. The changes show as a list to keep or undo.
 *
 * @param props - The current settings and the way to change them.
 * @returns The tab content.
 */
export function DescribePanel ({ value, onChange }: DescribePanelProps): JSX.Element {
  const describe = useDescribeVoice(value, onChange)
  if (describe.models === null) return <Text size='sm' tone='muted'>…</Text>
  if (describe.models.length === 0) {
    return (
      <div className='flex flex-col gap-3'>
        <Text size='sm'>{CONTENT.noOllama}</Text>
        <Button size='sm' variant='outline' onClick={describe.lookAgain}>{CONTENT.retry}</Button>
      </div>
    )
  }
  const options = describe.models.map((model) => ({ value: model, label: model }))

  return (
    <div className='flex flex-col gap-4'>
      <Text size='sm' tone='muted'>{CONTENT.intro}</Text>
      <Field label={CONTENT.modelLabel}>
        <Combobox
          options={options}
          value={options.find((option) => option.value === describe.model) ?? null}
          onValueChange={(option) => { if (option !== null) describe.setModel(option.value) }}
        />
      </Field>
      <Field label={CONTENT.promptLabel}>
        <Textarea rows={3} placeholder={CONTENT.placeholder} value={describe.description} onChange={(event) => { describe.setDescription(event.target.value) }} />
      </Field>
      <Button disabled={describe.asking || describe.description.trim() === ''} onClick={() => { void describe.ask() }}>
        <Sparkles aria-hidden />{describe.asking ? CONTENT.asking : CONTENT.ask}
      </Button>
      {describe.failure !== null && <Text size='sm' tone='muted'>{CONTENT.failed}: {describe.failure}</Text>}
      {describe.changes !== null && (
        <div className='flex flex-col gap-2'>
          <Text size='sm' weight='medium'>{CONTENT.changesTitle}</Text>
          {describe.changes.length === 0
            ? <Text size='sm' tone='muted'>{CONTENT.noChanges}</Text>
            : (
                <ul className='flex flex-col gap-1 text-sm'>
                  {describe.changes.map((change) => (
                    <li key={change.label} className='flex justify-between gap-3'>
                      <span>{change.label}</span>
                      <span className='tabular-nums'><span className='text-muted-foreground'>{change.before}</span> → {change.after}</span>
                    </li>
                  ))}
                </ul>
              )}
          <div className='flex gap-2'>
            <Button size='sm' onClick={describe.keep}>{CONTENT.keep}</Button>
            <Button size='sm' variant='outline' onClick={describe.undo}>{CONTENT.undo}</Button>
          </div>
        </div>
      )}
    </div>
  )
}
