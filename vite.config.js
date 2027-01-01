import { basename } from 'node:path';
import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

const app = basename(process.cwd());
const projectPath = (path) => fileURLToPath(new URL(path, import.meta.url));

export default defineConfig({
  cacheDir: projectPath(`./node_modules/.vite/${app}`),
  plugins: [svelte()],
  resolve: { alias: { '@winox/ui': projectPath('./ui') } },
  server: {
    host: '127.0.0.1',
    strictPort: true,
    fs: { allow: [projectPath('.')] },
  },
  build: {
    outDir: projectPath(`./dist/${app}/`),
    emptyOutDir: true,
  },
});
