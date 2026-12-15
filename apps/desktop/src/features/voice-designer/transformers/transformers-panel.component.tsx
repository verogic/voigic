import { compactTransformers, EQUALISER_BANDS_HZ, fullTransformers, type FullTransformers, type VoiceTransformers } from '@voigic/recipe-format'
import { Button, Text, type ComboboxOption } from '@verogic/react'
import { RotateCcw } from 'lucide-react'
import type { JSX, ReactNode } from 'react'

import { MelodyControls } from './melody-controls.component'
import { SliderField } from './slider-field.component'
import { TRANSFORMER_RANGES, withBandGain } from './transformers.algorithm'
import { TRANSFORMERS_CONTENT as CONTENT } from './transformers.content'

/** Props of {@link TransformersPanel}. */
export interface TransformersPanelProps {
  /** The transformers of the voice, or none. */
  value:        VoiceTransformers | undefined
  /** Called with the new transformers, or `undefined` when no value changes the voice. */
  onChange:     (next: VoiceTransformers | undefined) => void
  /** The voices that a voice melody can follow. */
  voiceOptions: ComboboxOption[]
}

function Group ({ title, children }: { title: string, children: ReactNode }): JSX.Element {
  return (
    <section className='flex flex-col gap-4'>
      <Text size='sm' weight='medium'>{title}</Text>
      {children}
    </section>
  )
}

/**
 * The Transformers tab of the designer: pitch and formants, the melody, the equaliser, the envelope
 * and the compressor.
 *
 * @param props - The transformers, the change handler and the voices a melody can follow.
 * @returns The panel.
 */
export function TransformersPanel ({ value, onChange, voiceOptions }: TransformersPanelProps): JSX.Element {
  const full = fullTransformers(value)
  const set = <K extends keyof FullTransformers>(key: K, next: FullTransformers[K]): void => {
    onChange(compactTransformers({ ...full, [key]: next }))
  }

  return (
    <div className='flex flex-col gap-6'>
      <Text size='xs' tone='muted'>{CONTENT.intro}</Text>
      <Group title={CONTENT.pitchGroup}>
        <SliderField label={CONTENT.pitchLabel} range={TRANSFORMER_RANGES.pitchSemitones} step={0.5} value={full.pitchSemitones} format={CONTENT.semitones} onSet={(next) => { set('pitchSemitones', next) }} />
        <SliderField label={CONTENT.formantLabel} hint={CONTENT.formantHint} range={TRANSFORMER_RANGES.formantSemitones} step={0.5} value={full.formantSemitones} format={CONTENT.semitones} onSet={(next) => { set('formantSemitones', next) }} />
      </Group>
      <Group title={CONTENT.melodyGroup}>
        <MelodyControls value={full.melody} voiceOptions={voiceOptions} onChange={(melody) => { set('melody', melody) }} />
      </Group>
      <Group title={CONTENT.equaliserGroup}>
        {EQUALISER_BANDS_HZ.map((hz, band) => (
          <SliderField key={hz} label={CONTENT.bandLabel(hz)} range={TRANSFORMER_RANGES.equaliserDb} step={0.5} value={full.equaliserDb[band]} format={CONTENT.decibels} onSet={(next) => { set('equaliserDb', withBandGain(full.equaliserDb, band, next)) }} />
        ))}
      </Group>
      <Group title={CONTENT.envelopeGroup}>
        <SliderField label={CONTENT.attackLabel} hint={CONTENT.attackHint} range={TRANSFORMER_RANGES.attack} step={5} value={full.attack} format={CONTENT.amount} onSet={(next) => { set('attack', next) }} />
        <SliderField label={CONTENT.sustainLabel} hint={CONTENT.sustainHint} range={TRANSFORMER_RANGES.sustain} step={5} value={full.sustain} format={CONTENT.amount} onSet={(next) => { set('sustain', next) }} />
      </Group>
      <Group title={CONTENT.compressionGroup}>
        <SliderField label={CONTENT.compressionLabel} hint={CONTENT.compressionHint} range={TRANSFORMER_RANGES.compression} step={5} value={full.compression} format={CONTENT.percent} onSet={(next) => { set('compression', next) }} />
      </Group>
      <div>
        <Button variant='outline' disabled={value === undefined} onClick={() => { onChange(undefined) }}>
          <RotateCcw aria-hidden />{CONTENT.reset}
        </Button>
      </div>
    </div>
  )
}
