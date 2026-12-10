import { fileURLToPath } from 'node:url';
import { loadEnvFile } from 'node:process';

import { serve } from '@hono/node-server';
import { breadc, InputError } from 'breadc';

import {
  initializeLogging,
  createLogger,
  installProcessHandlers,
  addShutdownHook
} from '@lnovel/server/logging';

import manifest from './package.json' with { type: 'json' };

for (const path of [new URL('./.env', import.meta.url), new URL('../../.env', import.meta.url)]) {
  try {
    loadEnvFile(path);
  } catch (error) {
    if (error.code !== 'ENOENT') throw error;
  }
}

const cli = breadc('lnovel-web', { description: manifest.description, version: manifest.version });
cli
  .command('start', 'Start lnovel web')
  .alias('')
  .option('--host <ip>', 'Listen host', { default: process.env.HOST ?? '0.0.0.0' })
  .option('--port <port>', 'Listen port', { default: process.env.PORT ?? '3000', cast: Number })
  .option('--cron', 'Start cron job')
  .action(async ({ host, port, cron }) => {
    process.env.NODE_ENV ??= 'production';
    process.env.WEB_ASSET_ROOT = fileURLToPath(new URL('./dist/client', import.meta.url));

    initializeLogging({ serviceName: 'lnovel-web' });
    installProcessHandlers();
    const logger = createLogger('web');
    const { default: handler } = await import('./dist/server/server.js');
    if (cron) {
      const { startCron } = await import('@lnovel/server');
      await startCron();
    }

    const server = serve({ fetch: handler.fetch, hostname: host, port }, (info) =>
      logger.info('Server started', {
        event: 'server.started',
        address: info.address,
        port: info.port
      })
    );
    addShutdownHook(() => new Promise((resolve) => server.close(() => resolve())));
  });

await cli.run(process.argv.slice(2)).catch((error) => {
  if (!(error instanceof InputError)) throw error;
  console.error(error.message);
  process.exitCode = 1;
});
