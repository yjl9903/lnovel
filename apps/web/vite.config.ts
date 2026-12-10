import { loadEnvFile } from 'node:process';
import { fileURLToPath, URL } from 'node:url';
import { defineConfig } from 'vite';
import { tanstackStart } from '@tanstack/react-start/plugin/vite';
import react from '@vitejs/plugin-react';
import tailwindcss from '@tailwindcss/vite';

for (const path of [new URL('./.env', import.meta.url), new URL('../../.env', import.meta.url)]) {
  try {
    loadEnvFile(path);
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== 'ENOENT') throw error;
  }
}

export default defineConfig({
  plugins: [
    tanstackStart({
      prerender: { enabled: false },
      importProtection: {
        behavior: 'error',
        client: { specifiers: [/^@lnovel\/server(?:\/|$)/, /^@opentelemetry\//, /^node:/] }
      }
    }),
    react(),
    tailwindcss()
  ],
  ssr: { external: ['@lnovel/server', '@lnovel/server/logging'] },
  optimizeDeps: { exclude: ['@lnovel/server', '@lnovel/server/logging', '@hono/node-server'] },
  resolve: { alias: { '@': fileURLToPath(new URL('./src', import.meta.url)) } }
});
