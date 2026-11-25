import assert from 'node:assert/strict';
import { test } from 'node:test';
import { keepOneLine, minutesText, oneLine, provenanceText } from './wording';

test('a field that was not found says so, rather than "found by not found"', () => {
  assert.equal(provenanceText('not found; assumed'), 'not found in the file, so assumed');
  assert.equal(provenanceText('the anchor row'), 'found by the anchor row');
  assert.equal(provenanceText(undefined), 'found by a guess');
});

test('one minute is singular', () => {
  assert.equal(minutesText(1), '1 minute');
  assert.equal(minutesText(12), '12 minutes');
});

test('an item stays one paragraph', () => {
  assert.equal(oneLine('I like\r\n  long walks'), 'I like long walks');
  let stopped = false;
  keepOneLine({ key: 'Enter', preventDefault: () => (stopped = true) });
  assert.ok(stopped);
});
