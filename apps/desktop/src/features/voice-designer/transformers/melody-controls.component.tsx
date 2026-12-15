import type { Melody, MusicalScale } from '@voigic/recipe-format'
import { Button, Combobox, Field, SegmentedControl, SegmentedControlItem, Text, type ComboboxOption } from '@verogic/react'
import { Dices } from 'lucide-react'
import type { JSX } from 'react'

import { SliderField } from './slider-field.component'
import { startMelody, TRANSFORMER_RANGES } from './transformers.algorithm'
import { TRANSFORMERS_CONTENT as CONTENT } from './transformers.content'

/** Props of {@link MelodyControls}. */
export interface MelodyControlsProps {
  /** The melody, or none. */
  value:        Melody | undefined
  /** The voices that a voice melody can follow. */
  voiceOptions: ComboboxOption[]
  /** Called with the new melody, or `undefined` to turn it off. */
  onChange:     (next: Melody | undefined) => void
}

const SCALES: readonly MusicalScale[] = ['pentatonic', 'major', 'minor', 'blues', 'chromatic']

/** A new seed for the notes: a whole number that fits the recipe format. */
function newSeed (): number {
  return Math.floor(Math.random() * 4_294_967_296)
}

/**
 * The melody controls: off, notes from a scale, or the pitch line of another voice.
 *
 * @param props - The melody, the voices and the change handler.
 * @returns The controls.
 */
export function MelodyControls ({ value, voiceOptions, onChange }: MelodyControlsProps): JSX.Element {
  const set = (patch: Partial<Melody>): void => {
    if (value !== undefined) onChange({ ...value, ...patch })
  }
  const pickSource = (source: string): void => {
    onChange(source === 'off' ? undefined : startMelody(source as Melody['source'], newSeed()))
  }

  return (
    <>
      <Text size='xs' tone='muted'>{CONTENT.melodyHint}</Text>
      <SegmentedControl fitted value={value?.source ?? 'off'} onValueChange={pickSource}>
        <SegmentedControlItem value='off'>{CONTENT.melodyOff}</SegmentedControlItem>
        <SegmentedControlItem value='notes'>{CONTENT.melodyNotes}</SegmentedControlItem>
        <SegmentedControlItem value='voice'>{CONTENT.melodyVoice}</SegmentedControlItem>
      </SegmentedControl>
      {value?.source === 'notes' && (
        <>
          <Field label={CONTENT.scaleLabel}>
            <SegmentedControl fitted value={value.scale ?? 'pentatonic'} onValueChange={(scale) => { set({ scale: scale as MusicalScale }) }}>
              {SCALES.map((scale) => <SegmentedControlItem key={scale} value={scale}>{CONTENT.scaleNames[scale]}</SegmentedControlItem>)}
            </SegmentedControl>
          </Field>
          <SliderField label={CONTENT.rangeLabel} range={TRANSFORMER_RANGES.rangeSemitones} step={1} value={value.rangeSemitones ?? 12} format={CONTENT.semitones} onSet={(rangeSemitones) => { set({ rangeSemitones }) }} />
          <SliderField label={CONTENT.rateLabel} range={TRANSFORMER_RANGES.notesPerSecond} step={0.5} value={value.notesPerSecond ?? 4} format={CONTENT.rateValue} onSet={(notesPerSecond) => { set({ notesPerSecond }) }} />
          <div className='flex items-center gap-3'>
            <Button variant='outline' onClick={() => { set({ seed: newSeed() }) }}><Dices aria-hidden />{CONTENT.newNotes}</Button>
            <Text as='span' size='xs' tone='muted'>{CONTENT.seedLabel(value.seed ?? 0)}</Text>
          </div>
        </>
      )}
      {value?.source === 'voice' && (
        <>
          <Field label={CONTENT.voiceLabel} hint={CONTENT.voiceHint}>
            <Combobox
              options={voiceOptions}
              value={voiceOptions.find((option) => option.value === value.voice) ?? null}
              onValueChange={(option) => { if (option !== null) set({ voice: option.value }) }}
            />
          </Field>
          <SliderField label={CONTENT.depthLabel} hint={CONTENT.depthHint} range={TRANSFORMER_RANGES.depth} step={10} value={value.depth ?? 100} format={CONTENT.percent} onSet={(depth) => { set({ depth }) }} />
        </>
      )}
      {value !== undefined && (
        <>
          <SliderField label={CONTENT.amountLabel} range={TRANSFORMER_RANGES.melodyAmount} step={5} value={value.amount} format={CONTENT.percent} onSet={(amount) => { set({ amount }) }} />
          <SliderField label={CONTENT.glideLabel} range={TRANSFORMER_RANGES.glideMs} step={5} value={value.glideMs} format={CONTENT.milliseconds} onSet={(glideMs) => { set({ glideMs }) }} />
        </>
      )}
    </>
  )
}
