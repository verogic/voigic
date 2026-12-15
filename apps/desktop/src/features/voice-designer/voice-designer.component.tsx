import { Badge, Button, Input, SplitView } from '@verogic/react'
import { FolderOpen, Save, Shuffle } from 'lucide-react'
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
 * The voice designer: the recipe's name and file actions on top, the voices on the left and the
 * voice's settings on the right.
 *
 * @param props - The designer's state and the engine.
 * @returns The designer view.
 */
export function VoiceDesigner ({ designer, engine }: VoiceDesignerProps): JSX.Element {
  const voices = useMemo(() => voiceCatalogue(engine?.voices ?? []), [engine])

  return (
    <div className='flex h-full min-h-0 flex-col'>
      <div className='flex items-center gap-2 border-b border-border px-3 py-2'>
        <Input
          aria-label={CONTENT.nameLabel}
          className='max-w-72'
          value={designer.voice.name}
          onChange={(event) => { designer.setName(event.target.value) }}
        />
        {designer.dirty || designer.file === null
          ? <Badge variant='warning' dot>{CONTENT.unsaved}</Badge>
          : <Badge variant='success' dot>{CONTENT.saved}</Badge>}
        <div className='ms-auto flex items-center gap-2'>
          <Button variant='outline' disabled={engine === null} onClick={designer.surprise}><Shuffle aria-hidden />{CONTENT.surprise}</Button>
          <Button variant='ghost' onClick={() => { void designer.open() }}><FolderOpen aria-hidden />{CONTENT.open}</Button>
          <Button variant='outline' disabled={designer.recipe === null} onClick={() => { void designer.save(false) }}><Save aria-hidden />{CONTENT.save}</Button>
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
