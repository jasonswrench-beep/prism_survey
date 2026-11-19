// Guards the questions that protect unsaved work. Inside the window the dialog plug-in replaces window.confirm with an
// async function, so `!dirty || window.confirm(...)` is always true and work is thrown away without asking. Every
// question goes through askYesNo in bridge.ts, which waits, and the window must be allowed to show the box.

import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const SRC = dirname(fileURLToPath(import.meta.url));
const sources = readdirSync(SRC, { recursive: true, encoding: 'utf8' })
  .filter((f) => /\.(ts|tsx)$/.test(f) && !f.endsWith('.test.ts'))
  .map((f) => ({ file: f, text: readFileSync(join(SRC, f), 'utf8') }));

test('no screen asks with window.confirm or window.alert', () => {
  for (const { file, text } of sources) {
    const code = text.replace(/\/\/[^\n]*/g, '');
    // Both spellings: window.confirm(...) and a bare confirm(...) or alert(...), which reach the same replaced function.
    const uses = (code.match(/(?:window\.|(?<![\w.]))(confirm|alert)\s*\(/g) ?? []).length;
    // bridge.ts keeps one window.confirm, for the browser preview only, where it is the browser's own box.
    const allowed = file === 'bridge.ts' ? 1 : 0;
    assert.equal(uses, allowed, `${file} calls window.confirm or window.alert; use askYesNo from bridge.ts`);
  }
});

test('every question is waited for', () => {
  for (const { file, text } of sources) {
    for (const line of text.split('\n')) {
      if (/askYesNo\(/.test(line) && !/export async function askYesNo/.test(line)) {
        assert.match(line, /await askYesNo\(/, `${file}: askYesNo must be awaited: ${line.trim()}`);
      }
      for (const name of ['confirmDiscard', 'confirmStudyDiscard']) {
        if (new RegExp(`${name}\\(\\)`).test(line)) {
          assert.match(line, new RegExp(`await ${name}\\(\\)`), `${file}: ${name} must be awaited: ${line.trim()}`);
        }
      }
    }
  }
});

test('the window may show the question box', () => {
  const caps = JSON.parse(readFileSync(join(SRC, '..', '..', 'src-tauri', 'capabilities', 'default.json'), 'utf8'));
  assert.ok(caps.permissions.includes('dialog:allow-message'), 'capabilities/default.json must allow dialog:allow-message');
});
