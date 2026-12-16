import type { VoiceLanguage } from '@voigic/recipe-format'
import { Button, Code, Combobox, Field, Inspector, Slider, Text, Textarea } from '@verogic/react'
import { Play, Square } from 'lucide-react'
import { useMemo, type JSX } from 'react'

import type { EngineInfo } from '../../integrations/tauri-core'
import { CompareSlots } from './compare-slots.component'
import { DescribePanel } from './describe'
import { JapaneseDictionaryNotice } from './japanese-dictionary'
import { TransformersPanel } from './transformers'
import { blendEntries, blendShares, SPEED_RANGE } from './voice-blend.algorithm'
import { describeVoice } from './voice-catalogue.algorithm'
import { ACCENT_NAMES, GENDER_NAMES, LANGUAGE_NAMES, VOICE_DESIGNER_CONTENT as CONTENT } from './voice-designer.content'
import type { VoiceDesigner } from './voice-designer.hook'

/** Props of {@link VoiceSettings}. */
export interface VoiceSettingsProps {
  designer: VoiceDesigner
  engine:   EngineInfo | null
}

const LANGUAGE_OPTIONS = (Object.keys(LANGUAGE_NAMES) as VoiceLanguage[]).map((language) => ({ value: language, label: LANGUAGE_NAMES[language] }))
/** Parler-TTS speaks English only. */
const PARLER_LANGUAGE_OPTIONS = LANGUAGE_OPTIONS.filter((option) => option.value === 'en-gb' || option.value === 'en-us')

/**
 * The detail pane of the designer: the pronunciation, the speed and the blend, the transformers, the A/B comparison
 * and the recipe, with the test sentence and the Play button at the foot.
 *
 * @param props - The designer and the engine.
 * @returns The inspector.
 */
export function VoiceSettings ({ designer, engine }: VoiceSettingsProps): JSX.Element {
  const { voice, recipe } = designer
  const entries = blendEntries(voice.blend)
  const shares = useMemo(() => blendShares(voice.blend), [voice.blend])
  const voiceOptions = useMemo(() => (engine?.voices ?? []).map((id) => {
    const info = describeVoice(id)
    const about = [info.accent === null ? null : ACCENT_NAMES[info.accent], info.gender === null ? null : GENDER_NAMES[info.gender]].filter((part) => part !== null).join(', ')

    return { value: id, label: info.name, description: about === '' ? id : `${about} · ${id}` }
  }), [engine?.voices])
  const isParler = voice.engine === 'parler-tts'
  const languageOptions = isParler ? PARLER_LANGUAGE_OPTIONS : LANGUAGE_OPTIONS
  const subtitle = CONTENT.subtitle(entries.length, LANGUAGE_NAMES[voice.language], CONTENT.speedValue(voice.speed))

  const voiceTab = (
    <div className='flex flex-col gap-5'>
      <Field label={CONTENT.languageLabel}>
        <Combobox
          options={languageOptions}
          value={languageOptions.find((option) => option.value === voice.language) ?? null}
          onValueChange={(option) => { if (option !== null) designer.setLanguage(option.value as VoiceLanguage) }}
        />
      </Field>
      <JapaneseDictionaryNotice needed={voice.language === 'ja'} />
      <Field label={CONTENT.speedLabel}>
        <Slider
          aria-label={CONTENT.speedLabel}
          min={SPEED_RANGE.min * 100}
          max={SPEED_RANGE.max * 100}
          step={5}
          marks={[{ value: 50, label: '0.5×' }, { value: 100, label: '1×' }, { value: 150, label: '1.5×' }, { value: 200, label: '2×' }]}
          showValue
          formatValue={(value) => CONTENT.speedValue(value / 100)}
          value={[Math.round(voice.speed * 100)]}
          onValueChange={([value]) => { designer.setSpeed(value / 100) }}
        />
      </Field>
      <div className={isParler ? 'hidden' : 'flex flex-col gap-2'}>
        <Text size='sm' weight='medium'>{CONTENT.blendLabel}</Text>
        {entries.length === 0
          ? <Text size='sm' tone='muted'>{CONTENT.emptyBlendText}</Text>
          : (
              <ul className='flex flex-col gap-1'>
                {entries.map((entry) => (
                  <li key={entry.voice} className='flex items-center justify-between gap-3 text-sm'>
                    <span>{describeVoice(entry.voice).name} <span className='text-muted-foreground'>({entry.voice})</span></span>
                    <span className='tabular-nums'>{CONTENT.share(shares[entry.voice])}</span>
                  </li>
                ))}
              </ul>
            )}
      </div>
    </div>
  )

  const recipeTab = (
    <dl className='flex flex-col gap-3 text-sm'>
      <div>
        <dt className='text-muted-foreground'>{CONTENT.recipeFile}</dt>
        <dd className='selectable break-all'>{designer.file ?? CONTENT.recipeNoFile}</dd>
      </div>
      <div>
        <dt className='text-muted-foreground'>{CONTENT.engine}</dt>
        <dd>kokoro {engine?.version ?? '1.0'}</dd>
      </div>
      <div>
        <dt className='text-muted-foreground'>{CONTENT.modelSha}</dt>
        <dd className='selectable break-all'><Code>{engine?.modelSha256 ?? '…'}</Code></dd>
      </div>
      {recipe !== null && (
        <pre className='selectable overflow-x-auto rounded-md bg-muted p-3 font-mono text-xs'>{JSON.stringify(recipe, null, 2)}</pre>
      )}
    </dl>
  )

  const footer = (
    <div className='flex flex-col gap-2'>
      <Field label={CONTENT.sentenceLabel}>
        <Textarea rows={3} value={designer.sentence} onChange={(event) => { designer.setSentence(event.target.value) }} />
      </Field>
      <div className='flex items-center gap-3'>
        {designer.speaking
          ? <Button variant='outline' onClick={designer.stop}><Square aria-hidden />{CONTENT.stop}</Button>
          : (
              <Button disabled={recipe === null || designer.sentence.trim() === ''} onClick={() => { void designer.play() }}>
                <Play aria-hidden />{CONTENT.play}
              </Button>
            )}
        {designer.speaking && <Text as='span' size='sm' tone='muted'>{CONTENT.speaking}</Text>}
      </div>
    </div>
  )

  return (
    <Inspector
      className='min-h-0 flex-1'
      title={voice.name}
      subtitle={subtitle}
      hue='pink'
      tabs={[
        { value: 'voice', label: CONTENT.tabVoice, content: voiceTab },
        {
          value:   'transformers',
          label:   CONTENT.tabTransformers,
          content: <TransformersPanel value={voice.transformers} voiceOptions={voiceOptions} onChange={designer.setTransformers} />,
        },
        {
          value:   'describe',
          label:   CONTENT.tabDescribe,
          content: <DescribePanel value={{ speed: voice.speed, transformers: voice.transformers }} onChange={designer.setSettings} />,
        },
        {
          value:   'compare',
          label:   CONTENT.tabCompare,
          content: (
            <CompareSlots
              slots={designer.slots}
              canKeep={recipe !== null}
              speaking={designer.speaking}
              onKeep={designer.keep}
              onPlay={(kept) => { void designer.play(kept) }}
              onUse={designer.use}
            />
          ),
        },
        { value: 'recipe', label: CONTENT.tabRecipe, content: recipeTab },
      ]}
      footer={footer}
    />
  )
}
