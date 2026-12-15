import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

// The build goes to the workspace's dist/ (smith), where tauri.conf.json looks for it.
export default defineConfig({
  plugins:     [react(), tailwindcss()],
  // Tauri expects a fixed port, and fails if it is not available.
  server:      { port: 5173, strictPort: true },
  clearScreen: false,
  build:       {
    outDir:      '../../dist/tauri/apps/desktop/frontend',
    emptyOutDir: true,
  },
})
