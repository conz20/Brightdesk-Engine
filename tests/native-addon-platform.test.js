'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const { nativeLibraryFileName, nativeModulePath } = require('../scripts/native-addon-platform');

test('maps macOS native library to the Node addon filename', () => {
  assert.equal(nativeLibraryFileName('darwin'), 'libbrightdesk_language_native.dylib');
  assert.equal(
    nativeModulePath('darwin', '/workspace/target/release'),
    require('node:path').posix.join('/workspace/target/release', 'brightdesk_language_native.node')
  );
});

test('maps Windows native library to the Node addon filename', () => {
  assert.equal(nativeLibraryFileName('win32'), 'brightdesk_language_native.dll');
  assert.equal(
    nativeModulePath('win32', 'C:\\workspace\\target\\release'),
    require('node:path').win32.join('C:\\workspace\\target\\release', 'brightdesk_language_native.node')
  );
});

test('maps Linux native library to the Node addon filename', () => {
  assert.equal(nativeLibraryFileName('linux'), 'libbrightdesk_language_native.so');
  assert.equal(
    nativeModulePath('linux', '/workspace/target/release'),
    require('node:path').posix.join('/workspace/target/release', 'brightdesk_language_native.node')
  );
});

test('rejects unsupported operating systems instead of guessing', () => {
  assert.throws(() => nativeLibraryFileName('freebsd'), /unsupported.*platform/i);
});

test('rejects unsupported operating systems instead of constructing a guessed Node addon path', () => {
  assert.throws(
    () => nativeModulePath('freebsd', '/workspace/target/release'),
    /unsupported.*platform/i
  );
});

test('rejects inherited object property names as unsupported platform identifiers', () => {
  assert.throws(() => nativeLibraryFileName('toString'), /unsupported.*platform/i);
  assert.throws(
    () => nativeModulePath('constructor', '/workspace/target/release'),
    /unsupported.*platform/i
  );
});


test('keeps the unused Rust dependency audit pinned, read-only and non-mutating', () => {
  const workflow = require('node:fs').readFileSync(
    require('node:path').join(__dirname, '..', '.github', 'workflows', 'dependency-usage.yml'),
    'utf8'
  );
  assert.ok(workflow.includes('cargo-machete 0.10.1'));
  assert.ok(workflow.includes('https://github.com/bnjbvr/cargo-machete/releases/download/v0.10.1/cargo-machete-v0.10.1-x86_64-unknown-linux-musl.tar.gz'));
  assert.ok(workflow.includes('785d381985140ffa172246d82089adeb7f2eb9c774d961c48f77a4494023afb5'));
  assert.ok(workflow.includes('toolchain: 1.100.1'));
  assert.ok(workflow.includes('--with-metadata .'));
  assert.ok(workflow.includes('OSV-Scanner 2.8.1'));
  assert.ok(workflow.includes('https://github.com/google/osv-scanner/releases/download/v2.8.1/osv-scanner_linux_amd64'));
  assert.ok(workflow.includes('57f5f728d1d2e5fe74c38e9e900d3ce707316b206360cfc3a798eb997d183b1f'));
  assert.ok(workflow.includes('scan source --lockfile=Cargo.lock'));
  assert.ok(workflow.includes('contents: read'));
  assert.ok(!workflow.includes('contents: write'));
  assert.ok(!workflow.includes('--fix'));
});


test('cargo-machete ignores only build-script dependencies proven to be used', () => {
  const path = require('node:path');
  const engineManifest = require('node:fs').readFileSync(
    path.join(__dirname, '..', 'crates', 'brightdesk-language-engine', 'Cargo.toml'),
    'utf8'
  );
  const nativeManifest = require('node:fs').readFileSync(
    path.join(__dirname, '..', 'crates', 'brightdesk-language-native', 'Cargo.toml'),
    'utf8'
  );
  const engineBuild = require('node:fs').readFileSync(
    path.join(__dirname, '..', 'crates', 'brightdesk-language-engine', 'build.rs'),
    'utf8'
  );
  const nativeBuild = require('node:fs').readFileSync(
    path.join(__dirname, '..', 'crates', 'brightdesk-language-native', 'build.rs'),
    'utf8'
  );

  assert.match(engineManifest, /ignored = \["cc"\]/);
  assert.match(nativeManifest, /ignored = \["napi-build"\]/);
  assert.match(engineBuild, /cc::Build::new\(\)/);
  assert.match(nativeBuild, /napi_build::setup\(\)/);
});
