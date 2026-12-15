/** The words of the voigic window frame. */
export const APP_SHELL_CONTENT = {
  loading:        'Looking at this computer…',
  engineLoading:  'Engine loading',
  engineReady:    (version: string) => `Engine ready · kokoro ${version}`,
  engineMissing:  'Engine missing parts',
  engineError:    'Engine stopped',
  firstSound:     (ms: number) => `First sound in ${(ms / 1000).toFixed(1)} s`,
  missingTitle:   'voigic cannot speak yet',
  missingText:    (parts: string) => `Missing: ${parts}.`,
  checkComputer:  'Check this computer',
  viewLabel:      'View',
  designerTitle:  'Voice designer',
  narrationTitle: 'Narration',
  windowTitle:    (name: string, dirty: boolean) => `${dirty ? '*' : ''}${name} – voigic`,
} as const
