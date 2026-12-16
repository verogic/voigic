import { Button, Progress, Text } from '@verogic/react'
import type { JSX } from 'react'

import { PARLER_INSTALL_CONTENT as CONTENT } from './parler-install.content'
import { useParlerInstall } from './parler-install.hook'

/** Props of {@link ParlerInstallCard}. */
export interface ParlerInstallCardProps {
  /** Called when Parler-TTS is installed. */
  onInstalled: () => void
}

/**
 * Offers to install the experimental Parler-TTS engine, with the download size and the progress.
 *
 * @param props - What to do once it is installed.
 * @returns The card.
 */
export function ParlerInstallCard ({ onInstalled }: ParlerInstallCardProps): JSX.Element {
  const { state, sizeBytes, progress, failure, install, cancel } = useParlerInstall(onInstalled)
  const percent = progress === null || progress.totalBytes === 0 ? 0 : Math.round(progress.doneBytes / progress.totalBytes * 100)

  return (
    <div className='flex flex-col gap-2 border-b border-border p-3'>
      <Text size='sm' weight='medium'>{CONTENT.title}</Text>
      <Text size='sm' tone='muted'>{CONTENT.about((sizeBytes / 1e9).toFixed(1))}</Text>
      <Text size='sm' tone='muted'>{CONTENT.gpu}</Text>
      {state === 'installing' && progress !== null && (
        <>
          <Progress value={percent} aria-label={CONTENT.installing} />
          <Text size='sm' tone='muted'>{CONTENT.step(progress.step, progress.file, percent)}</Text>
        </>
      )}
      {state === 'failed' && <Text size='sm' tone='muted'>{CONTENT.failed}: {failure}</Text>}
      <div className='flex gap-2'>
        <Button size='sm' disabled={state === 'installing'} onClick={() => { void install() }}>
          {state === 'installing' ? CONTENT.installing : CONTENT.install}
        </Button>
        {state === 'installing' && <Button size='sm' variant='outline' onClick={cancel}>{CONTENT.cancel}</Button>}
      </div>
    </div>
  )
}
