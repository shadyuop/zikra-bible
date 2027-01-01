import { existsSync, readFileSync } from 'node:fs';
import { defineConfig } from 'vite';

/** The newest release, which the GitHub workflow saves before building. Without it, buttons open the list of releases. */
const release = existsSync('release.json') ? JSON.parse(readFileSync('release.json', 'utf8')) : null;

export default defineConfig({
  base: './',
  define: { __RELEASE__: JSON.stringify(release) },
  server: { host: '127.0.0.1', port: 1430, strictPort: true },
  build: { chunkSizeWarningLimit: 900 },
});
