import { PARLER_SPEAKERS, type ParlerSpeaker, type ParlerStep, type ParlerVoice } from '@voigic/recipe-format'
import { Button, Combobox, Field, Input, SegmentedControl, SegmentedControlItem, Slider, Text } from '@verogic/react'
import { Dices } from 'lucide-react'
import type { JSX } from 'react'

import { PARLER_CONTROLS, PARLER_VOICE_CONTENT as CONTENT, stepWord, type ParlerControl } from './parler-voice.content'

/** Props of {@link ParlerVoicePanel}. */
export interface ParlerVoicePanelProps {
  voice:    ParlerVoice
  /** False when Parler-TTS would run on the processor. */
  gpu:      boolean
  onChange: (voice: ParlerVoice) => void
}

const NO_SPEAKER = ''
const SPEAKER_OPTIONS = [
  { value: NO_SPEAKER, label: CONTENT.noSpeaker, description: CONTENT.noSpeakerDetail },
  ...PARLER_SPEAKERS.map((speaker) => ({ value: speaker, label: speaker })),
]
const SEED_LIMIT = 4_294_967_295

/**
 * The Parler-TTS voice: a named speaker or a male or female voice, a 7-step slider for each feature of the
 * description, and the seed.
 *
 * @param props - The voice, whether a graphics card runs it, and the change handler.
 * @returns The list pane for Parler-TTS.
 */
export function ParlerVoicePanel ({ voice, gpu, onChange }: ParlerVoicePanelProps): JSX.Element {
  const set = (patch: Partial<ParlerVoice>): void => { onChange({ ...voice, ...patch }) }

  return (
    <div className='flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto p-4'>
      <Text size='sm' tone='muted'>{CONTENT.experimental}</Text>
      {gpu ? null : <Text size='sm' tone='muted'>{CONTENT.slowWithoutGpu}</Text>}
      <Field label={CONTENT.speakerLabel} hint={CONTENT.speakerHint}>
        <Combobox
          options={SPEAKER_OPTIONS}
          value={SPEAKER_OPTIONS.find((option) => option.value === (voice.speaker ?? NO_SPEAKER)) ?? null}
          onValueChange={(option) => {
            if (option === null) return
            set(option.value === NO_SPEAKER
              ? { speaker: undefined, gender: voice.gender ?? 'female' }
              : { speaker: option.value as ParlerSpeaker, gender: undefined })
          }}
        />
      </Field>
      {voice.speaker === undefined
        ? (
            <Field label={CONTENT.genderLabel}>
              <SegmentedControl
                fitted
                aria-label={CONTENT.genderLabel}
                value={voice.gender ?? 'female'}
                onValueChange={(value) => { set({ gender: value as 'female' | 'male' }) }}
              >
                <SegmentedControlItem value='female'>{CONTENT.female}</SegmentedControlItem>
                <SegmentedControlItem value='male'>{CONTENT.male}</SegmentedControlItem>
              </SegmentedControl>
            </Field>
          )
        : null}
      {(Object.keys(PARLER_CONTROLS) as ParlerControl[]).map((control) => (
        <Field key={control} label={PARLER_CONTROLS[control].label}>
          <Slider
            aria-label={PARLER_CONTROLS[control].label}
            min={-3}
            max={3}
            step={1}
            showValue
            formatValue={(value) => stepWord(control, value as ParlerStep)}
            value={[voice[control]]}
            onValueChange={([value]) => { set({ [control]: value as ParlerStep }) }}
          />
        </Field>
      ))}
      <Field label={CONTENT.seedLabel} hint={CONTENT.seedHint}>
        <div className='flex gap-2'>
          <Input
            type='number'
            min={0}
            max={SEED_LIMIT}
            value={voice.seed}
            onChange={(event) => {
              const seed = Number(event.target.value)
              if (Number.isSafeInteger(seed) && seed >= 0 && seed <= SEED_LIMIT) set({ seed })
            }}
          />
          <Button variant='secondary' onClick={() => { set({ seed: Math.floor(Math.random() * SEED_LIMIT) }) }}>
            <Dices aria-hidden />
            {CONTENT.newSeed}
          </Button>
        </div>
      </Field>
    </div>
  )
}
