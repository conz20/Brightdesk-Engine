'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const workflowDirectory = path.join(__dirname, '..', '.github', 'workflows');
const qualityWorkflow = fs.readFileSync(
  path.join(workflowDirectory, 'language-engine-quality.yml'),
  'utf8'
);
const crossPlatformWorkflow = fs.readFileSync(
  path.join(workflowDirectory, 'language-engine-cross-platform.yml'),
  'utf8'
);

const prerequisiteChecker = fs.readFileSync(
  path.join(__dirname, '..', 'scripts', 'verify-build-prerequisites.js'),
  'utf8'
);
const readme = fs.readFileSync(path.join(__dirname, '..', 'README.md'), 'utf8');
const spreadsheetEngineManifest = fs.readFileSync(
  path.join(__dirname, '..', 'crates', 'brightdesk-spreadsheet-engine', 'Cargo.toml'),
  'utf8'
);
const cargoLock = fs.readFileSync(path.join(__dirname, '..', 'Cargo.lock'), 'utf8');

test('spreadsheet engine declares every GridCraft crate it imports as a direct dependency', () => {
  for (const crate of ['gridcraft-calc', 'gridcraft-core', 'gridcraft-formula', 'gridcraft-model']) {
    assert.match(spreadsheetEngineManifest, new RegExp('^' + crate + '\\s*=', 'm'));
  }
});

