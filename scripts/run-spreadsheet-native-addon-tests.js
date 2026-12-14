'use strict';

const fs = require('node:fs/promises');
const { constants: fsConstants } = require('node:fs');
const path = require('node:path');
const { spawnSync } = require('node:child_process');

const LIBRARY_FILES = Object.freeze({
  darwin: 'libbrightdesk_spreadsheet_native.dylib',
  win32: 'brightdesk_spreadsheet_native.dll',
  linux: 'libbrightdesk_spreadsheet_native.so'
});

async function requireRegularFile(filePath, description) {
  let info;
  try {
    info = await fs.lstat(filePath);
  } catch (error) {
    throw new Error(description + ' was not produced: ' + filePath, { cause: error });
  }
  if (!info.isFile() || info.isSymbolicLink() || info.size < 1) {
    throw new Error(description + ' must be a non-empty regular file: ' + filePath);
  }
}

async function main() {
  const libraryName = LIBRARY_FILES[process.platform];
  if (!libraryName) {
    throw new Error('Unsupported spreadsheet native addon platform: ' + process.platform);
  }

  const repositoryRoot = path.resolve(__dirname, '..');
  const releaseDirectory = path.join(repositoryRoot, 'target', 'release');
  const source = path.join(releaseDirectory, libraryName);
  const destination = path.join(releaseDirectory, 'brightdesk_spreadsheet_native.node');

  await requireRegularFile(source, 'Compiled Brightdesk spreadsheet native library');

  try {
    const existing = await fs.lstat(destination);
    if (existing.isSymbolicLink() || !existing.isFile()) {
      throw new Error('Refusing to replace a non-regular spreadsheet Node-API module path.');
    }
    await fs.unlink(destination);
  } catch (error) {
    if (error.code !== 'ENOENT') throw error;
  }

  await fs.copyFile(source, destination, fsConstants.COPYFILE_EXCL);
  await requireRegularFile(destination, 'Prepared Brightdesk spreadsheet Node-API module');

  const result = spawnSync(
    process.execPath,
    ['--test', path.join(repositoryRoot, 'tests', 'spreadsheet-native-addon-smoke.test.js')],
    {
      cwd: repositoryRoot,
      env: {
        ...process.env,
        BRIGHTDESK_SPREADSHEET_NATIVE_MODULE: destination
      },
      stdio: 'inherit',
      windowsHide: true,
      timeout: 120000
    }
  );
  if (result.error) throw result.error;
  if (result.status !== 0) {
    process.exitCode = Number.isInteger(result.status) ? result.status : 1;
  }
}

main().catch(error => {
  process.stderr.write((error.message || 'Spreadsheet Node-API smoke tests failed.') + '\n');
  process.exitCode = 1;
});
