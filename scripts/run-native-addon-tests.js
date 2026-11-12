'use strict';

const fs = require('node:fs/promises');
const { constants: fsConstants } = require('node:fs');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const { nativeLibraryFileName, nativeModulePath } = require('./native-addon-platform');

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
  return info;
}

async function main() {
  const repositoryRoot = path.resolve(__dirname, '..');
  const releaseDirectory = path.join(repositoryRoot, 'target', 'release');
  const nativeSource = path.join(releaseDirectory, nativeLibraryFileName());
  const nativeDestination = nativeModulePath(process.platform, releaseDirectory);

  await requireRegularFile(nativeSource, 'Compiled Brightdesk native library');

  try {
    const oldDestination = await fs.lstat(nativeDestination);
    if (oldDestination.isSymbolicLink() || !oldDestination.isFile()) {
      throw new Error('Refusing to replace a non-regular existing Node-API module path.');
    }
    await fs.unlink(nativeDestination);
  } catch (error) {
    if (error.code !== 'ENOENT') throw error;
  }

  await fs.copyFile(nativeSource, nativeDestination, fsConstants.COPYFILE_EXCL);
  await requireRegularFile(nativeDestination, 'Prepared Node-API module');

  const runnerTemp = process.env.RUNNER_TEMP;
  if (!runnerTemp) {
    throw new Error('RUNNER_TEMP is required for the pinned English (Australia) test fixture.');
  }
  const dictionaryDirectory = path.join(runnerTemp, 'brightdesk-en-au-dictionary', 'pack');
  const directoryInfo = await fs.lstat(dictionaryDirectory);
  if (!directoryInfo.isDirectory() || directoryInfo.isSymbolicLink()) {
    throw new Error('Pinned English (Australia) dictionary directory must be a real directory.');
  }
  for (const fileName of ['index.aff', 'index.dic']) {
    await requireRegularFile(path.join(dictionaryDirectory, fileName), 'Pinned English (Australia) ' + fileName);
  }

  const environment = {
    ...process.env,
    BRIGHTDESK_NATIVE_MODULE: nativeDestination,
    BRIGHTDESK_EN_AU_DICTIONARY_DIR: dictionaryDirectory
  };
  const tests = [
    path.join(repositoryRoot, 'tests', 'native-addon-smoke.test.js'),
    path.join(repositoryRoot, 'tests', 'native-addon-en-au-compatibility.test.js')
  ];
  const result = spawnSync(process.execPath, ['--test', ...tests], {
    cwd: repositoryRoot,
    env: environment,
    stdio: 'inherit',
    windowsHide: true,
    timeout: 120000
  });
  if (result.error) throw result.error;
  if (result.status !== 0) {
    process.exitCode = Number.isInteger(result.status) ? result.status : 1;
  }
}

main().catch(error => {
  process.stderr.write((error.message || 'Native addon compatibility tests failed.') + '\n');
  process.exitCode = 1;
});
