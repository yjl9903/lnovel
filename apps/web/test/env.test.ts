import { spawnSync } from 'node:child_process';
import { copyFileSync, mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';

const repo = new URL('../../../', import.meta.url);
const tsx = import.meta.resolve('tsx');
let directory: string;

beforeEach(() => {
  directory = mkdtempSync(join(tmpdir(), 'lnovel-env-'));
});
afterEach(() => rmSync(directory, { recursive: true, force: true }));

describe.each([
  ['Web CLI', 'apps/web/cli.mjs', true],
  ['Vite config', 'apps/web/vite.config.ts', true],
  ['Server source CLI', 'apps/server/src/cli.ts', false],
  ['Server built CLI', 'apps/server/cli.mjs', false],
  ['Drizzle config', 'apps/server/drizzle.config.ts', false]
] as const)('%s environment loading', (_name, source, web) => {
  function setup() {
    let entry = new URL(source, repo);
    const cwd = join(directory, 'cwd');
    mkdirSync(cwd);
    let envFile = join(cwd, '.env');
    if (web) {
      const app = join(directory, 'apps/web');
      mkdirSync(app, { recursive: true });
      symlinkSync(fileURLToPath(new URL('apps/web/node_modules', repo)), join(app, 'node_modules'));
      copyFileSync(new URL('apps/web/package.json', repo), join(app, 'package.json'));
      entry = pathToFileURL(join(app, source.split('/').at(-1)!));
      copyFileSync(new URL(source, repo), entry);
      envFile = join(app, '.env');
      // Web entry paths must not accidentally pick up the working directory's file.
      writeFileSync(join(cwd, '.env'), 'ENV_TEST_VALUE=wrong-cwd\n');
    }
    const run = (env: Record<string, string> = {}) =>
      spawnSync(
        process.execPath,
        [
          '--import',
          tsx,
          '--input-type=module',
          '-e',
          `process.argv = [process.execPath, ${JSON.stringify(entry.href)}, 'start', '--help'];
           await import(${JSON.stringify(entry.href)});
           console.log('ENV_RESULT=' + JSON.stringify({
             value: process.env.ENV_TEST_VALUE,
             fallback: process.env.ENV_TEST_FALLBACK,
             empty: process.env.ENV_TEST_EMPTY
           }));`
        ],
        {
          cwd,
          env: {
            PATH: process.env.PATH,
            LOG_LEVEL: 'error',
            DATABASE_FILE: join(directory, 'must-not-open.db'),
            ...env
          },
          encoding: 'utf8',
          timeout: 15_000
        }
      );
    return { envFile, run };
  }

  function result(output: ReturnType<typeof spawnSync>) {
    expect(output.error).toBeUndefined();
    expect(output.status, String(output.stderr)).toBe(0);
    const match = String(output.stdout).match(/^ENV_RESULT=(.*)$/m);
    expect(match, String(output.stdout)).not.toBeNull();
    return JSON.parse(match![1]);
  }

  it('loads files with the documented precedence', () => {
    const { envFile, run } = setup();
    writeFileSync(envFile, 'ENV_TEST_VALUE=app\n');
    if (web) {
      writeFileSync(join(directory, '.env'), 'ENV_TEST_VALUE=root\nENV_TEST_FALLBACK=root-only\n');
    }
    expect(result(run())).toEqual({
      value: 'app',
      ...(web ? { fallback: 'root-only' } : {})
    });
  });

  it('preserves existing process variables including empty values', () => {
    const { envFile, run } = setup();
    writeFileSync(envFile, 'ENV_TEST_VALUE=file\nENV_TEST_EMPTY=file\n');
    expect(result(run({ ENV_TEST_VALUE: 'process', ENV_TEST_EMPTY: '' }))).toEqual({
      value: 'process',
      empty: ''
    });
  });

  it('allows missing env files', () => {
    const { run } = setup();
    expect(result(run())).toEqual({});
  });

  it('surfaces read failures other than missing files', () => {
    const { envFile, run } = setup();
    // A directory is an invalid env file even when tests run with elevated privileges.
    mkdirSync(envFile);
    const output = run();
    expect(output.error).toBeUndefined();
    expect(output.status).not.toBe(0);
    // Node/platform versions report directories as EISDIR or invalid contents.
    expect(output.stderr).toMatch(/EISDIR|ERR_INVALID_ARG_TYPE/);
    expect(output.stdout).not.toContain('ENV_RESULT=');
  });

  if (web) {
    it('loads the root fallback when the Web env file is absent', () => {
      const { run } = setup();
      writeFileSync(join(directory, '.env'), 'ENV_TEST_VALUE=root\n');
      expect(result(run())).toEqual({ value: 'root' });
    });
  }
});
