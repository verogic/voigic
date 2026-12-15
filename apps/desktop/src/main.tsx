import './main.css'

import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'

import { VoigicApp } from './features/app-shell'
import { applyTheme } from './shared/theme'
import { blockBrowserDefaults } from './shared/browser-defaults'
import { TextFieldMenu } from './shared/text-field-menu'

const root = document.getElementById('app')
if (root === null) {
  throw new Error('index.html has no #app')
}
applyTheme(document.documentElement)
blockBrowserDefaults(import.meta.env.DEV)
createRoot(root).render(
  <StrictMode>
    <TextFieldMenu>
      <VoigicApp />
    </TextFieldMenu>
  </StrictMode>,
)
