import { readFileSync } from 'node:fs';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

/** The one version number of the app, its installers and its releases. */
const version = /^version = "(.+)"$/m.exec(readFileSync(new URL('../Cargo.toml', import.meta.url), 'utf8'))![1];

export default defineConfig({
  plugins: [svelte()],
  define: { __APP_VERSION__: JSON.stringify(version) },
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
