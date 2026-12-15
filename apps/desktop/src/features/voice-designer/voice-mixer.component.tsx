import { Badge, Button, EmptyState, SegmentedControl, SegmentedControlItem, Slider, Text } from '@verogic/react'
import { AudioLines, Shuffle } from 'lucide-react'
import { useMemo, useState, type JSX } from 'react'

import { blendShares, type VoiceBlend } from './voice-blend.algorithm'
import type { VoiceInfo } from './voice-catalogue.algorithm'
import { ACCENT_NAMES, GENDER_NAMES, LANGUAGE_SHORT_NAMES, VOICE_DESIGNER_CONTENT as CONTENT } from './voice-designer.content'

/** Props of {@link VoiceMixer}. */
export interface VoiceMixerProps {
  /** Every voice of the engine, sorted. */
  voices:      readonly VoiceInfo[]
  /** The weights. */
  blend:       VoiceBlend
  /** Called when the user moves a slider. */
  onWeight:    (voice: string, weight: number) => void
  /** Whether Surprise me can pick voices: the engine must be ready. */
  canSurprise: boolean
  /** Picks a new random blend. */
  onSurprise:  () => void
}

/**
 * The list of Kokoro's voices, each with a weight slider and its share of the blend, with the
 * filter on top and Surprise me at the foot.
 *
 * @param props - The voices, the weights and the change handler.
 * @returns The list pane.
 */
export function VoiceMixer ({ voices, blend, onWeight, canSurprise, onSurprise }: VoiceMixerProps): JSX.Element {
  const [filter, setFilter] = useState<'blend' | 'en-gb' | 'en-us' | 'pt-br' | 'all'>('blend')
  const shares = useMemo(() => blendShares(blend), [blend])
  const shown = voices.filter((voice) => {
    if (filter === 'blend') return (blend[voice.id] ?? 0) > 0
    if (filter === 'all') return true

    return voice.language === filter
  })

  return (
    <div className='flex min-h-0 flex-1 flex-col'>
      <div className='border-b border-border p-3'>
        <SegmentedControl
          fitted
          aria-label={CONTENT.filterLabel}
          value={filter}
          onValueChange={(value) => { setFilter(value as typeof filter) }}
        >
          <SegmentedControlItem value='blend'>{CONTENT.filterBlend}</SegmentedControlItem>
          <SegmentedControlItem value='en-gb'>{LANGUAGE_SHORT_NAMES['en-gb']}</SegmentedControlItem>
          <SegmentedControlItem value='en-us'>{LANGUAGE_SHORT_NAMES['en-us']}</SegmentedControlItem>
          <SegmentedControlItem value='pt-br'>{LANGUAGE_SHORT_NAMES['pt-br']}</SegmentedControlItem>
          <SegmentedControlItem value='all'>{CONTENT.filterAll}</SegmentedControlItem>
        </SegmentedControl>
      </div>
      <div className='min-h-0 flex-1 overflow-y-auto'>
        {shown.length === 0
          ? (
              <EmptyState
                className='m-4'
                icon={<AudioLines aria-hidden />}
                title={CONTENT.emptyBlendTitle}
                description={CONTENT.emptyBlendText}
              />
            )
          : (
              <ul className='divide-y divide-border'>
                {shown.map((voice) => {
                  const weight = blend[voice.id] ?? 0
                  const share = shares[voice.id]

                  return (
                    <li key={voice.id} className='grid grid-cols-[minmax(0,9rem)_1fr_3.5rem] items-center gap-3 px-3 py-2'>
                      <div className='min-w-0'>
                        <Text as='div' size='sm' weight='medium' truncate>{voice.name}</Text>
                        <Text as='div' size='xs' tone='muted' truncate>
                          {voice.accent === null ? voice.id : ACCENT_NAMES[voice.accent]}
                          {voice.gender === null ? '' : ` · ${GENDER_NAMES[voice.gender]}`}
                        </Text>
                      </div>
                      <Slider
                        aria-label={CONTENT.weightLabel(voice.name)}
                        min={0}
                        max={100}
                        step={5}
                        value={[Math.round(weight * 100)]}
                        onValueChange={([value]) => { onWeight(voice.id, value / 100) }}
                      />
                      {share === undefined
                        ? <Text as='span' size='xs' tone='muted' className='text-end'>{CONTENT.out}</Text>
                        : <Badge variant='brand' className='justify-self-end tabular-nums'>{CONTENT.share(share)}</Badge>}
                    </li>
                  )
                })}
              </ul>
            )}
      </div>
      <div className='border-t border-border p-3'>
        <Button variant='outline' className='w-full' disabled={!canSurprise} onClick={onSurprise}><Shuffle aria-hidden />{CONTENT.surprise}</Button>
      </div>
    </div>
  )
}
