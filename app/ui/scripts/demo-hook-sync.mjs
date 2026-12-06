// Makes the program's copy of OpenStage Studio's demo-mode hook (src/demohook/hook.ts and src/demohook/protocol.ts) from Studio's own
// source (demo-hook/hook.ts and demo-hook/protocol.ts), so the copy is never edited by hand. The same idea as PrismStatistics' and Prism Transcribe's
// scripts/demo-hook-sync.mjs. Studio is Apache-2.0, by the same owner as this program.
//
//   node scripts/demo-hook-sync.mjs [--studio <folder of OpenStage Studio>]     (default: OpenStage_Studio beside this repository)
//
// Run it again whenever Studio's hook changes, and commit the two files with the Studio commit they name.
import { execFileSync } from 'node:child_process';
import fs from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ui = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const repo = path.resolve(ui, '..', '..');
const i = process.argv.indexOf('--studio');
const candidates = i >= 0 ? [process.argv[i + 1]] : [path.join(repo, '..', 'OpenStage_Studio')];
const studio = path.resolve(candidates[0]);
const from = path.join(studio, 'demo-hook');

let commit = 'unknown';
try {
  commit = execFileSync('git', ['-C', studio, 'log', '-1', '--format=%h', '--', 'demo-hook'], { encoding: 'utf8' }).trim() || 'unknown';
  const dirty = execFileSync('git', ['-C', studio, 'status', '--porcelain', '--', 'demo-hook'], { encoding: 'utf8' }).trim();
  if (dirty) commit += ' with changes not yet committed';
} catch {
  /* not a git checkout: the header says unknown */
}

const out = path.join(ui, 'src', 'demohook');
await fs.mkdir(out, { recursive: true });
for (const name of ['protocol.ts', 'hook.ts']) {
  let ts = await fs.readFile(path.join(from, name), 'utf8');
  // This program's TypeScript settings do not allow ".ts" in an import; Vite finds the file either way.
  ts = ts.replaceAll('"./protocol.ts"', '"./protocol"');
  const code = ts.split('\n').filter((line) => !/^\s*(\/\/|\*|\/\*)/.test(line)).join('\n');
  if (/from\s+["'][^"']+\.ts["']/.test(code)) throw new Error(`${name} imports a TypeScript file this script does not know how to point at.`);
  const header =
    `// @ts-nocheck\n// Made by scripts/demo-hook-sync.mjs from OpenStage Studio's demo-hook/${name} (Studio commit ${commit}). Do not edit: change\n` +
    `// Studio's file and run the script again. Apache-2.0, the same owner as this program.\n`;
  await fs.writeFile(path.join(out, name), header + ts.replace(/\r\n/g, '\n'), 'utf8');
  console.log(`src/demohook/${name} made from ${path.join(from, name)} (Studio commit ${commit}).`);
}
