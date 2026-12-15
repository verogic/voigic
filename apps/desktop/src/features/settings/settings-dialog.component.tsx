import { Button, Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, Field, SegmentedControl, SegmentedControlItem, Text } from '@verogic/react'
import { useState, type JSX, type ReactNode } from 'react'

import { chooseTheme, currentTheme, type ThemePreference } from '../../shared/theme'
import { SETTINGS_CONTENT as CONTENT } from './settings.content'

/** Props of {@link SettingsDialog}. */
export interface SettingsDialogProps {
  /** Whether the dialog is open. */
  open:            boolean
  /** Called when the dialog opens or closes. */
  onOpenChange:    (open: boolean) => void
  /** The state of the speech engine, as the status bar shows it. */
  engineStatus:    ReactNode
  /** Opens the first-start wizard to check and install the speech parts. */
  onCheckComputer: () => void
}

const THEMES: readonly ThemePreference[] = ['system', 'light', 'dark']

/**
 * The settings: the theme, and the speech parts with the way to check and install them. Plugins
 * will join the speech parts later.
 *
 * @param props - The open state, the engine state and the check action.
 * @returns The dialog.
 */
export function SettingsDialog ({ open, onOpenChange, engineStatus, onCheckComputer }: SettingsDialogProps): JSX.Element {
  const [theme, setTheme] = useState<ThemePreference>(currentTheme)

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className='max-w-lg'>
        <DialogHeader>
          <DialogTitle>{CONTENT.title}</DialogTitle>
          <DialogDescription>{CONTENT.description}</DialogDescription>
        </DialogHeader>
        <section className='flex flex-col gap-3'>
          <Text as='p' size='sm' weight='semibold'>{CONTENT.appearance}</Text>
          <Field label={CONTENT.themeLabel}>
            <SegmentedControl
              fitted
              value={theme}
              onValueChange={(value) => {
                const choice = value as ThemePreference
                setTheme(choice)
                chooseTheme(choice)
              }}
            >
              {THEMES.map((option) => <SegmentedControlItem key={option} value={option}>{CONTENT.themes[option]}</SegmentedControlItem>)}
            </SegmentedControl>
          </Field>
        </section>
        <section className='flex flex-col gap-3 border-t border-border pt-4'>
          <Text as='p' size='sm' weight='semibold'>{CONTENT.speechParts}</Text>
          <div>{engineStatus}</div>
          <Text size='sm' tone='muted'>{CONTENT.speechText}</Text>
          <div className='flex items-center gap-3'>
            <Button variant='outline' onClick={() => { onOpenChange(false); onCheckComputer() }}>{CONTENT.checkComputer}</Button>
            <Text as='span' size='xs' tone='muted'>{CONTENT.pluginsNote}</Text>
          </div>
        </section>
      </DialogContent>
    </Dialog>
  )
}
