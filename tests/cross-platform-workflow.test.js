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

test('Linux qualification is queued only for Linux or both selections', () => {
  assert.ok(crossPlatformWorkflow.includes("if: ${{ inputs.platform == 'linux' || inputs.platform == 'both' }}"));
  assert.ok(crossPlatformWorkflow.includes('  linux-x64:'));
  assert.ok(crossPlatformWorkflow.includes('runs-on: ["self-hosted", "Linux", "X64"]'));
});

test('Windows qualification is queued only for Windows or both selections', () => {
  assert.ok(crossPlatformWorkflow.includes("if: ${{ inputs.platform == 'windows' || inputs.platform == 'both' }}"));
  assert.ok(crossPlatformWorkflow.includes('  windows-x64:'));
  assert.ok(crossPlatformWorkflow.includes('runs-on: ["self-hosted", "Windows", "X64"]'));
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


test('routine and manual workflows use the exact current Brightdesk Node and Rust pins', () => {
  const fs = require('node:fs');
  const path = require('node:path');
  const root = path.join(__dirname, '..');
  const quality = fs.readFileSync(
    path.join(root, '.github', 'workflows', 'language-engine-quality.yml'),
    'utf8'
  );
  const crossPlatform = fs.readFileSync(
    path.join(root, '.github', 'workflows', 'language-engine-cross-platform.yml'),
    'utf8'
  );
  const prerequisites = fs.readFileSync(
    path.join(root, 'scripts', 'verify-build-prerequisites.js'),
    'utf8'
  );
  const rustToolchain = fs.readFileSync(path.join(root, 'rust-toolchain.toml'), 'utf8');
  const currentNode = '24.22.3';
  const currentRust = '1.100.1';

  for (const [name, workflow] of [
    ['routine quality', quality],
    ['manual cross-platform qualification', crossPlatform]
  ]) {
    assert.match(workflow, new RegExp('node-version:\\\\s*' + currentNode.replaceAll('.', '\\\\.'), 'g'), name + ' must pin Node.js ' + currentNode);
    assert.match(workflow, new RegExp('toolchain:\\\\s*' + currentRust.replaceAll('.', '\\\\.'), 'g'), name + ' must pin Rust ' + currentRust);
    assert.doesNotMatch(workflow, /24\\.22\\.2|1\\.99\\.1/, name + ' must not retain the superseded pins');
  }

  assert.match(prerequisites, /EXPECTED_NODE = ['"]24\\.22\\.3['"]/);
  assert.match(prerequisites, /EXPECTED_RUST = ['"]1\\.100\\.1['"]/);
  assert.match(rustToolchain, /^channel = "1\\.100\\.1"$/m);
});
