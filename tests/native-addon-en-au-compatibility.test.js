'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const nativePath = process.env.BRIGHTDESK_NATIVE_MODULE;
if (!nativePath) {
  throw new Error('BRIGHTDESK_NATIVE_MODULE must point to the compiled Brightdesk Node-API module.');
}

const dictionaryDirectory = process.env.BRIGHTDESK_EN_AU_DICTIONARY_DIR;
if (!dictionaryDirectory) {
  throw new Error('BRIGHTDESK_EN_AU_DICTIONARY_DIR must point to the pinned English (Australia) source fixture.');
}

const native = require(path.resolve(nativePath));
const affPath = path.join(dictionaryDirectory, 'index.aff');
const dicPath = path.join(dictionaryDirectory, 'index.dic');

function australianDictionary() {
  for (const filePath of [affPath, dicPath]) {
    const info = fs.lstatSync(filePath);
    assert.ok(info.isFile(), 'dictionary fixture files must be regular files');
    assert.ok(!info.isSymbolicLink(), 'dictionary fixture files must not be symbolic links');
    assert.ok(info.size > 0, 'dictionary fixture files must not be empty');
  }
  return new native.NativeSpellChecker(affPath, dicPath);
}

test('loads the exact pinned English (Australia) dictionary with native Hunspell', () => {
  const checker = australianDictionary();
  for (const word of [
    'colour',
    'colours',
    'organise',
    'organises',
    'organised',
    'organisation',
    'centre',
    'centres',
    'theatre',
    'theatres',
    'traveller',
    'travellers',
    'licence',
    'license',
    'favourite',
    'favourites'
  ]) {
    assert.equal(checker.checkWord(word), true, 'Australian dictionary should accept ' + word);
  }
});

test('distinguishes common Australian and US spelling forms', () => {
  const checker = australianDictionary();
  for (const word of [
    'color',
    'colors',
    'organize',
    'organization',
    'center',
    'theater',
    'traveler',
    'favorite'
  ]) {
    assert.equal(checker.checkWord(word), false, 'Australian dictionary should flag ' + word);
  }
});

test('checks Australian English text locally and reports only unsupported US spellings', () => {
  const checker = australianDictionary();
  const australian = checker.checkText('en-AU', 'We organise colour at the centre.');
  assert.deepEqual(australian, []);

  const american = checker.checkText('en-AU', 'We organize color.');
  assert.deepEqual(american.map(issue => issue.word), ['organize', 'color']);
});
