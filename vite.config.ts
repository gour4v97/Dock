import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { resolve } from 'path';

const host = process.env.TAURI_DEV_HOST;

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host ? { protocol: 'ws', host, port: 1421 } : undefined,
    watch: { ignored: ['**/src-tauri/**'] }
  },
  build: {
    rollupOptions: {
      input: {
        main: resolve(import.meta.dirname, 'index.html'),
        settings: resolve(import.meta.dirname, 'settings.html'),
        dock: resolve(import.meta.dirname, 'dock.html'),
        search: resolve(import.meta.dirname, 'search.html'),
        calendar: resolve(import.meta.dirname, 'calendar.html'),
        onboarding: resolve(import.meta.dirname, 'onboarding.html'),
        launcher: resolve(import.meta.dirname, 'launcher.html')
      }
    }
  }
});
