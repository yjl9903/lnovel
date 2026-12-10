import { breadc, InputError } from 'breadc';

import { version, description } from '../package.json';

const cli = breadc('lnovel', {
  version,
  description,
  locale: 'zh'
});

const bili = cli.group('bili');
bili.command('top').action(() => {});
bili.command('wenku').action(() => {});
bili.command('novel <nid>').action(() => {});
bili.command('volume <nid> <vid>').action(() => {});
bili.command('chapter <nid> <cid>').action(() => {});

await cli.run(process.argv.slice(2)).catch((error) => {
  console.error(error instanceof InputError ? error.message : error);
  process.exitCode = 1;
});
