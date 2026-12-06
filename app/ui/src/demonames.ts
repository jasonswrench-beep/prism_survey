// Demo mode only (OpenStage Studio's tutorial videos, demo.ts): gives the window's controls the stable names Studio's scripts find
// them by, so no control has to be named by hand. The same idea as PrismStatistics' demo branch (app/ui/src/demonames.ts), fitted
// to this window:
//
// * a control is named by where it is and by the words the code gives it: `tab.questionnaire` (the tabs at the top),
//   `toolbar.import-stored-scale`, `library.search` (the library on the left), and in the main area the tab's name:
//   `scales.title`, `scales.item-3-text`, `questionnaire.short-cover-letter`, `help.*`;
// * the words are the control's accessible name as the code sets it: aria-label, its label, its own text (a button's first
//   line), its title, its placeholder; made plain (`Import stored scale...` is `import-stored-scale`);
// * an element id the code chose (one with a hyphen or an underscore and no digits run) is used as it is;
// * two controls with the same name on screen: the second and later get `.2`, `.3`, in the order they are on the page;
// * the main area is `main.view`, and an area that scrolls on its own `<where>.<class>.scroll`.
//
// The names follow the program's words, so they hold for the build the videos are made with; a reworded control gets a new name.
// A name set by hand (`data-demo-id` in the code) is kept.

const CONTROLS =
  "button, input, select, textarea, a[href], summary, [role=button], [role=tab], [role=checkbox], [role=radio], [role=switch], [role=slider], [role=option], [role=menuitem], [role=treeitem], [role=row], [role=gridcell], [role=columnheader], [role=link], [contenteditable=true], [tabindex]:not([tabindex='-1'])";
const MADE = 'data-demo-named';

export function plain(words: string | null | undefined): string {
  const s = String(words || '')
    .toLowerCase()
    .normalize('NFKD')
    .replace(/[̀-ͯ]/g, '')
    .replace(/&/g, ' and ')
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '');
  if (s.length <= 40) return s;
  const cut = s.slice(0, 40);
  const at = cut.lastIndexOf('-');
  return at > 20 ? cut.slice(0, at) : cut;
}

function chosenId(id: string): boolean {
  // React's useId ids (":r1:") and ids made from a dialog's id and a running number are not chosen names.
  return !!id && /^[a-z][a-zA-Z]*([-_][a-zA-Z]+)+$/.test(id);
}

function textOf(el: Element | null): string {
  return (el?.textContent || '').replace(/\s+/g, ' ').trim();
}

/** The words that name a control, as the code gives them. */
export function wordsOf(el: HTMLElement): string {
  const aria = el.getAttribute('aria-label');
  if (aria) return aria;
  const by = el.getAttribute('aria-labelledby');
  if (by) {
    const t = by
      .split(/\s+/)
      .map((id) => document.getElementById(id))
      .filter(Boolean)
      .map(textOf)
      .join(' ');
    if (t) return t;
  }
  const labels = (el as HTMLInputElement).labels;
  if (labels && labels.length) {
    const t = textOf(labels[0]).replace(textOf(el), '').trim();
    if (t) return t;
  }
  if (!(el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement || el instanceof HTMLSelectElement)) {
    // A menu item's own words, without the key or the arrow shown beside it.
    if (el.getAttribute('role') === 'menuitem') {
      const own = Array.from(el.childNodes)
        .filter((n) => n.nodeType === Node.TEXT_NODE)
        .map((n) => n.textContent ?? '')
        .join(' ')
        .trim();
      if (own) return own;
    }
    // A button with a title and a line under it (a tile on Home, an answer in Help me choose) is named by its title alone.
    const inner = typeof el.innerText === 'string' ? el.innerText.trim() : '';
    const button = el.tagName === 'BUTTON' || el.getAttribute('role') === 'button';
    const t = inner ? (button ? inner.split(/\n/)[0] : inner).replace(/\s+/g, ' ').trim() : textOf(el);
    if (t) return t;
  }
  return el.getAttribute('title') || el.getAttribute('placeholder') || el.getAttribute('name') || (el instanceof HTMLInputElement ? el.type : '') || el.tagName.toLowerCase();
}

function labelOf(box: Element): string {
  const by = box.getAttribute('aria-labelledby');
  const title = by ? document.getElementById(by.split(/\s+/)[0]) : null;
  return title ? textOf(title) : box.getAttribute('aria-label') || '';
}

/** The tab shown now. */
function screenName(doc: Document): string {
  const current = doc.querySelector('.tabs [role=tab][aria-selected=true]');
  return plain(Array.from(current?.childNodes ?? []).filter((n) => n.nodeType === Node.TEXT_NODE).map((n) => n.textContent).join(' ')) || 'screen';
}

