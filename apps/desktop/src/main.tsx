import './main.css'

import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'

import { VoigicApp } from './features/app-shell'

const root = document.getElementById('app')
if (root === null) {
  throw new Error('index.html has no #app')
}
createRoot(root).render(
  <StrictMode>
    <VoigicApp />
  </StrictMode>,
)
