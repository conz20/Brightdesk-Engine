'use strict';

const { spawnSync } = require('node:child_process');
const fs = require('node:fs');

const EXPECTED_NODE = '24.22.2';
const EXPECTED_RUST = '1.99.1';
const EXPECTED_HUNSPELL = '15faca15532b34db3106d50f162e5edc2503d6d6';

function run(command, args) {
  const result = spawnSync(command, args, {
    encoding: 'utf8',
    timeout: 30000,
    windowsHide: true
  });
  if (result.error || result.status !== 0) {
    const detail = result.stderr && result.stderr.trim();
    throw new Error('Required build prerequisite failed: ' + command + ' ' + args.join(' ') + (detail ? ' — ' + detail : ''));
  }
  return result.stdout.trim();
}

function main() {
  if (process.versions.node !== EXPECTED_NODE) {
    throw new Error('Node.js ' + EXPECTED_NODE + ' is required; found ' + process.versions.node + '.');
  }

  const rustVersion = run('rustc', ['--version']);
  const cargoVersion = run('cargo', ['--version']);
  if (!rustVersion.includes(EXPECTED_RUST) || !cargoVersion.includes(EXPECTED_RUST)) {
    throw new Error('Rust and Cargo toolchain ' + EXPECTED_RUST + ' are required.');
  }

  const lockInfo = fs.statSync('Cargo.lock');
  if (!lockInfo.isFile() || lockInfo.size < 1 || run('git', ['ls-files', '--error-unmatch', 'Cargo.lock']) !== 'Cargo.lock') {
    throw new Error('A non-empty, committed Cargo.lock is required.');
  }

  const hunspellRevision = run('git', ['-C', 'vendor/hunspell', 'rev-parse', 'HEAD']);
  if (hunspellRevision !== EXPECTED_HUNSPELL) {
    throw new Error('The Hunspell submodule is not at the exact pinned source revision.');
  }

  process.stdout.write([
    'Node.js: ' + process.versions.node,
    rustVersion,
    cargoVersion,
    'Hunspell: ' + hunspellRevision
  ].join('\\n') + '\\n');
}

try {
  main();
} catch (error) {
  process.stderr.write((error.message || 'Build prerequisite verification failed.') + '\\n');
  process.exitCode = 1;
}
