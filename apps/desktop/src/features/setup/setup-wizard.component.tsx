import { Alert, Badge, Button, Heading, ProductLogo, Progress, Spinner, Stepper, Text } from '@verogic/react'
import type { JSX } from 'react'

import { percentDone } from './install-size.mapper'
import { RuntimeChoiceCard } from './runtime-choice.component'
import { SETUP_CONTENT as CONTENT, STEP_NAMES } from './setup.content'
import { useSetupWizard, type InstallState } from './setup-wizard.hook'

/** Props of {@link SetupWizard}. */
export interface SetupWizardProps {
  /** Called when the user leaves the wizard. */
  onDone: () => void
}

const STATE_BADGES: Record<InstallState, { variant: 'secondary' | 'info' | 'success' | 'danger', label: string }> = {
  waiting:    { variant: 'secondary', label: CONTENT.waiting },
  installing: { variant: 'info', label: CONTENT.installing },
  installed:  { variant: 'success', label: CONTENT.installed },
  failed:     { variant: 'danger', label: CONTENT.failed },
}

/**
 * The first-start wizard: what voigic needs and the user's choice for each part, the installs with
 * their progress, and the device check.
 *
 * @param props - The handler that closes the wizard.
 * @returns The wizard.
 */
export function SetupWizard ({ onDone }: SetupWizardProps): JSX.Element {
  const wizard = useSetupWizard()
  const { report } = wizard
  const titleOf = (runtime: string): string => report?.runtimes.find((status) => status.runtime === runtime)?.title ?? runtime

  return (
    <div className='mx-auto flex h-full w-full max-w-3xl flex-col gap-5 overflow-y-auto p-6'>
      <div className='flex items-center gap-3'>
        <ProductLogo product='voigic' alt='' className='size-8' />
        <Heading level={1} size='h2'>{CONTENT.title}</Heading>
      </div>
      <Stepper steps={CONTENT.steps.map((title) => ({ title }))} current={wizard.step} onStepSelect={wizard.running ? undefined : wizard.goTo} />

      {wizard.error !== null && <Alert tone='danger' title={wizard.error} />}

      {wizard.step === 0 && (
        <section className='flex flex-col gap-3'>
          <Text tone='muted'>{CONTENT.intro}</Text>
          {report === null && wizard.error === null && <Spinner />}
          {report?.runtimes.map((status) => (
            <RuntimeChoiceCard
              key={status.runtime}
              status={status}
              plan={report.plans.find((plan) => plan.runtime === status.runtime)}
              choice={wizard.choices[status.runtime] ?? 'install'}
              folder={wizard.folders[status.runtime]}
              onChoose={(choice) => { wizard.choose(status.runtime, choice) }}
              onFolder={() => { void wizard.chooseFolder(status.runtime) }}
            />
          ))}
          <div className='flex justify-end gap-2'>
            <Button variant='outline' onClick={() => { void wizard.refresh() }}>{CONTENT.checkAgain}</Button>
            {wizard.toInstall.length > 0
              ? <Button onClick={() => { void wizard.install() }}>{CONTENT.install}</Button>
              : <Button disabled={report === null} onClick={() => { wizard.goTo(2) }}>{CONTENT.continue}</Button>}
          </div>
        </section>
      )}

      {wizard.step === 1 && (
        <section className='flex flex-col gap-4'>
          {[...wizard.toInstall, ...Object.keys(wizard.states).filter((runtime) => !wizard.toInstall.includes(runtime))].map((runtime) => {
            const state = wizard.states[runtime] ?? 'waiting'
            const progress = wizard.progress[runtime]
            const percent = progress === undefined ? 0 : percentDone(progress.doneBytes, progress.totalBytes)

            return (
              <div key={runtime} className='flex flex-col gap-2'>
                <div className='flex items-center gap-3'>
                  <Text as='span' weight='medium'>{titleOf(runtime)}</Text>
                  <Badge variant={STATE_BADGES[state].variant} dot>{STATE_BADGES[state].label}</Badge>
                  {state === 'installing' && progress !== undefined && (
                    <Text as='span' size='sm' tone='muted' className='ms-auto tabular-nums'>
                      {progress.step === 'installing'
                        ? `${STEP_NAMES.installing}…`
                        : `${STEP_NAMES[progress.step]} ${progress.file} (${progress.fileNumber}/${progress.fileCount}) · ${percent} %`}
                    </Text>
                  )}
                </div>
                <Progress value={state === 'installed' ? 100 : (state === 'installing' ? percent : 0)} aria-label={titleOf(runtime)} />
                {state === 'failed' && <Alert tone='danger' title={wizard.failures[runtime]} />}
              </div>
            )
          })}
          <div className='flex justify-end gap-2'>
            {wizard.running
              ? <Button variant='outline' onClick={wizard.stop}>{CONTENT.stop}</Button>
              : (
                  <>
                    {Object.values(wizard.states).includes('failed') && (
                      <Button variant='outline' onClick={() => { void wizard.install() }}>{CONTENT.tryAgain}</Button>
                    )}
                    <Button onClick={() => { wizard.goTo(2) }}>{CONTENT.continue}</Button>
                  </>
                )}
          </div>
        </section>
      )}

      {wizard.step === 2 && (
        <section className='flex flex-col gap-4'>
          <Text tone='muted'>{CONTENT.checkIntro}</Text>
          {report !== null && !report.ready && <Alert tone='warning' title={CONTENT.missingFirst} />}
          {wizard.check !== null && wizard.check.passed && (
            <div className='flex flex-col gap-1'>
              <div className='flex items-center gap-3'>
                <Badge variant='success' dot>{CONTENT.passed}</Badge>
                <Text as='span' size='sm'>{CONTENT.checkResult(wizard.check.seconds, wizard.check.peak, wizard.check.firstSoundMs)}</Text>
              </div>
              <Text size='sm' tone='muted'>{CONTENT.heardIt}</Text>
            </div>
          )}
          {wizard.check !== null && !wizard.check.passed && (
            <Alert tone='danger' title={CONTENT.checkFailed}>{wizard.check.advice}</Alert>
          )}
          {wizard.checkError !== null && <Alert tone='danger' title={CONTENT.checkFailed}>{wizard.checkError}</Alert>}
          <div className='flex justify-end gap-2'>
            {wizard.check?.passed === true
              ? <Button onClick={onDone}>{CONTENT.openDesigner}</Button>
              : (
                  <>
                    <Button variant='ghost' onClick={onDone}>{CONTENT.skip}</Button>
                    <Button loading={wizard.checking} disabled={report?.ready !== true} onClick={() => { void wizard.runCheck() }}>
                      {wizard.checking ? CONTENT.checking : CONTENT.runCheck}
                    </Button>
                  </>
                )}
          </div>
        </section>
      )}
    </div>
  )
}
