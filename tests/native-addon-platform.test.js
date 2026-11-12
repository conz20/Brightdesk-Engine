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
