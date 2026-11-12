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

test('routine quality checks stay on the available private Mac runner', () => {
  assert.ok(qualityWorkflow.includes('runs-on: [self-hosted, macOS, ARM64]'));
  assert.ok(qualityWorkflow.includes('  macos-arm64:'));
  assert.ok(!qualityWorkflow.includes('  native-cross-platform:'));
  assert.ok(!qualityWorkflow.includes('runner: ["self-hosted", "Windows", "X64"]'));
  assert.ok(!qualityWorkflow.includes('runner: ["self-hosted", "Linux", "X64"]'));
});

test('Windows and Linux qualification is manual, not a required pull-request job', () => {
  assert.ok(crossPlatformWorkflow.includes('on:\n  workflow_dispatch:'));
  assert.ok(!crossPlatformWorkflow.includes('  pull_request:'));
  assert.ok(!crossPlatformWorkflow.includes('  push:'));
});

test('manual qualification targets the correct private Windows and Linux runners', () => {
  assert.ok(crossPlatformWorkflow.includes('platform: Windows'));
  assert.ok(crossPlatformWorkflow.includes('runner: ["self-hosted", "Windows", "X64"]'));
  assert.ok(crossPlatformWorkflow.includes('platform: Linux'));
  assert.ok(crossPlatformWorkflow.includes('runner: ["self-hosted", "Linux", "X64"]'));
});

test('both platform qualification jobs run the full native engine test sequence', () => {
  assert.ok(crossPlatformWorkflow.includes('node scripts/verify-build-prerequisites.js'));
  assert.ok(crossPlatformWorkflow.includes('node scripts/fetch-pinned-en-au-dictionary.js'));
  assert.ok(crossPlatformWorkflow.includes('cargo fmt --all -- --check'));
  assert.ok(crossPlatformWorkflow.includes('cargo test --workspace --locked'));
  assert.ok(crossPlatformWorkflow.includes('cargo clippy --workspace --all-targets --locked -- -D warnings'));
  assert.ok(crossPlatformWorkflow.includes('cargo build --package brightdesk-language-native --release --locked'));
  assert.ok(crossPlatformWorkflow.includes('node scripts/run-native-addon-tests.js'));
});

test('normal PR quality runs can replace stale queued runs', () => {
  assert.ok(qualityWorkflow.includes('  cancel-in-progress: true'));
});

test('manual qualification allows selecting Linux without queueing Windows', () => {
  assert.ok(crossPlatformWorkflow.includes('platform:'));
  assert.ok(crossPlatformWorkflow.includes("default: linux"));
  assert.ok(crossPlatformWorkflow.includes("- linux"));
  assert.ok(crossPlatformWorkflow.includes("- windows"));
  assert.ok(crossPlatformWorkflow.includes("- both"));
  assert.ok(crossPlatformWorkflow.includes('inputs.platform == matrix.target'));
});

test('manual qualification defaults to Linux and lets the operator choose one platform', () => {
  assert.ok(crossPlatformWorkflow.includes('default: linux'));
  assert.ok(crossPlatformWorkflow.includes('- linux'));
  assert.ok(crossPlatformWorkflow.includes('- windows'));
  assert.ok(crossPlatformWorkflow.includes('- both'));
  assert.ok(crossPlatformWorkflow.includes('inputs.platform == matrix.target'));
});

test('manual qualification still supports running both native platforms together', () => {
  assert.ok(crossPlatformWorkflow.includes("inputs.platform == 'both'"));
});
