'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const nativePath = process.env.BRIGHTDESK_NATIVE_MODULE;
if (!nativePath) {
  throw new Error('BRIGHTDESK_NATIVE_MODULE must point to the compiled Brightdesk Node-API module.');
}

const native = require(path.resolve(nativePath));
const fixtureRoot = path.join(
  __dirname,
  '..',
  'crates',
  'brightdesk-language-engine',
  'tests',
  'fixtures'
);

test('compiled Node-API module reports the pinned local engine', () => {
  const info = native.engineInfo();
  assert.equal(info.name, 'Brightdesk Shared Language Engine');
  assert.equal(info.hunspellVersion, '1.7.6');
  assert.equal(info.icu4xVersion, '2.4.0');
  assert.equal(info.networkAccess, false);
  assert.equal(info.localProcessing, true);
});

test('compiled native engine checks words and returns suggestions', () => {
  const checker = new native.NativeSpellChecker(
    path.join(fixtureRoot, 'en-test.aff'),
    path.join(fixtureRoot, 'en-test.dic')
  );

  assert.equal(checker.checkWord('hello'), true);
  assert.equal(checker.checkWord('hellos'), true);
  assert.equal(checker.checkWord('café'), true);
  assert.equal(checker.checkWord('wurld'), false);
  assert.ok(checker.suggest('wurld').length > 0);
});

test('compiled native engine reports locale-aware UTF-8 byte offsets', () => {
  const checker = new native.NativeSpellChecker(
    path.join(fixtureRoot, 'en-test.aff'),
    path.join(fixtureRoot, 'en-test.dic')
  );
  const issues = checker.checkText('en-AU', 'café, wurld!');

  assert.equal(issues.length, 1);
  assert.equal(issues[0].word, 'wurld');
  assert.equal(issues[0].start, Buffer.byteLength('café, ', 'utf8'));
  assert.equal(issues[0].end, Buffer.byteLength('café, wurld', 'utf8'));
  assert.ok(Array.isArray(issues[0].suggestions));
});

test('compiled native engine rejects malformed BCP 47 language tags', () => {
  const checker = new native.NativeSpellChecker(
    path.join(fixtureRoot, 'en-test.aff'),
    path.join(fixtureRoot, 'en-test.dic')
  );
  assert.throws(() => checker.checkText('en_AU', 'hello'), /language|locale/i);
});
