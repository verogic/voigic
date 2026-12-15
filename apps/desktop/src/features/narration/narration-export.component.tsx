import { Button, Code, CopyButton, Field, Input, Switch, Text } from '@verogic/react'
import { Download } from 'lucide-react'
import { useId, type JSX } from 'react'

import { NARRATION_CONTENT as CONTENT } from './narration.content'
import type { NarrationState } from './narration.hook'

/**
 * The export of the last narration: the file name, the MP3 choice and the written files.
 *
 * @param props - The narration state.
 * @param props.narration - The narration state.
 * @returns The export panel.
 */
export function NarrationExport ({ narration }: { narration: NarrationState }): JSX.Element {
  const mp3Id = useId()
  const ffmpeg = narration.tools?.ffmpeg ?? null

  return (
    <div className='flex flex-col gap-4'>
      <Field label={CONTENT.exportNameLabel} hint={CONTENT.exportNameHint}>
        <Input value={narration.exportName} onChange={(event) => { narration.setExportName(event.target.value) }} />
      </Field>
      <div className='flex flex-col gap-2'>
        <div className='flex items-center gap-2'>
          <Switch id={mp3Id} checked={narration.mp3 && ffmpeg !== null} disabled={ffmpeg === null} onCheckedChange={narration.setMp3} />
          <label htmlFor={mp3Id} className='text-sm'>{CONTENT.mp3Label}</label>
        </div>
        {ffmpeg === null
          ? (
              <>
                <Text size='xs' tone='muted'>{CONTENT.mp3Missing}</Text>
                <div className='flex items-center gap-2'>
                  <Code className='selectable'>{narration.tools?.ffmpegCommand ?? ''}</Code>
                  <CopyButton value={narration.tools?.ffmpegCommand ?? ''} />
                </div>
              </>
            )
          : <Text size='xs' tone='muted' truncate className='selectable'>{CONTENT.mp3Found(ffmpeg)}</Text>}
      </div>
      <div>
        <Button variant='outline' disabled={narration.summary === null || narration.stale} onClick={() => { void narration.exportFiles() }}>
          <Download aria-hidden />{CONTENT.exportFiles}
        </Button>
      </div>
      {narration.exported !== null && (
        <div className='flex flex-col gap-1'>
          <Text size='xs' weight='medium'>{CONTENT.exported}</Text>
          <ul className='selectable text-xs text-muted-foreground'>
            {narration.exported.map((file) => <li key={file} className='truncate'>{file}</li>)}
          </ul>
        </div>
      )}
    </div>
  )
}
