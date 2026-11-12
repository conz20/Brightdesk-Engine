'use strict';

const fs = require('node:fs/promises');
const os = require('node:os');
const path = require('node:path');
const { spawnSync } = require('node:child_process');

const SOURCE_URL = 'https://github.com/wooorm/dictionaries.git';
const SOURCE_REVISION = '8cfea406b505e4d7df52d5a19bce525df98c54ab';
const DICTIONARY_FILES = Object.freeze({
  'index.aff': '9e7cb1e2f1c2cc3faff5a7ae2d5c041091017bdb',
  'index.dic': 'c7e8ccb71535d1c854ee0ba71cf27cfc93ac48ba'
});

function runGit(args, options = {}) {
  const result = spawnSync('git', args, {
    encoding: 'utf8',
    timeout: 120000,
    windowsHide: true,
    ...options
  });
  if (result.error || result.status !== 0) {
    const detail = result.stderr && result.stderr.trim();
    throw new Error('Pinned dictionary Git operation failed: ' + (detail || (result.error && result.error.message) || args.join(' ')));
  }
  return result.stdout;
}

function gitBlob(repositoryPath, objectPath) {
  return runGit(['-C', repositoryPath, 'rev-parse', 'HEAD:' + objectPath]).trim();
}

function gitFile(repositoryPath, objectPath) {
  const result = spawnSync('git', ['-C', repositoryPath, 'show', 'HEAD:' + objectPath], {
    encoding: null,
    maxBuffer: 16 * 1024 * 1024,
    timeout: 30000,
    windowsHide: true
  });
  if (result.error || result.status !== 0 || !Buffer.isBuffer(result.stdout) || result.stdout.length === 0) {
    const detail = result.stderr ? result.stderr.toString('utf8').trim() : '';
    throw new Error('Unable to read pinned dictionary source file ' + objectPath + ': ' + (detail || (result.error && result.error.message) || 'git show failed'));
  }
  return result.stdout;
}

async function main() {
  const runnerTemp = path.resolve(process.env.RUNNER_TEMP || os.tmpdir());
  const workRoot = path.resolve(runnerTemp, 'brightdesk-en-au-dictionary');
  if (path.dirname(workRoot) !== runnerTemp || workRoot === runnerTemp) {
    throw new Error('The temporary dictionary directory is not safely contained beneath RUNNER_TEMP.');
  }

  try {
    const existing = await fs.lstat(workRoot);
    if (existing.isSymbolicLink() || !existing.isDirectory()) {
      throw new Error('The temporary dictionary path exists but is not a real directory.');
    }
    await fs.rm(workRoot, { recursive: true, force: true });
  } catch (error) {
    if (error.code !== 'ENOENT') throw error;
  }

  const repositoryPath = path.join(workRoot, 'source');
  const packPath = path.join(workRoot, 'pack');
  await fs.mkdir(repositoryPath, { recursive: true });
  await fs.mkdir(packPath, { recursive: true });

  runGit(['init', '--quiet', repositoryPath]);
  runGit(['-C', repositoryPath, 'remote', 'add', 'origin', SOURCE_URL]);
  runGit(['-C', repositoryPath, 'fetch', '--depth=1', '--filter=blob:none', '--no-tags', 'origin', SOURCE_REVISION]);
  runGit(['-C', repositoryPath, 'checkout', '--quiet', '--detach', 'FETCH_HEAD']);

  const actualRevision = runGit(['-C', repositoryPath, 'rev-parse', 'HEAD']).trim();
  if (actualRevision !== SOURCE_REVISION) {
    throw new Error('Fetched dictionary source revision does not match the pinned commit.');
  }

  for (const [fileName, expectedBlob] of Object.entries(DICTIONARY_FILES)) {
    const objectPath = 'dictionaries/en-AU/' + fileName;
    const actualBlob = gitBlob(repositoryPath, objectPath);
    if (actualBlob !== expectedBlob) {
      throw new Error('Pinned upstream dictionary blob check failed for ' + fileName + '.');
    }
    const bytes = gitFile(repositoryPath, objectPath);
    const destination = path.join(packPath, fileName);
    await fs.writeFile(destination, bytes, { flag: 'wx', mode: 0o600 });
    const fileInfo = await fs.lstat(destination);
    if (!fileInfo.isFile() || fileInfo.isSymbolicLink() || fileInfo.size !== bytes.length) {
      throw new Error('Fetched dictionary file failed its local file check: ' + fileName + '.');
    }
  }

  process.stdout.write('Fetched and verified the exact pinned English (Australia) dictionary source.\n');
}

main().catch(error => {
  process.stderr.write((error.message || 'Pinned English (Australia) source retrieval failed.') + '\n');
  process.exitCode = 1;
});
