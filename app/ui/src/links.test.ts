// Guards the links to a measure's article and items (docs/DECISIONS.md 96): they open in the person's own browser,
// and the window may open web addresses only, never a file or a program.

import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { webAddress } from './bridge';

const SRC = dirname(fileURLToPath(import.meta.url));

test('only http and https addresses are opened', () => {
  assert.equal(webAddress('https://doi.org/10.1000/xyz'), 'https://doi.org/10.1000/xyz');
  assert.equal(webAddress(' http://example.org/a b '), 'http://example.org/a%20b');
  for (const bad of ['file:///C:/Windows/System32/calc.exe', 'C:\\Windows\\notepad.exe', 'javascript:alert(1)', 'mailto:a@b.c', 'Table 2, p. 45', '', null, undefined]) {
    assert.equal(webAddress(bad), null, String(bad));
  }
});

test('the window is allowed to open web addresses and nothing else', () => {
  const cap = JSON.parse(readFileSync(join(SRC, '../../src-tauri/capabilities/default.json'), 'utf8')) as { permissions: unknown[] };
  const opener = cap.permissions.filter((p) => JSON.stringify(p).includes('opener'));
  assert.deepEqual(opener, [{ identifier: 'opener:allow-open-url', allow: [{ url: 'https://*' }, { url: 'http://*' }] }]);
});

test('links are opened through bridge.ts only', () => {
  const sources = readdirSync(SRC, { recursive: true, encoding: 'utf8' }).filter((f) => /\.tsx?$/.test(f) && !f.endsWith('.test.ts'));
  for (const f of sources) {
    if (f === 'bridge.ts') continue;
    const text = readFileSync(join(SRC, f), 'utf8');
    assert.ok(!text.includes('plugin-opener') && !/\bopenUrl\(/.test(text), `${f} opens a link without the check in bridge.ts`);
  }
});