test('GridCraft calculation dependency closure excludes desktop UI, updater and Git-sourced crates', () => {
  assert.doesNotMatch(cargoLock, /^source = "git\+/m);
  for (const packageName of ['craft-update', 'egui', 'winit', 'iced', 'tauri', 'gridcraft-ui']) {
    assert.doesNotMatch(cargoLock, new RegExp('^name = "' + packageName + '"  assert.match(prerequisiteChecker, /const EXPECTED_NODE = '26\.14\.0';/);
  assert.equal((qualityWorkflow.match(/node-version: 26\.14\.0/g) || []).length, 1);
  assert.equal((crossPlatformWorkflow.match(/node-version: 26\.14\.0/g) || []).length, 2);
  assert.match(readme, /Node\.js 26\.14\.0 LTS/);
});

test('routine quality checks run on the pinned GitHub-hosted Ubuntu 24.04 LTS image', () => {
  assert.ok(qualityWorkflow.includes('runs-on: ubuntu-24.04'));
  assert.ok(qualityWorkflow.includes('  linux-x64:'));
  assert.ok(!qualityWorkflow.includes('  windows-x64:'));
  assert.ok(!qualityWorkflow.includes('  macos-arm64:'));
});

test('Windows and Linux qualification is manual, not a required pull-request job', () => {
  assert.ok(crossPlatformWorkflow.includes('on:\n  workflow_dispatch:'));
  assert.ok(!crossPlatformWorkflow.includes('  pull_request:'));
  assert.ok(!crossPlatformWorkflow.includes('  push:'));
});

test('manual qualification defaults to Linux and offers one or both platforms', () => {
  assert.ok(crossPlatformWorkflow.includes('default: linux'));
  assert.ok(crossPlatformWorkflow.includes('- linux'));
  assert.ok(crossPlatformWorkflow.includes('- windows'));
  assert.ok(crossPlatformWorkflow.includes('- both'));
});

test('GitHub-hosted Linux qualification is queued only for Linux or both selections', () => {
  assert.ok(crossPlatformWorkflow.includes("if: ${{ inputs.platform == 'linux' || inputs.platform == 'both' }}"));
  assert.ok(crossPlatformWorkflow.includes('  linux-x64:'));
  assert.ok(crossPlatformWorkflow.includes('runs-on: ubuntu-24.04'));
});

test('GitHub-hosted Windows qualification is queued only for Windows or both selections', () => {
  assert.ok(crossPlatformWorkflow.includes("if: ${{ inputs.platform == 'windows' || inputs.platform == 'both' }}"));
  assert.ok(crossPlatformWorkflow.includes('  windows-x64:'));
  assert.ok(crossPlatformWorkflow.includes('runs-on: windows-latest'));
});

test('both OS jobs run the full native engine test sequence', () => {
  for (const command of [
    'node scripts/verify-build-prerequisites.js',
    'node scripts/fetch-pinned-en-au-dictionary.js',
    'cargo fmt --all -- --check',
    'cargo test --workspace --locked',
    'cargo clippy --workspace --all-targets --locked -- -D warnings',
    'cargo build --package brightdesk-language-native --release --locked',
    'node scripts/run-native-addon-tests.js',
    'cargo build --package brightdesk-spreadsheet-native --release --locked',
    'node scripts/run-spreadsheet-native-addon-tests.js',
  ]) {
    assert.equal(crossPlatformWorkflow.split(command).length - 1, 2, command + ' must run on both OS jobs');
  }
});

test('normal PR quality runs can replace stale queued runs', () => {
  assert.ok(qualityWorkflow.includes('  cancel-in-progress: true'));
});
, 'm'), packageName + ' must not enter the Engine lockfile');
  }
  for (const packageName of ['gridcraft-calc', 'gridcraft-core', 'gridcraft-formula', 'gridcraft-functions', 'gridcraft-math', 'gridcraft-model', 'gridcraft-numfmt']) {
    assert.match(cargoLock, new RegExp('^name = "' + packageName + '"  assert.match(prerequisiteChecker, /const EXPECTED_NODE = '26\.14\.0';/);
  assert.equal((qualityWorkflow.match(/node-version: 26\.14\.0/g) || []).length, 1);
  assert.equal((crossPlatformWorkflow.match(/node-version: 26\.14\.0/g) || []).length, 2);
  assert.match(readme, /Node\.js 26\.14\.0 LTS/);
});

test('routine quality checks run on the pinned GitHub-hosted Ubuntu 24.04 LTS image', () => {
  assert.ok(qualityWorkflow.includes('runs-on: ubuntu-24.04'));
  assert.ok(qualityWorkflow.includes('  linux-x64:'));
  assert.ok(!qualityWorkflow.includes('  windows-x64:'));
  assert.ok(!qualityWorkflow.includes('  macos-arm64:'));
});

test('Windows and Linux qualification is manual, not a required pull-request job', () => {
  assert.ok(crossPlatformWorkflow.includes('on:\n  workflow_dispatch:'));
  assert.ok(!crossPlatformWorkflow.includes('  pull_request:'));
  assert.ok(!crossPlatformWorkflow.includes('  push:'));
});

test('manual qualification defaults to Linux and offers one or both platforms', () => {
  assert.ok(crossPlatformWorkflow.includes('default: linux'));
  assert.ok(crossPlatformWorkflow.includes('- linux'));
  assert.ok(crossPlatformWorkflow.includes('- windows'));
  assert.ok(crossPlatformWorkflow.includes('- both'));
});

test('GitHub-hosted Linux qualification is queued only for Linux or both selections', () => {
  assert.ok(crossPlatformWorkflow.includes("if: ${{ inputs.platform == 'linux' || inputs.platform == 'both' }}"));
  assert.ok(crossPlatformWorkflow.includes('  linux-x64:'));
  assert.ok(crossPlatformWorkflow.includes('runs-on: ubuntu-24.04'));
});

test('GitHub-hosted Windows qualification is queued only for Windows or both selections', () => {
  assert.ok(crossPlatformWorkflow.includes("if: ${{ inputs.platform == 'windows' || inputs.platform == 'both' }}"));
  assert.ok(crossPlatformWorkflow.includes('  windows-x64:'));
  assert.ok(crossPlatformWorkflow.includes('runs-on: windows-latest'));
});

test('both OS jobs run the full native engine test sequence', () => {
  for (const command of [
    'node scripts/verify-build-prerequisites.js',
    'node scripts/fetch-pinned-en-au-dictionary.js',
    'cargo fmt --all -- --check',
    'cargo test --workspace --locked',
    'cargo clippy --workspace --all-targets --locked -- -D warnings',
    'cargo build --package brightdesk-language-native --release --locked',
    'node scripts/run-native-addon-tests.js',
    'cargo build --package brightdesk-spreadsheet-native --release --locked',
    'node scripts/run-spreadsheet-native-addon-tests.js',
  ]) {
    assert.equal(crossPlatformWorkflow.split(command).length - 1, 2, command + ' must run on both OS jobs');
  }
});

test('normal PR quality runs can replace stale queued runs', () => {
  assert.ok(qualityWorkflow.includes('  cancel-in-progress: true'));
});
, 'm'), packageName + ' is part of the selected calculation closure');
  }
});

