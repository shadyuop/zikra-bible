import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: {
    host: '127.0.0.1',
    port: 1420,
    strictPort: true,
    // In a plain browser, requests go to `cargo run -p study-core --example dev_api`.
    proxy: { '/api': 'http://127.0.0.1:1421', '/media': 'http://127.0.0.1:1421' },
    watch: { ignored: ['**/src-tauri/**'] },
  },
  build: { target: 'safari16' },
});
