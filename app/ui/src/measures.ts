// The measure library's small rules, apart from the screen so they can be tested.

/// An id and the name shown for it.
export type Choice = [string, string];

export type Facet = 'group' | 'respondent' | 'population' | 'length' | 'language' | 'collection' | 'verification' | 'chapter';

export type Filters = Record<Facet, string[]>;

export const ANY_FILTER: Filters = {
  group: [],
  respondent: [],
  population: [],
  length: [],
  language: [],
  collection: [],
  verification: [],
  chapter: [],
};

export const toggle = (list: string[], id: string): string[] => (list.includes(id) ? list.filter((x) => x !== id) : [...list, id]);

/// Other stands alone: choosing it clears the rest, and choosing another group clears it.
export function chooseGroup(groups: string[], id: string): string[] {
  if (id === 'other') return groups.includes('other') ? [] : ['other'];
  return toggle(
    groups.filter((g) => g !== 'other'),
    id,
  );
}

/// The filter values in force, with the names to show for them.
export function chosenFilters(filters: Filters, menus: [Facet, string, Choice[]][]): { facet: Facet; id: string; label: string }[] {
  return menus.flatMap(([facet, title, values]) =>
    filters[facet].map((id) => ({ facet, id, label: `${title}: ${values.find(([c]) => c === id)?.[1] ?? id}` })),
  );
}

/// "McCroskey, 1982 · 24 items".
export function cardLine(c: { firstAuthor: string | null; year: number | null; items: number | null }): string {
  const who = [c.firstAuthor, c.year].filter(Boolean).join(', ');
  const items = c.items ? `${c.items} ${c.items === 1 ? 'item' : 'items'}` : 'Items not recorded';
  return [who, items].filter(Boolean).join(' · ');
}
