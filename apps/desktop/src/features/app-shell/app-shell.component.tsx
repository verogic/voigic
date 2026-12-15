import { AppShell, ThemeRoot } from '@verogic/react'

import { APP_SHELL_CONTENT } from './app-shell.content'
import { THEME } from './theme.config'

/**
 * The voigic window: the theme and the app frame. The screens come with milestone 3.
 *
 * @returns The app.
 */
export function VoigicApp () {
  return (
    <ThemeRoot product={THEME.product} hue={THEME.hue} density={THEME.density} className='min-h-screen'>
      <AppShell product={THEME.product} brand='logo' nav={[]}>
        <p>{APP_SHELL_CONTENT.placeholder}</p>
      </AppShell>
    </ThemeRoot>
  )
}
