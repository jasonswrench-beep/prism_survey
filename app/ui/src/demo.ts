// OpenStage Studio's demo mode, for its tutorial videos (app/src-tauri/src/demo.rs). Off unless the window was started with
// Studio's flags, which make the shell set the page global __OPENSTAGE_DEMO_HOOK__ before this page runs. Then Studio's hook
// (demohook/, a copy made by scripts/demo-hook-sync.mjs) lets Studio's player press and type in the window, open a demo stage by
// name and put the window back to a known state, and every control is given a stable name (demonames.ts). The same idea as
// PrismStatistics' demo branch.
//
// In demo mode no Windows box ever opens (it would open outside the recorded window, where Studio cannot press anything):
// - a box for choosing a file (bridge.ts) answers with the next file the stage offers for its kind (Files/<kind>, see kindsFor);
// - a box for saving answers with the name it suggests: a scale or a questionnaire in the library, a Word file in Exports;
// - a yes-or-no question is answered yes (the take shows what the yes does), and a box asking for words (Rename or merge this
//   tag) answers with the stage's next `prompts` entry;
// - the clipboard is the page's own: a copy stays in the window.

import { startDemoHook } from './demohook/hook';
import { keepControlsNamed } from './demonames';

type Invoke = (cmd: string, args?: Record<string, unknown>, options?: unknown) => Promise<unknown>;
type Internals = { invoke: Invoke };

export function inDemoMode(): boolean {
  return typeof window !== 'undefined' && '__OPENSTAGE_DEMO_HOOK__' in window;
}

const internals = () => (window as unknown as { __TAURI_INTERNALS__: Internals }).__TAURI_INTERNALS__;
const shell = <T,>(cmd: string, args: Record<string, unknown> = {}) => internals().invoke(cmd, args) as Promise<T>;

/** What a stage asks the window to open once it is drawn afresh. */
export type DemoView = {
  tab?: 'scales' | 'questionnaire' | 'directory' | 'help';
  scale?: string;
  study?: string;
  sample?: boolean;
  newScale?: string;
  newStudy?: boolean;
  help?: string;
};
type Plan = DemoView & { prompts?: string[] };

// The App is drawn afresh for every stage (main.tsx keys it by this number), and reads the stage's view as it mounts.
let epoch = 0;
let view: DemoView | null = null;
const remounts = new Set<(n: number) => void>();
let mounted: (() => void) | null = null;
export function onDemoRemount(f: (n: number) => void): () => void {
  remounts.add(f);
  return () => remounts.delete(f);
}
export function demoEpoch(): number {
  return epoch;
}
/** The App calls this as it mounts: the stage's view to show (null outside demo mode or before any stage). */
export function takeDemoView(): DemoView | null {
  const v = view;
  view = null;
  return v;
}
/** The App calls this once it has shown the stage's view. */
export function demoShown(): void {
  mounted?.();
  mounted = null;
}

// ---- Boxes ----

/** The kinds of Files/<kind> a box for one of these endings answers from, in order. */
function kindsFor(endings: string[], directory = false): string[] {
  if (directory) return ['folder'];
  const e = endings.map((x) => x.replace(/^\./, '').toLowerCase()).filter((x) => x && x !== '*');
  const kinds: string[] = [];
  if (e.includes('pdf')) kinds.push('article');
  if (e.includes('pstudy')) kinds.push('study');
  if (e.includes('pscale')) kinds.push('scale');
  if (e.includes('docx') || e.includes('txt')) kinds.push('stored');
  kinds.push(...e, 'any');
  return [...new Set(kinds)];
}

/** A box for choosing a file, in demo mode: the stage's next file of its kind, or nothing (as if cancelled). */
export async function demoPickFile(extensions: string[]): Promise<string | null> {
  const paths = await shell<string[]>('demo_next', { kinds: kindsFor(extensions) });
  return paths[0] ?? null;
}

export async function demoPickFolder(): Promise<string | null> {
  const paths = await shell<string[]>('demo_next', { kinds: ['folder'] });
  return paths[0] ?? null;
}

/** A box for saving, in demo mode: the name it suggests, in the library (a scale or questionnaire) or Exports. */
export async function demoPickSave(defaultPath: string): Promise<string | null> {
  const name = defaultPath.split(/[\\/]/).pop() || 'export';
  return shell<string | null>('demo_save_path', { name });
}

// ---- Words asked for, and the clipboard ----

let prompts: string[] = [];

function answerPrompts() {
  window.prompt = (_message?: string, preset?: string) => (prompts.length ? prompts.shift()! : (preset ?? null));
}

/** The page's clipboard is its own in demo mode: a take never reads or replaces the person's. */
function ownClipboard() {
  let copied = '';
  try {
    Object.defineProperty(navigator, 'clipboard', {
      configurable: true,
      value: {
        writeText: (text: string) => ((copied = String(text)), Promise.resolve()),
        write: () => Promise.resolve(),
        readText: () => Promise.resolve(copied),
      },
    });
  } catch {
    // The window keeps the system's clipboard.
  }
}

// ---- Stages ----

function closeEverything() {
  (document.activeElement as HTMLElement | null)?.blur?.();
}

async function loadStage(name: string) {
  const plan = await shell<Plan>('demo_load', { name });
  prompts = [...(plan.prompts ?? [])];
  // The window's own settings (update preferences) start afresh for every stage: they live in the page's storage.
  try {
    localStorage.clear();
    sessionStorage.clear();
  } catch {
    /* no storage */
  }
  view = { tab: plan.tab, scale: plan.scale, study: plan.study, sample: plan.sample, newScale: plan.newScale, newStudy: plan.newStudy, help: plan.help };
  const shown = new Promise<void>((resolve) => (mounted = resolve));
  epoch += 1;
  remounts.forEach((f) => f(epoch));
  await Promise.race([shown, new Promise((r) => setTimeout(r, 4000))]);
  await new Promise((r) => setTimeout(r, 300));
}

/** Start the hook, in demo mode only. */
export function startDemo(): void {
  if (!inDemoMode()) return;
  keepControlsNamed(document);
  answerPrompts();
  ownClipboard();
  startDemoHook({
    program: 'Prism Survey',
    loadDemo: loadStage,
    reset: closeEverything,
    busy: () => !!document.querySelector('[aria-busy=true]'),
  });
}
