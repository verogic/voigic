import type { VoiceRecipe } from '@voigic/recipe-format'
import { Button, Card, CardContent, CardHeader, CardTitle, Text } from '@verogic/react'
import type { JSX } from 'react'

import { blendShares } from './voice-blend.algorithm'
import { describeVoice } from './voice-catalogue.algorithm'
import { LANGUAGE_NAMES, VOICE_DESIGNER_CONTENT as CONTENT } from './voice-designer.content'
import type { CompareSlot } from './voice-designer.hook'

/** Props of {@link CompareSlots}. */
export interface CompareSlotsProps {
  slots:    Partial<Record<CompareSlot, VoiceRecipe>>
  canKeep:  boolean
  speaking: boolean
  onKeep:   (slot: CompareSlot) => void
  onPlay:   (recipe: VoiceRecipe) => void
  onUse:    (slot: CompareSlot) => void
}

/**
 * Describes a recipe in one line: its voices and shares, its pronunciation and speed.
 *
 * @param recipe - The recipe.
 * @returns The line.
 */
function summary (recipe: VoiceRecipe): string {
  const shares = blendShares(Object.fromEntries(recipe.blend.map((entry) => [entry.voice, entry.weight])))
  const voices = recipe.blend.map((entry) => `${describeVoice(entry.voice).name} ${shares[entry.voice]} %`).join(', ')

  return `${voices} · ${LANGUAGE_NAMES[recipe.language]} · ${CONTENT.speedValue(recipe.speed)}`
}

/**
 * The A/B comparison: two kept recipes, played on the same test sentence.
 *
 * @param props - The slots and the actions.
 * @returns The comparison.
 */
export function CompareSlots ({ slots, canKeep, speaking, onKeep, onPlay, onUse }: CompareSlotsProps): JSX.Element {
  return (
    <div className='flex flex-col gap-3'>
      <Text size='sm' tone='muted'>{CONTENT.compareIntro}</Text>
      {(['A', 'B'] as const).map((slot) => {
        const kept = slots[slot]

        return (
          <Card key={slot}>
            <CardHeader>
              <CardTitle>{slot}</CardTitle>
            </CardHeader>
            <CardContent className='flex flex-col gap-3'>
              <Text size='sm' tone={kept === undefined ? 'muted' : 'default'}>
                {kept === undefined ? CONTENT.emptySlot : summary(kept)}
              </Text>
              <div className='flex flex-wrap gap-2'>
                <Button size='sm' variant='outline' disabled={!canKeep} onClick={() => { onKeep(slot) }}>{CONTENT.keepAs(slot)}</Button>
                <Button size='sm' variant='outline' disabled={kept === undefined || speaking} onClick={() => { if (kept !== undefined) onPlay(kept) }}>
                  {CONTENT.playSlot(slot)}
                </Button>
                <Button size='sm' variant='ghost' disabled={kept === undefined} onClick={() => { onUse(slot) }}>{CONTENT.applySlot(slot)}</Button>
              </div>
            </CardContent>
          </Card>
        )
      })}
    </div>
  )
}
