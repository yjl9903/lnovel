import { loadEnvFile } from 'node:process';

import { z } from 'zod';
import { breadc } from 'breadc';

import { description, version } from '../package.json';

import {
  initializeLogging,
  createLogger,
  installProcessHandlers,
  shutdownLogging
} from './logging';

try {
  loadEnvFile();
} catch (error) {
  if ((error as NodeJS.ErrnoException).code !== 'ENOENT') throw error;
}

initializeLogging({ serviceName: 'lnovel-server' });
installProcessHandlers();

const logger = createLogger('cli');

const app = breadc('lnovel-server', { description, version })
  .option('--secret <string>', 'Admin auth secret')
  .option('--redis-uri <string>', 'Redis connection URI');

app
  .command('start', 'Start lnovel server')
  .alias('')
  .option('--host <ip>', 'Listen host', { default: process.env.HOST })
  .option('--port <port>', 'Listen port', {
    default: process.env.PORT || '3000',
    cast: z.coerce.number().int().min(0).max(65535)
  })
  .option('--cron', 'Start cron job')
  .action(async ({ host, port, cron }) => {
    const { createApp, startCron, startServer } = await import('./index');
    const app = createApp();
    if (cron) await startCron();
    await startServer(app, { host, port });
  });

const bili = app.group('bili');
bili.command('novel <nid>').action(() => {});
bili.command('volume <nid> <vid>').action(() => {});
bili.command('chapter <nid> <cid>').action(() => {});

await app.run(process.argv.slice(2)).catch(async (error) => {
  logger.error('Command failed', { event: 'cli.failed' }, error);
  await shutdownLogging();
  process.exitCode = 1;
});
