import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ANY_FILTER, cardLine, chooseGroup, chosenFilters } from './measures';

test('Other stands alone among the groups', () => {
  assert.deepEqual(chooseGroup(['communication'], 'personality'), ['communication', 'personality']);
  assert.deepEqual(chooseGroup(['communication', 'personality'], 'other'), ['other']);
  assert.deepEqual(chooseGroup(['other'], 'communication'), ['communication']);
  assert.deepEqual(chooseGroup(['other'], 'other'), []);
  assert.deepEqual(chooseGroup(['communication'], 'communication'), []);
});

test('a result says who, when and how long', () => {
  assert.equal(cardLine({ firstAuthor: 'Example', year: 2024, items: 24 }), 'Example, 2024 · 24 items');
  assert.equal(cardLine({ firstAuthor: 'Example', year: null, items: null }), 'Example · Items not recorded');
  assert.equal(cardLine({ firstAuthor: null, year: null, items: 1 }), '1 item');
});

test('the filters in force are named', () => {
  const f = { ...ANY_FILTER, length: ['1-9'] };
  assert.deepEqual(chosenFilters(f, [['length', 'Length', [['1-9', '1 to 9 items']]]]), [
    { facet: 'length', id: '1-9', label: 'Length: 1 to 9 items' },
  ]);
});
