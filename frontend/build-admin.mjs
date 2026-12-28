import { copyFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { build } from 'vite';
import tailwindcss from '@tailwindcss/vite';

const backend = fileURLToPath(new URL('../backend', import.meta.url));
const input = fileURLToPath(new URL('../backend/resources/css/admin.css', import.meta.url));

await build({
  root: backend,
  publicDir: false,
  resolve: {
    alias: {
      tailwindcss: fileURLToPath(new URL('./node_modules/tailwindcss/index.css', import.meta.url)),
    },
  },
  plugins: [tailwindcss()],
  build: {
    outDir: 'public',
    emptyOutDir: false,
    rollupOptions: {
      input,
      output: { assetFileNames: 'admin.[ext]' },
    },
  },
});

await copyFile(
  fileURLToPath(new URL('./node_modules/htmx.org/dist/htmx.min.js', import.meta.url)),
  fileURLToPath(new URL('../backend/public/htmx.min.js', import.meta.url)),
);
