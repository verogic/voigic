import { Button, EmptyState, Text } from '@verogic/react'
import { ListMusic, Play, Square } from 'lucide-react'
import type { JSX } from 'react'

import { NARRATION_CONTENT as CONTENT } from './narration.content'
import type { NarrationState } from './narration.hook'
import { clockTime } from './script-file.algorithm'

/**
 * The blocks of the last narration, each with its time and its own Play button.
 *
 * @param props - The narration state.
 * @param props.narration - The narration state.
 * @returns The block list.
 */
export function NarrationBlocks ({ narration }: { narration: NarrationState }): JSX.Element {
  const { summary, playing } = narration
  if (summary === null) {
    return <EmptyState icon={<ListMusic aria-hidden />} title={CONTENT.noBlocks} description={CONTENT.noBlocksText} />
  }

  return (
    <ol className='flex flex-col divide-y divide-border'>
      {summary.blocks.map((block) => (
        <li key={block.index} className='flex items-start gap-3 py-2'>
          <Button
            size='icon-sm'
            variant='ghost'
            aria-label={playing === block.index ? CONTENT.stopPlaying : CONTENT.playBlock(block.index)}
            onClick={() => { if (playing === block.index) narration.stopPlaying(); else void narration.play(block.index) }}
          >
            {playing === block.index ? <Square aria-hidden /> : <Play aria-hidden />}
          </Button>
          <div className='min-w-0 flex-1'>
            <Text size='sm' className='line-clamp-2'>{block.text}</Text>
            <Text size='xs' tone='muted'>
              {block.index} · {clockTime(block.start)}–{clockTime(block.end)} · {CONTENT.blockSentences(block.sentences)}
            </Text>
          </div>
        </li>
      ))}
    </ol>
  )
}
