'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const workflow = fs.readFileSync(
  path.join(__dirname, '..', '.github', 'workflows', 'language-engine-quality.yml'),
  'utf8'
);

function sectionBetween(start, end) {
  const startIndex = workflow.indexOf(start);
  assert.notEqual(startIndex, -1, 'workflow must contain ' + start);
  const endIndex = workflow.indexOf(end, startIndex + start.length);
  assert.notEqual(endIndex, -1, 'workflow must contain ' + end);
  return workflow.slice(startIndex, endIndex);
}

test('Windows native qualification targets the existing private Windows x64 runner', () => {
  const section = sectionBetween('  native-cross-platform:', '  macos-arm64:');
  assert.ok(section.includes('platform: Windows'));
  assert.ok(section.includes('runner: ["self-hosted", "Windows", "X64"]'));
});

test('Linux native qualification targets the existing private Linux x64 runner', () => {
  const section = sectionBetween('  native-cross-platform:', '  macos-arm64:');
  assert.ok(section.includes('platform: Linux'));
  assert.ok(section.includes('runner: ["self-hosted", "Linux", "X64"]'));
});

test('each cross-platform runner performs Rust tests, Clippy and a native build', () => {
  const section = sectionBetween('  native-cross-platform:', '  macos-arm64:');
  assert.ok(section.includes('cargo fmt --all -- --check'));
  assert.ok(section.includes('cargo test --workspace --locked'));
  assert.ok(section.includes('cargo clippy --workspace --all-targets --locked -- -D warnings'));
  assert.ok(section.includes('cargo build --package brightdesk-language-native --release --locked'));
});

test('each cross-platform runner tests the native addon with the real pinned dictionary', () => {
  const section = sectionBetween('  native-cross-platform:', '  macos-arm64:');
  assert.ok(section.includes('node scripts/fetch-pinned-en-au-dictionary.js'));
  assert.ok(section.includes('node scripts/run-native-addon-tests.js'));
  assert.ok(section.includes('node --test tests/native-addon-platform.test.js'));
});

test('a newer commit does not cancel an active cross-platform native test matrix', () => {
  assert.ok(workflow.includes('  cancel-in-progress: false'));
});
