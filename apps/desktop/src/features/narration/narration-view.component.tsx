import type { VoiceRecipe } from '@voigic/recipe-format'
import { EmptyState } from '@verogic/react'
import { ScrollText } from 'lucide-react'
import type { JSX } from 'react'

import type { EngineInfo } from '../../integrations/tauri-core'

/** What the narration tells the window, for its toasts. */
export interface NarrationNotice {
  tone:    'success' | 'error'
  title:   string
  detail?: string
}

/** Props of {@link NarrationView}. */
export interface NarrationViewProps {
  engine: EngineInfo | null
  recipe: VoiceRecipe | null
  notify: (notice: NarrationNotice) => void
}

/**
 * The narration: a script read block by block with the designer's voice.
 *
 * @param _props - The engine, the recipe and the notice handler.
 * @returns The narration view.
 */
export function NarrationView (_props: NarrationViewProps): JSX.Element {
  return <EmptyState className='m-6' icon={<ScrollText aria-hidden />} title='Narration' description='Narration comes with milestone 4.' />
}