/** Where a control is: the first part of its name. */
function whereOf(el: Element): string {
  const dlg = el.closest('[role=dialog], [role=alertdialog], dialog');
  if (dlg) return 'dialog.' + (plain(labelOf(dlg)) || 'window');
  if (el.closest('.tabs')) return 'tab';
  if (el.closest('header.toolbar')) return 'toolbar';
  if (el.closest('nav.library')) return 'library';
  if (el.closest('main')) return screenName(el.ownerDocument);
  return 'page';
}

function nameOf(el: HTMLElement): string {
  if (chosenId(el.id)) return el.id;
  const where = whereOf(el);
  if (el.getAttribute('role') === 'option') {
    const list = el.closest('[role=listbox]');
    const first = (el.getAttribute('aria-label') ?? '').split(',')[0] || wordsOf(el);
    return `${where}.${plain(list ? labelOf(list) : 'list') || 'list'}.${plain(first) || 'item'}`;
  }
  return where + '.' + (plain(wordsOf(el)) || el.tagName.toLowerCase());
}

function give(el: HTMLElement, name: string, used: Set<string>) {
  if (used.has(name)) {
    let n = 2;
    while (used.has(`${name}.${n}`)) n++;
    name = `${name}.${n}`;
  }
  used.add(name);
  if (el.dataset.demoId !== name) el.dataset.demoId = name;
  el.setAttribute(MADE, '');
}

/** Names every control on the page now. Names made here are made again each time, so a list that changes is named afresh. */
export function nameControls(doc: Document): void {
  const used = new Set<string>();
  const all = Array.from(doc.querySelectorAll<HTMLElement>(CONTROLS));
  for (const el of all) if (el.dataset.demoId && !el.hasAttribute(MADE)) used.add(el.dataset.demoId);
  for (const el of all) {
    if (el.dataset.demoId && !el.hasAttribute(MADE)) continue;
    // A file box is named only while it shows (Add Cases and Add Variables have one); a hidden one is pressed by a button's code.
    if (el instanceof HTMLInputElement && el.type === 'file' && el.getClientRects().length === 0) continue;
    give(el, nameOf(el), used);
  }
  const view = doc.querySelector<HTMLElement>('main');
  if (view && (!view.dataset.demoId || view.hasAttribute(MADE))) give(view, 'main.view', used);
  for (const dlg of Array.from(doc.querySelectorAll<HTMLElement>('[role=dialog], [role=alertdialog], dialog'))) {
    if (dlg.dataset.demoId && !dlg.hasAttribute(MADE)) continue;
    give(dlg, 'dialog.' + (plain(labelOf(dlg)) || 'window') + '.window', used);
  }
  // An area that scrolls on its own (the data grid, a long window's content, the output) while its content is longer than it.
  const win = doc.defaultView;
  for (const area of Array.from(doc.querySelectorAll<HTMLElement>('div[class], section[class], nav[class], ul[class], table[class], main'))) {
    if (area.dataset.demoId && !area.hasAttribute(MADE)) continue;
    if (area.hasAttribute(MADE) && area.dataset.demoId?.endsWith('.scroll')) {
      used.add(area.dataset.demoId);
      continue;
    }
    if (!win || (area.scrollHeight <= area.clientHeight + 1 && area.scrollWidth <= area.clientWidth + 1)) continue;
    const style = win.getComputedStyle(area);
    if (!['auto', 'scroll'].includes(style.overflowY) && !['auto', 'scroll'].includes(style.overflowX)) continue;
    // The screen and a window that scrolls keep their own names (main.view, dialog.<title>.window); a scroll there is aimed at them.
    if (area.matches("main, [role=dialog], [role=alertdialog], dialog")) continue;
    give(area, `${whereOf(area)}.${plain(area.classList[0]) || 'area'}.scroll`, used);
  }
}

/** Keeps the names up to date as the window draws: after every change to the page, once that change is done. */
export function keepControlsNamed(doc: Document): void {
  let queued = false;
  const observer = new MutationObserver(() => {
    if (!queued) {
      queued = true;
      queueMicrotask(run);
    }
  });
  function run() {
    queued = false;
    observer.disconnect();
    nameControls(doc);
    observer.observe(doc.documentElement, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ['id', 'role', 'tabindex', 'aria-label', 'aria-labelledby', 'aria-selected'] });
  }
  if (doc.readyState === 'loading') doc.addEventListener('DOMContentLoaded', run, { once: true });
  else run();
}
