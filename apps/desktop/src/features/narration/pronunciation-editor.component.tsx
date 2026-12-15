import { Button, Input, Text } from '@verogic/react'
import { FolderOpen, Plus, Save, X } from 'lucide-react'
import type { JSX } from 'react'

import { NARRATION_CONTENT as CONTENT } from './narration.content'
import type { NarrationState } from './narration.hook'

/**
 * The pronunciation list of the script: a word and how to say it, one row each.
 *
 * @param props - The narration state.
 * @param props.narration - The narration state.
 * @returns The editor.
 */
export function PronunciationEditor ({ narration }: { narration: NarrationState }): JSX.Element {
  return (
    <div className='flex flex-col gap-3'>
      <Text size='sm' tone='muted'>{CONTENT.wordsHint}</Text>
      {narration.entries.length > 0 && (
        <div className='grid grid-cols-[1fr_1fr_auto] items-center gap-2'>
          <Text size='xs' weight='medium'>{CONTENT.wordLabel}</Text>
          <Text size='xs' weight='medium'>{CONTENT.sayLabel}</Text>
          <span />
          {narration.entries.map((entry, index) => (
            // The rows have no id of their own; their order is their identity.
            // eslint-disable-next-line @eslint-react/no-array-index-key
            <div key={index} className='contents'>
              <Input aria-label={`${CONTENT.wordLabel} ${index + 1}`} value={entry.word} onChange={(event) => { narration.setEntry(index, { ...entry, word: event.target.value }) }} />
              <Input aria-label={`${CONTENT.sayLabel} ${index + 1}`} value={entry.say} onChange={(event) => { narration.setEntry(index, { ...entry, say: event.target.value }) }} />
              <Button size='icon-sm' variant='ghost' aria-label={CONTENT.removeWord(entry.word)} onClick={() => { narration.removeEntry(index) }}><X aria-hidden /></Button>
            </div>
          ))}
        </div>
      )}
      <div className='flex flex-wrap gap-2'>
        <Button size='sm' variant='outline' onClick={narration.addEntry}><Plus aria-hidden />{CONTENT.addWord}</Button>
        <Button size='sm' variant='ghost' onClick={() => { void narration.openPronunciations() }}><FolderOpen aria-hidden />{CONTENT.openWords}</Button>
        <Button size='sm' variant='ghost' disabled={narration.entries.length === 0} onClick={() => { void narration.savePronunciations() }}><Save aria-hidden />{CONTENT.saveWords}</Button>
      </div>
    </div>
  )
}
