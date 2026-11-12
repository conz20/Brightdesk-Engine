'use strict';

const path = require('node:path');

const LIBRARY_FILES = Object.freeze({
  darwin: 'libbrightdesk_language_native.dylib',
  win32: 'brightdesk_language_native.dll',
  linux: 'libbrightdesk_language_native.so'
});

function assertSupportedPlatform(platform) {
  if (!Object.prototype.hasOwnProperty.call(LIBRARY_FILES, platform)) {
    throw new Error('Unsupported native addon build platform: ' + String(platform));
  }
}

function nativeLibraryFileName(platform = process.platform) {
  assertSupportedPlatform(platform);
  return LIBRARY_FILES[platform];
}

function nativeModulePath(platform = process.platform, releaseDirectory = path.resolve('target', 'release')) {
  assertSupportedPlatform(platform);
  const pathApi = platform === 'win32' ? path.win32 : path.posix;
  return pathApi.join(releaseDirectory, 'brightdesk_language_native.node');
}

module.exports = { nativeLibraryFileName, nativeModulePath };