test('Node.js runtime pin is consistent across prerequisite checks, workflows and documentation', () => {
  assert.match(prerequisiteChecker, /const EXPECTED_NODE = '26\.14\.0';/);
  assert.equal((qualityWorkflow.match(/node-version: 26\.14\.0/g) || []).length, 1);
  assert.equal((crossPlatformWorkflow.match(/node-version: 26\.14\.0/g) || []).length, 2);
  assert.match(readme, /Node\.js 26\.14\.0 LTS/);
});

test('routine quality checks run on the pinned GitHub-hosted Ubuntu 24.04 LTS image', () => {
  assert.ok(qualityWorkflow.includes('runs-on: ubuntu-24.04'));
  assert.ok(qualityWorkflow.includes('  linux-x64:'));
  assert.ok(!qualityWorkflow.includes('  windows-x64:'));
  assert.ok(!qualityWorkflow.includes('  macos-arm64:'));
});

test('Windows and Linux qualification is manual, not a required pull-request job', () => {
  assert.ok(crossPlatformWorkflow.includes('on:\n  workflow_dispatch:'));
  assert.ok(!crossPlatformWorkflow.includes('  pull_request:'));
  assert.ok(!crossPlatformWorkflow.includes('  push:'));
});

test('manual qualification defaults to Linux and offers one or both platforms', () => {
  assert.ok(crossPlatformWorkflow.includes('default: linux'));
  assert.ok(crossPlatformWorkflow.includes('- linux'));
  assert.ok(crossPlatformWorkflow.includes('- windows'));
  assert.ok(crossPlatformWorkflow.includes('- both'));
});

test('GitHub-hosted Linux qualification is queued only for Linux or both selections', () => {
  assert.ok(crossPlatformWorkflow.includes("if: ${{ inputs.platform == 'linux' || inputs.platform == 'both' }}"));
  assert.ok(crossPlatformWorkflow.includes('  linux-x64:'));
  assert.ok(crossPlatformWorkflow.includes('runs-on: ubuntu-24.04'));
});

test('GitHub-hosted Windows qualification is queued only for Windows or both selections', () => {
  assert.ok(crossPlatformWorkflow.includes("if: ${{ inputs.platform == 'windows' || inputs.platform == 'both' }}"));
  assert.ok(crossPlatformWorkflow.includes('  windows-x64:'));
  assert.ok(crossPlatformWorkflow.includes('runs-on: windows-latest'));
});

test('both OS jobs run the full native engine test sequence', () => {
  for (const command of [
    'node scripts/verify-build-prerequisites.js',
    'node scripts/fetch-pinned-en-au-dictionary.js',
    'cargo fmt --all -- --check',
    'cargo test --workspace --locked',
    'cargo clippy --workspace --all-targets --locked -- -D warnings',
    'cargo build --package brightdesk-language-native --release --locked',
    'node scripts/run-native-addon-tests.js',
    'cargo build --package brightdesk-spreadsheet-native --release --locked',
    'node scripts/run-spreadsheet-native-addon-tests.js',
  ]) {
    assert.equal(crossPlatformWorkflow.split(command).length - 1, 2, command + ' must run on both OS jobs');
  }
});

test('normal PR quality runs can replace stale queued runs', () => {
  assert.ok(qualityWorkflow.includes('  cancel-in-progress: true'));
});
