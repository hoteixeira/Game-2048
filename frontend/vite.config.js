import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import tailwindcss from '@tailwindcss/vite'

export default defineConfig({
  plugins: [vue(), tailwindcss()],
  server: {
    proxy: {
      // Backend Python (v1) — porta padrão
      '/api': 'http://localhost:8000',
      '/ws': {
        target: 'ws://localhost:8000',
        ws: true,
      },
      // Backend Rust (v2) — porta 8001 em desenvolvimento local
      '/v2/api': {
        target: 'http://localhost:8001',
        rewrite: (path) => path.replace(/^\/v2/, ''),
      },
      '/v2/ws': {
        target: 'ws://localhost:8001',
        ws: true,
        rewrite: (path) => path.replace(/^\/v2/, ''),
      },
    },
  },
  test: {
    environment: 'jsdom',
    globals: true,
    setupFiles: ['./vitest.setup.js'],
  },
})
