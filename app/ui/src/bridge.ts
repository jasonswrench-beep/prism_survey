// The one door to the engine: every command goes through `call` (app/src-tauri/src/main.rs, crates/prismsurvey-api).
// Inside the desktop window it is a Tauri command. In a plain browser (`npm run dev` beside `prismsurvey serve`, for
// trying the screens) it is the development bridge, and the file pickers become typed paths.

import { invoke } from '@tauri-apps/api/core';
import { ask, open, save } from '@tauri-apps/plugin-dialog';
import { openUrl } from '@tauri-apps/plugin-opener';

export interface ApiError {
  code: string;
  message: string;
}

export const inTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

export async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (inTauri) return invoke<T>('call', { cmd, args: args ?? null });
  const r = await fetch('/rpc', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ cmd, args: args ?? null }) });
  const body = (await r.json()) as { ok: boolean; result?: T; error?: ApiError };
  if (!body.ok) throw body.error ?? { code: 'bridge', message: 'the development bridge did not answer' };
  return body.result as T;
}

export function errorText(e: unknown): string {
  if (e && typeof e === 'object' && 'message' in e) return String((e as ApiError).message);
  return String(e);
}

/// Asks a yes-or-no question and waits for the answer. Inside the window this is the dialog plug-in's own question
/// box. Never use window.confirm there: the plug-in replaces it with a function that returns a promise without waiting,
/// so `!dirty || window.confirm(...)` is always true and work is thrown away without asking (src/dialogs.test.ts).
export async function askYesNo(message: string, yes: string, no: string): Promise<boolean> {
  if (!inTauri) return window.confirm(message);
  return ask(message, { title: 'Prism Survey', kind: 'warning', okLabel: yes, cancelLabel: no });
}

/// A web address the window may open: http or https only, never a file or a program.
export function webAddress(text: string | null | undefined): string | null {
  if (!text) return null;
  try {
    const u = new URL(text.trim());
    return u.protocol === 'https:' || u.protocol === 'http:' ? u.href : null;
  } catch {
    return null;
  }
}

/// Opens a web address in the person's own browser, never inside the window.
export async function openLink(url: string): Promise<void> {
  const u = webAddress(url);
  if (!u) throw { code: 'bad_link', message: `"${url}" is not a web address` };
  if (inTauri) await openUrl(u);
  else window.open(u, '_blank', 'noopener');
}

export async function pickFile(title: string, extensions: string[], label: string): Promise<string | null> {
  if (!inTauri) return window.prompt(`${title} (${extensions.join(', ')}): type the full path`);
  const r = await open({ title, multiple: false, directory: false, filters: [{ name: label, extensions }] });
  return typeof r === 'string' ? r : null;
}

export async function pickFolder(title: string): Promise<string | null> {
  if (!inTauri) return window.prompt(`${title}: type the full path`);
  const r = await open({ title, multiple: false, directory: true });
  return typeof r === 'string' ? r : null;
}

export async function pickSave(title: string, defaultPath: string, extensions: string[], label: string): Promise<string | null> {
  if (!inTauri) return window.prompt(`${title}: type the full path`, defaultPath);
  const r = await save({ title, defaultPath, filters: [{ name: label, extensions }] });
  return r ?? null;
}
