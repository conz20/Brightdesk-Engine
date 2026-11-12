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
  assert.match(section, /platform:\\s*Windows/i);
  assert.match(section, /runner:\\s*\\[\\s*"self-hosted",\\s*"Windows",\\s*"X64"\\s*\\]/);
});

test('Linux native qualification targets the existing private Linux x64 runner', () => {
  const section = sectionBetween('  native-cross-platform:', '  macos-arm64:');
  assert.match(section, /platform:\\s*Linux/i);
  assert.match(section, /runner:\\s*\\[\\s*"self-hosted",\\s*"Linux",\\s*"X64"\\s*\\]/);
});

test('each cross-platform runner performs Rust tests, Clippy and a native build', () => {
  const section = sectionBetween('  native-cross-platform:', '  macos-arm64:');
  assert.match(section, /cargo fmt --all -- --check/);
  assert.match(section, /cargo test --workspace --locked/);
  assert.match(section, /cargo clippy --workspace --all-targets --locked -- -D warnings/);
  assert.match(section, /cargo build --package brightdesk-language-native --release --locked/);
});

test('each cross-platform runner tests the native addon with the real pinned dictionary', () => {
  const section = sectionBetween('  native-cross-platform:', '  macos-arm64:');
  assert.match(section, /node scripts\\/fetch-pinned-en-au-dictionary\\.js/);
  assert.match(section, /node scripts\\/run-native-addon-tests\\.js/);
  assert.match(section, /node --test tests\\/native-addon-platform\\.test\\.js/);
});
