import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import tailwindcss from '@tailwindcss/vite'
import { quadroPreviewPlugin } from './scripts/previewPlugin'

export default defineConfig({
  plugins: [
    react(),
    tailwindcss(),
    quadroPreviewPlugin(process.env.QUADRO_PREVIEW_FILE),
  ],
  server: {
    host: '0.0.0.0',
  },
})
