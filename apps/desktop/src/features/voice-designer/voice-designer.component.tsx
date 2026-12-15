import { Button, SplitView } from '@verogic/react'
import { Shuffle } from 'lucide-react'
import { useMemo, type JSX } from 'react'

import type { EngineInfo } from '../../integrations/tauri-core'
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
 * The voice designer: the voices on the left and the voice's settings on the right. The File menu
 * opens and saves the recipe, and the window title shows its name.
 *
 * @param props - The designer's state and the engine.
 * @returns The designer view.
 */
export function VoiceDesigner ({ designer, engine }: VoiceDesignerProps): JSX.Element {
  const voices = useMemo(() => voiceCatalogue(engine?.voices ?? []), [engine])

  return (
    <div className='flex h-full min-h-0 flex-col'>
      <div className='flex items-center gap-2 border-b border-border px-3 py-2'>
        <div className='ms-auto flex items-center gap-2'>
          <Button variant='outline' disabled={engine === null} onClick={designer.surprise}><Shuffle aria-hidden />{CONTENT.surprise}</Button>
        </div>
      </div>
      <div className='flex min-h-0 flex-1'>
        <SplitView
          listLabel={CONTENT.voicesLabel}
          detailLabel={CONTENT.designLabel}
          listDefaultSize={480}
          listMinSize={420}
          list={<VoiceMixer voices={voices} blend={designer.voice.blend} onWeight={designer.setWeight} />}
          detail={<VoiceSettings designer={designer} engine={engine} />}
        />
      </div>
    </div>
  )
}
