import assert from 'node:assert/strict';
import { test } from 'node:test';
import { keepOneLine, minutesText, oneLine, provenanceText, questionsText, stemProblem, typedQuestions } from './wording';

test('a field that was not found says so, rather than "found by not found"', () => {
  assert.equal(provenanceText('not found; assumed'), 'not found in the file, so assumed');
  assert.equal(provenanceText('the anchor row'), 'found by the anchor row');
  assert.equal(provenanceText(undefined), 'found by a guess');
});

test('one minute is singular', () => {
  assert.equal(minutesText(1), '1 minute');
  assert.equal(minutesText(12), '12 minutes');
});

test('answer choices and answer lines are not questions', () => {
  assert.equal(typedQuestions('Age? ____\nDo you drive?\n☐ Yes\n☐ No'), 2);
  assert.equal(typedQuestions('What would you change?\n______\n______\n'), 1);
  assert.equal(questionsText(1), '1 question');
  assert.equal(questionsText(0), '0 questions');
});

test('a stem makes a usable column name', () => {
  assert.equal(stemProblem('tb_'), null);
  assert.ok(stemProblem('1b'));
  assert.ok(stemProblem('team b'));
});

test('an item stays one paragraph', () => {
  assert.equal(oneLine('I like\r\n  long walks'), 'I like long walks');
  let stopped = false;
  keepOneLine({ key: 'Enter', preventDefault: () => (stopped = true) });
  assert.ok(stopped);
});
