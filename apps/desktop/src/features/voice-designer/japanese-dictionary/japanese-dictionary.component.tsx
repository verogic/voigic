import { Button, Text } from '@verogic/react'
import type { JSX } from 'react'

import { JAPANESE_DICTIONARY_CONTENT as CONTENT } from './japanese-dictionary.content'
import { useJapaneseDictionary } from './japanese-dictionary.hook'

/** Props of {@link JapaneseDictionaryNotice}. */
export interface JapaneseDictionaryNoticeProps {
  /** `true` when the voice speaks Japanese. */
  needed: boolean
}

/**
 * Asks to install the Japanese dictionary when the voice speaks Japanese and the dictionary is
 * missing. It shows nothing otherwise.
 *
 * @param props - Whether the voice speaks Japanese.
 * @returns The notice, or nothing.
 */
export function JapaneseDictionaryNotice ({ needed }: JapaneseDictionaryNoticeProps): JSX.Element | null {
  const { state, plan, failure, install } = useJapaneseDictionary(needed)
  if (!needed || state === 'checking' || state === 'installed') return null
  const megabytes = Math.round((plan?.sizeBytes ?? 0) / 1_000_000)

  return (
    <div className='flex flex-col gap-2 rounded-md border p-3'>
      <Text size='sm'>{CONTENT.needed(megabytes)}</Text>
      {state === 'failed' && <Text size='sm' tone='muted'>{CONTENT.failed}: {failure}</Text>}
      <Button size='sm' disabled={state === 'installing'} onClick={() => { void install() }}>
        {state === 'installing' ? CONTENT.installing : CONTENT.install}
      </Button>
    </div>
  )
}
