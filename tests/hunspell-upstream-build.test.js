'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const { spawnSync } = require('node:child_process');
const path = require('node:path');

const root = path.resolve(__dirname, '..');
const buildScript = fs.readFileSync(path.join(root, 'crates/brightdesk-language-engine/build.rs'), 'utf8');
const engineSource = fs.readFileSync(path.join(root, 'crates/brightdesk-language-engine/src/lib.rs'), 'utf8');
const notices = fs.readFileSync(path.join(root, 'THIRD_PARTY_NOTICES.md'), 'utf8');

const HUNSPELL_VERSION = '1.7.6';
const HUNSPELL_COMMIT = '15faca15532b34db3106d50f162e5edc2503d6d6';
const EXPECTED_SOURCES = [
  'affentry.cxx',
  'affixmgr.cxx',
  'csutil.cxx',
  'filemgr.cxx',
  'hashmgr.cxx',
  'hunspell.cxx',
  'hunspelltrace.cxx',
  'hunzip.cxx',
  'phonet.cxx',
  'replist.cxx',
  'suggestmgr.cxx'
];

test('Brightdesk pins the selected Hunspell source version and immutable revision', () => {
  assert.match(engineSource, new RegExp('HUNSPELL_VERSION: &str = "' + HUNSPELL_VERSION.replaceAll('.', '\\.') + '"'));
  assert.match(notices, new RegExp('Hunspell ' + HUNSPELL_VERSION.replaceAll('.', '\\.') + '\\n'));
  assert.ok(notices.includes(HUNSPELL_COMMIT), 'third-party notice must record the exact upstream commit');
  const submodule = spawnSync('git', ['-C', path.join(root, 'vendor/hunspell'), 'rev-parse', 'HEAD'], { encoding: 'utf8' });
  assert.equal(submodule.status, 0, 'initialise the Hunspell submodule before running this test');
  assert.equal(submodule.stdout.trim(), HUNSPELL_COMMIT);
});

test('Brightdesk compiles the complete Hunspell 1.7.6 C++14 library source set', () => {
  assert.match(buildScript, /\.std\("c\+\+14"\)/);
  const sourceBlock = /let sources = \[([\s\S]*?)\];/.exec(buildScript);
  assert.ok(sourceBlock, 'build script must declare its explicit Hunspell source list');
  const sources = [...sourceBlock[1].matchAll(/"([a-z]+\.cxx)"/g)].map(match => match[1]);
  assert.deepEqual(sources, EXPECTED_SOURCES);
  assert.match(buildScript, /\.compile\("brightdesk_hunspell_1_7_6"\);/);
});
