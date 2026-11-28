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

test('routine quality checks use GitHub-hosted macOS', () => {
  assert.ok(qualityWorkflow.includes('runs-on: macos-latest'));
  assert.ok(!qualityWorkflow.includes('self-hosted'));
  assert.ok(qualityWorkflow.includes('  macos-arm64:'));
  assert.ok(!qualityWorkflow.includes('  windows-x64:'));
  assert.ok(!qualityWorkflow.includes('  linux-x64:'));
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

test('Linux qualification runs on GitHub-hosted Ubuntu only for Linux or both selections', () => {
  assert.ok(crossPlatformWorkflow.includes("if: ${{ inputs.platform == 'linux' || inputs.platform == 'both' }}"));
  assert.ok(crossPlatformWorkflow.includes('  linux-x64:'));
  assert.ok(crossPlatformWorkflow.includes('runs-on: ubuntu-latest'));
});

test('Windows qualification runs on GitHub-hosted Windows only for Windows or both selections', () => {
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
  ]) {
    assert.equal(crossPlatformWorkflow.split(command).length - 1, 2, command + ' must run on both OS jobs');
  }
});

test('normal PR quality runs can replace stale queued runs', () => {
  assert.ok(qualityWorkflow.includes('  cancel-in-progress: true'));
});


test('all language engine qualification workflows use GitHub-hosted runners', () => {
  for (const source of [qualityWorkflow, crossPlatformWorkflow]) {
    assert.doesNotMatch(source, /self-hosted/);
  }
});
