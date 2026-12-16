import { SegmentedControl, SegmentedControlItem, SplitView } from '@verogic/react'
import { useMemo, type JSX } from 'react'

import type { EngineInfo } from '../../integrations/tauri-core'
import { ParlerInstallCard } from './parler-install'
import { ParlerVoicePanel } from './parler-voice'
import { START_PARLER_VOICE } from './voice-blend.algorithm'
import { voiceCatalogue } from './voice-catalogue.algorithm'
import { VOICE_DESIGNER_CONTENT as CONTENT } from './voice-designer.content'
import type { VoiceDesigner as Designer } from './voice-designer.hook'
import { VoiceMixer } from './voice-mixer.component'
import { VoiceSettings } from './voice-settings.component'

/** Props of {@link VoiceDesigner}. */
export interface VoiceDesignerProps {
  designer: Designer
  engine:   EngineInfo | null
}

/**
 * The voice designer: the voices on the left, with Surprise me at their foot, and the voice's
 * settings on the right, with the test sentence at their foot. The File menu
 * opens and saves the recipe, and the window title shows its name.
 *
 * @param props - The designer's state and the engine.
 * @returns The designer view.
 */
export function VoiceDesigner ({ designer, engine }: VoiceDesignerProps): JSX.Element {
  const voices = useMemo(() => voiceCatalogue(engine?.voices ?? []), [engine])

  return (
    <div className='flex h-full min-h-0'>
      <SplitView
        listLabel={CONTENT.voicesLabel}
        detailLabel={CONTENT.designLabel}
        flush
        listDefaultSize={480}
        listMinSize={440}
        detailMinSize={440}
        list={(
          <div className='flex min-h-0 flex-1 flex-col'>
            {designer.parler?.installed === true || designer.voice.engine === 'parler-tts'
              ? (
                  <div className='border-b border-border p-3'>
                    <SegmentedControl
                      fitted
                      aria-label={CONTENT.engineLabel}
                      value={designer.voice.engine ?? 'kokoro'}
                      onValueChange={(value) => { designer.setEngine(value as 'kokoro' | 'parler-tts') }}
                    >
                      <SegmentedControlItem value='kokoro'>{CONTENT.engineKokoro}</SegmentedControlItem>
                      <SegmentedControlItem value='parler-tts'>{CONTENT.engineParler}</SegmentedControlItem>
                    </SegmentedControl>
                  </div>
                )
              : null}
            {designer.parler?.installed === false && designer.voice.engine !== 'parler-tts' && (
              <ParlerInstallCard onInstalled={designer.refreshParler} />
            )}
            {designer.voice.engine === 'parler-tts'
              ? (
                  <ParlerVoicePanel
                    voice={designer.voice.parler ?? START_PARLER_VOICE}
                    gpu={designer.parler?.installed === true && designer.parler.gpu}
                    onChange={designer.setParlerVoice}
                  />
                )
              : (
                  <VoiceMixer
                    voices={voices}
                    blend={designer.voice.blend}
                    language={designer.voice.language}
                    canSurprise={engine !== null}
                    onWeight={designer.setWeight}
                    onSurprise={designer.surprise}
                  />
                )}
          </div>
        )}
        detail={<VoiceSettings designer={designer} engine={engine} />}
      />
    </div>
  )
}
