import type { ThemePreference } from '../../shared/theme'

/** The words of the settings. */
export const SETTINGS_CONTENT = {
  title:         'Settings',
  description:   'How voigic looks, and the speech parts on this computer.',
  appearance:    'Appearance',
  themeLabel:    'Theme',
  speechParts:   'Speech parts',
  speechText:    'voigic speaks with Kokoro, ONNX Runtime and espeak-ng. Check them, or install the missing ones.',
  checkComputer: 'Check this computer',
  pluginsNote:   'Plugins come in a later version.',
  themes:        { system: 'System', light: 'Light', dark: 'Dark' } satisfies Record<ThemePreference, string>,
} as const
