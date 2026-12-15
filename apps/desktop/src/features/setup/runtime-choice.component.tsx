import { Badge, Button, Card, CardContent, CardHeader, CardTitle, Code, CopyButton, SegmentedControl, SegmentedControlItem, Text } from '@verogic/react'
import type { JSX } from 'react'

import type { InstallPlan, RuntimeStatus } from '../../integrations/tauri-core'
import { megabytes } from './install-size.mapper'
import { CHOICE_NAMES, SETUP_CONTENT as CONTENT } from './setup.content'
import type { RuntimeChoice } from './setup-wizard.hook'

/** Props of {@link RuntimeChoiceCard}. */
export interface RuntimeChoiceCardProps {
  status:   RuntimeStatus
  plan:     InstallPlan | undefined
  choice:   RuntimeChoice
  folder:   string | undefined
  onChoose: (choice: RuntimeChoice) => void
  onFolder: () => void
}

const CHOICES: readonly RuntimeChoice[] = ['install', 'command', 'have', 'later']

/**
 * One part that voigic needs: found, or missing with its plan (address, size, licence, folder) and
 * the four choices.
 *
 * @param props - The status, the plan, the choice and the handlers.
 * @returns The card.
 */
export function RuntimeChoiceCard ({ status, plan, choice, folder, onChoose, onFolder }: RuntimeChoiceCardProps): JSX.Element {
  if (status.found) {
    return (
      <Card>
        <CardContent className='flex items-center gap-3 py-3'>
          <Text as='span' weight='medium'>{status.title}</Text>
          <Badge variant='success' dot>{CONTENT.found}</Badge>
          <Text as='span' size='xs' tone='muted' truncate className='selectable ms-auto max-w-96'>{status.path}</Text>
        </CardContent>
      </Card>
    )
  }
  const files = plan?.files.map((file) => file.name).join(' and ') ?? ''

  return (
    <Card>
      <CardHeader className='flex flex-row items-center gap-3'>
        <CardTitle>{status.title}{plan === undefined ? '' : ` ${plan.version}`}</CardTitle>
        <Badge variant='warning' dot>{CONTENT.missing}</Badge>
      </CardHeader>
      <CardContent className='flex flex-col gap-3'>
        {plan !== undefined && (
          <dl className='grid grid-cols-[6rem_1fr] gap-x-3 gap-y-1 text-sm'>
            {plan.packageCommands.length > 0
              ? (
                  <>
                    <dt className='text-muted-foreground'>{CONTENT.package}</dt>
                    <dd className='flex flex-col gap-1'>{plan.packageCommands.map((command) => <Code key={command} className='selectable w-fit'>{command}</Code>)}</dd>
                  </>
                )
              : (
                  <>
                    <dt className='text-muted-foreground'>{CONTENT.files}</dt>
                    <dd>{plan.files.map((file) => `${file.name} (${megabytes(file.sizeBytes)})`).join(', ')}</dd>
                  </>
                )}
            <dt className='text-muted-foreground'>{CONTENT.licence}</dt>
            <dd>{plan.licence}</dd>
            <dt className='text-muted-foreground'>{CONTENT.source}</dt>
            <dd className='selectable break-all'>{plan.source}</dd>
            {plan.packageCommands.length === 0 && (
              <>
                <dt className='text-muted-foreground'>{CONTENT.folder}</dt>
                <dd className='selectable break-all'>{plan.folder}</dd>
              </>
            )}
          </dl>
        )}
        {plan?.needsAdmin === true && <Text size='sm' tone='muted'>{CONTENT.adminNote}</Text>}
        <SegmentedControl fitted aria-label={CONTENT.choiceLabel(status.title)} value={choice} onValueChange={(value) => { onChoose(value as RuntimeChoice) }}>
          {CHOICES.map((item) => <SegmentedControlItem key={item} value={item}>{CHOICE_NAMES[item]}</SegmentedControlItem>)}
        </SegmentedControl>
        {choice === 'command' && plan !== undefined && (
          <div className='flex flex-col gap-2'>
            <Text size='sm' tone='muted'>{CONTENT.commandIntro}</Text>
            {[plan.command, ...plan.otherCommands].map((command, index) => (
              <div key={command} className='flex items-center gap-2'>
                {index === 1 && <Text as='span' size='xs' tone='muted'>{CONTENT.orCommand}</Text>}
                <Code className='selectable'>{command}</Code>
                <CopyButton size='icon-sm' variant='ghost' value={command} />
              </div>
            ))}
          </div>
        )}
        {choice === 'have' && plan !== undefined && plan.packageCommands.length > 0 && (
          <Text size='sm' tone='muted'>{CONTENT.haveSystem}</Text>
        )}
        {choice === 'have' && (plan === undefined || plan.packageCommands.length === 0) && (
          <div className='flex flex-col gap-2'>
            <Text size='sm' tone='muted'>{CONTENT.haveIntro(files)}</Text>
            <div className='flex items-center gap-2'>
              <Button size='sm' variant='outline' onClick={onFolder}>{CONTENT.chooseFolder}</Button>
              <Text as='span' size='sm' tone={folder === undefined ? 'muted' : 'default'} truncate className='selectable'>{folder ?? CONTENT.noFolder}</Text>
            </div>
          </div>
        )}
        {choice === 'later' && <Text size='sm' tone='muted'>{CONTENT.laterIntro}</Text>}
      </CardContent>
    </Card>
  )
}
