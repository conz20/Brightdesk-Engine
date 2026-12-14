'use strict';

const assert = require('node:assert/strict');
const test = require('node:test');

const modulePath = process.env.BRIGHTDESK_SPREADSHEET_NATIVE_MODULE;
if (!modulePath) {
  throw new Error('BRIGHTDESK_SPREADSHEET_NATIVE_MODULE must point to the built addon.');
}

const engine = require(modulePath);

test('native spreadsheet addon reports local engine metadata', () => {
  const info = engine.spreadsheetEngineInfo();
  assert.equal(info.name, 'Brightdesk Spreadsheet Engine');
  assert.equal(info.apiVersion, 1);
  assert.equal(info.networkAccess, false);
  assert.equal(info.localProcessing, true);
});

test('native spreadsheet addon calculates a local workbook through JSON', () => {
  const request = JSON.stringify({
    api_version: 1,
    date_system: 'excel_1900',
    worksheets: [{
      name: 'Sheet1',
      cells: [
        { row: 0, column: 0, input: '5' },
        { row: 0, column: 1, input: '=A1+2' }
      ]
    }]
  });

  const response = engine.calculateWorkbook(request);
  const result = JSON.parse(response);
  const answer = result.worksheets[0].cells.find(
    cell => cell.row === 0 && cell.column === 1
  );

  assert.equal(result.api_version, 1);
  assert.deepEqual(answer.value, { type: 'number', value: 7.0 });
});

test('native spreadsheet addon rejects malformed requests', () => {
  assert.throws(
    () => engine.calculateWorkbook('{not json}'),
    /Invalid spreadsheet request JSON/
  );
});
