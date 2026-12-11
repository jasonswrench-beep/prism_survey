// The measure library (docs/MEASURE-GROUPS.md): every installed collection in one tab, with one category list that
// Communication is part of, the filters, and the record with its groups, which are edited by hand.

import { useEffect, useRef, useState } from 'react';
import { call, openLink, webAddress } from './bridge';
import { BringIn, EntryFields, Introduction, type Entry, type IntroBlock, type MeasureRef } from './DirectoryView';
import { Icon } from './Icon';
import { ANY_FILTER, cardLine, chooseGroup, chosenFilters, toggle, type Choice, type Facet, type Filters } from './measures';

export interface MeasuresInfo {
  /** A catalogue is installed. Without one, the tab shows the Comm Directory by itself. */
  installed: boolean;
  total: number;
  rights: string;
  groups: Choice[];
  respondents: Choice[];
  populations: Choice[];
  lengths: Choice[];
  verification: Choice[];
  collections: string[];
  languages: string[];
  chapters: string[];
}

interface Card {
  key: string;
  name: string;
  abbreviation: string | null;
  groups: string[];
  items: number | null;
  year: number | null;
  firstAuthor: string | null;
  collection: string;
}

interface Found {
  hits: Card[];
  total: number;
  counts: Partial<Record<Facet, Record<string, number>>>;
}

interface Measure {
  id: string;
  name: string;
  abbreviation?: string;
  collection: string;
  groups: string[];
  version?: string;
  itemCount?: number;
  countUnit?: string;
  responseFormat?: string;
  purpose: string;
  source: string;
  doi?: string;
  articleUrl?: string;
  itemsUrl?: string;
  itemsLocation?: string;
  sample?: string;
  reliability?: string;
  validity?: string;
  respondent?: string;
  populations?: string[];
  languages?: string[];
  verification?: string;
  notes?: string[];
}

interface Opened {
  measure: Measure;
  entry: Entry | null;
  ownTags: boolean;
}

const PAGE = 100;
const NOT_TAGGED = 'not-yet-tagged';

/// One filter: a button that opens a list of checkboxes, each with its count.
function FilterMenu({
  label,
  values,
  chosen,
  counts,
  onToggle,
}: {
  label: string;
  values: Choice[];
  chosen: string[];
  counts: Record<string, number>;
  onToggle: (id: string) => void;
}) {
  const box = useRef<HTMLDetailsElement>(null);
  // A press anywhere outside closes the list. Losing the focus is not enough: an empty part of the page never takes it.
  useEffect(() => {
    const press = (e: PointerEvent) => {
      if (box.current?.open && !box.current.contains(e.target as Node)) box.current.open = false;
    };
    document.addEventListener('pointerdown', press);
    return () => document.removeEventListener('pointerdown', press);
  }, []);
  if (values.length === 0) return null;
  return (
    <details
      ref={box}
      className="filter-menu"
      onBlur={(e) => {
        if (box.current && e.relatedTarget && !box.current.contains(e.relatedTarget as Node)) box.current.open = false;
      }}
      onKeyDown={(e) => {
        if (e.key === 'Escape' && box.current?.open) {
          e.stopPropagation();
          box.current.open = false;
          box.current.querySelector('summary')?.focus();
        }
      }}
    >
      <summary>
        {label}
        {chosen.length > 0 && ` (${chosen.length})`}
      </summary>
      <div className="filter-values" role="group" aria-label={label} tabIndex={-1}>
        {values.map(([id, name]) => (
          <label key={id}>
            <input type="checkbox" checked={chosen.includes(id)} onChange={() => onToggle(id)} />
            <span>{name}</span>
            <span className="muted">{counts[id] ?? 0}</span>
          </label>
        ))}
      </div>
    </details>
  );
}

/// The groups and populations of one measure, edited by hand.
function TagEditor({
  opened,
  info,
  onSaved,
  onClose,
  fail,
}: {
  opened: Opened;
  info: MeasuresInfo;
  onSaved: (o: Opened, what: string) => void;
  onClose: () => void;
  fail: (e: unknown) => void;
}) {
  const [groups, setGroups] = useState(opened.measure.groups);
  const [populations, setPopulations] = useState(opened.measure.populations ?? []);
  const save = (args: Record<string, unknown>, what: string) =>
    call<Opened>('measures.tag', { key: opened.measure.id, ...args })
      .then((o) => onSaved(o, what))
      .catch(fail);
  return (
    <div className="tag-editor">
      <fieldset>
        <legend>Groups</legend>
        <p className="hint">Choose every group that fits. Other is only for a measure that fits none of them.</p>
        <div className="tag-choices">
          {info.groups.map(([id, name]) => (
            <label key={id}>
              <input type="checkbox" checked={groups.includes(id)} onChange={() => setGroups(chooseGroup(groups, id))} />
              {name}
            </label>
          ))}
        </div>
      </fieldset>
      <fieldset>
        <legend>Population</legend>
        <div className="tag-choices">
          {info.populations.map(([id, name]) => (
            <label key={id}>
              <input type="checkbox" checked={populations.includes(id)} onChange={() => setPopulations(toggle(populations, id))} />
              {name}
            </label>
          ))}
        </div>
      </fieldset>
      <div className="buttons wrap">
        <button className="primary" onClick={() => save({ groups, populations }, 'The groups are saved on this computer.')}>
          <Icon name="ui-save" size={16} />
          Save
        </button>
        <button onClick={onClose}>Cancel</button>
        {opened.ownTags && <button onClick={() => save({}, 'The measure has its original groups again.')}>Use the original groups</button>}
      </div>
    </div>
  );
}

export function MeasuresView({
  info,
  initialKey,
  onFindInArticle,
  onImportStored,
  onStartBlank,
  say,
  fail,
}: {
  info: MeasuresInfo;
  initialKey?: string | null;
  onFindInArticle: (m: MeasureRef) => void;
  onImportStored: (m: MeasureRef) => void;
  onStartBlank: (m: MeasureRef) => void;
  say: (t: string) => void;
  fail: (e: unknown) => void;
}) {
  const [query, setQuery] = useState('');
  const [filters, setFilters] = useState<Filters>(ANY_FILTER);
  const [limit, setLimit] = useState(PAGE);
  const [found, setFound] = useState<Found | null>(null);
  const [opened, setOpened] = useState<Opened | null>(null);
  const [editing, setEditing] = useState(false);
  const [intro, setIntro] = useState<IntroBlock[] | null>(null);
  /// Counts the searches sent, so a slow answer never replaces a newer one, and asks again after groups change.
  const asked = useRef(0);
  const [changed, setChanged] = useState(0);

  useEffect(() => {
    const mine = ++asked.current;
    const t = setTimeout(() => {
      call<Found>('measures.search', { query, filters, limit })
        .then((r) => {
          if (mine === asked.current) setFound(r);
        })
        .catch(fail);
    }, 80);
    return () => clearTimeout(t);
    // `fail` is made anew each time the window draws.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [query, filters, limit, changed]);

  async function open(key: string) {
    try {
      const o = await call<Opened>('measures.entry', { key });
      setIntro(null);
      setEditing(false);
      setOpened(o);
    } catch (e) {
      fail(e);
    }
  }

  useEffect(() => {
    if (initialKey) open(initialKey);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [initialKey]);

  const choose = (facet: Facet, values: string[]) => {
    setLimit(PAGE);
    // Chapters belong to the Communication category.
    setFilters((f) => ({ ...f, [facet]: values, ...(facet === 'group' && values[0] !== 'communication' ? { chapter: [] } : {}) }));
  };

  async function showIntro() {
    try {
      const r = await call<{ blocks: IntroBlock[] }>('directory.introduction');
      setOpened(null);
      setIntro(r.blocks);
    } catch (e) {
      fail(e);
    }
  }

  const counts = (f: Facet) => found?.counts[f] ?? {};
  const same = (v: string[]): Choice[] => v.map((x) => [x, x]);
  const nameOf = (list: Choice[], id: string) => list.find(([c]) => c === id)?.[1] ?? id;
  const group = filters.group[0] ?? '';
  const notTagged = counts('group')[NOT_TAGGED] ?? 0;
  const menus: [Facet, string, Choice[]][] = [
    ['respondent', 'Who answers', info.respondents],
    ['population', 'Population', info.populations],
    ['length', 'Length', info.lengths],
    ['language', 'Language', same(info.languages)],
    ['collection', 'Collection', same(info.collections)],
    ['verification', 'Verification', info.verification],
  ];
  const active = chosenFilters(filters, menus);
  const clearFilters = () => {
    setLimit(PAGE);
    setFilters((f) => ({ ...ANY_FILTER, group: f.group, chapter: f.chapter }));
  };
  const m = opened?.measure;

  return (
    <div className="directory">
      <section className="panel directory-list" aria-labelledby="measures-h">
        <h2 id="measures-h">Measures</h2>
        <label className="field">
          <span className="field-label">Search</span>
          <input
            type="search"
            value={query}
            placeholder="Name, abbreviation, purpose, author or year"
            onChange={(e) => {
              setLimit(PAGE);
              setQuery(e.target.value);
            }}
          />
        </label>
        <div className="row">
          <label className="field">
            <span className="field-label">Category</span>
            <select value={group} onChange={(e) => choose('group', e.target.value ? [e.target.value] : [])}>
              <option value="">All categories</option>
              {info.groups.map(([id, name]) => (
                <option key={id} value={id}>
                  {name} ({counts('group')[id] ?? 0})
                </option>
              ))}
              {(notTagged > 0 || group === NOT_TAGGED) && <option value={NOT_TAGGED}>Not yet tagged ({notTagged})</option>}
            </select>
          </label>
          {group === 'communication' && info.chapters.length > 0 && (
            <label className="field">
              <span className="field-label">
                <Icon name="dir-chapter" size={14} />
                Chapter
              </span>
              <select value={filters.chapter[0] ?? ''} onChange={(e) => choose('chapter', e.target.value ? [e.target.value] : [])}>
                <option value="">All chapters</option>
                {info.chapters.map((c) => (
                  <option key={c} value={c}>
                    {c} ({counts('chapter')[c] ?? 0})
                  </option>
                ))}
              </select>
            </label>
          )}
        </div>
        {group === 'communication' && info.chapters.length > 0 && (
          <div className="buttons">
            <button className="small" onClick={showIntro} aria-pressed={!!intro}>
              <Icon name="set-about" size={16} />
              About the Comm Directory
            </button>
          </div>
        )}
        <div className="filter-bar" role="group" aria-label="Filters">
          {menus.map(([facet, label, values]) => (
            <FilterMenu
              key={facet}
              label={label}
              values={values}
              chosen={filters[facet]}
              counts={counts(facet)}
              onToggle={(id) => choose(facet, toggle(filters[facet], id))}
            />
          ))}
        </div>
        {active.length > 0 && (
          <div className="filter-chosen">
            {active.map(({ facet, id, label }) => (
              <button key={facet + id} className="small" onClick={() => choose(facet, toggle(filters[facet], id))} aria-label={`Remove the filter ${label}`}>
                {label}
                <Icon name="ui-close" size={14} />
              </button>
            ))}
            <button className="small" onClick={clearFilters}>
              Clear filters
            </button>
          </div>
        )}
        <p className="muted" role="status">
          {found ? `${found.total.toLocaleString('en-US')} ${found.total === 1 ? 'measure' : 'measures'}` : 'Opening the measures…'}
        </p>
        {found && found.total === 0 && (
          <div className="buttons wrap">
            <span>No measure matches.</span>
            {active.length > 0 && <button onClick={clearFilters}>Clear the filters</button>}
            {group && <button onClick={() => choose('group', [])}>Look in all categories</button>}
          </div>
        )}
        <ul className="dir-hits measure-hits">
          {found?.hits.map((h) => (
            <li key={h.key}>
              <button className={'lib-entry' + (m?.id === h.key ? ' current' : '')} aria-current={m?.id === h.key || undefined} onClick={() => open(h.key)}>
                <span className="lib-title">
                  {h.name}
                  {h.abbreviation && ` (${h.abbreviation})`}
                </span>
                <span className="lib-meta">{cardLine(h)}</span>
                <span className="lib-tags">{h.groups.length ? h.groups.map((g) => nameOf(info.groups, g)).join(' · ') : 'Not yet tagged'}</span>
              </button>
            </li>
          ))}
          {found && found.hits.length < found.total && (
            <li>
              <button onClick={() => setLimit(limit + PAGE)}>Show more</button>
            </li>
          )}
        </ul>
      </section>

      {intro && !opened && <Introduction blocks={intro} onClose={() => setIntro(null)} />}
      {opened && m && (
        <section className="panel directory-entry" aria-labelledby="entry-h">
          <h2 id="entry-h">
            {m.name}
            {m.abbreviation && ` (${m.abbreviation})`}
          </h2>
          <p className="muted">{[m.collection, opened.entry?.chapter, m.version].filter(Boolean).join(' · ')}</p>
          {editing ? (
            <TagEditor
              key={m.id}
              opened={opened}
              info={info}
              fail={fail}
              onClose={() => setEditing(false)}
              onSaved={(o, what) => {
                setOpened(o);
                setEditing(false);
                setChanged((n) => n + 1);
                say(what);
              }}
            />
          ) : (
            <div className="entry-groups">
              <span className="lib-tags">{m.groups.length ? m.groups.map((g) => nameOf(info.groups, g)).join(' · ') : 'Not yet tagged'}</span>
              <button className="small" onClick={() => setEditing(true)}>
                <Icon name="ui-edit" size={16} />
                Edit groups
              </button>
            </div>
          )}
          {opened.entry ? (
            <EntryFields entry={opened.entry} />
          ) : (
            <dl className="entry-fields">
              {(
                [
                  ['Purpose', m.purpose],
                  ['Number of items', m.itemCount ? `${m.itemCount}${m.countUnit ? ` ${m.countUnit}` : ''}` : 'Not recorded'],
                  ['Response format', m.responseFormat],
                  ['Who answers', m.respondent && nameOf(info.respondents, m.respondent)],
                  ['Population', m.populations?.map((p) => nameOf(info.populations, p)).join(', ')],
                  ['Language', m.languages?.join(', ')],
                  ['Sample', m.sample],
                  ['Reliability', m.reliability],
                  ['Validity', m.validity],
                  ['Where to find the items', m.itemsLocation],
                  ['Items link', m.itemsUrl !== m.articleUrl && m.itemsUrl],
                  ['Article link', m.articleUrl],
                  ['Source', m.source],
                  ['Verification', nameOf(info.verification, m.verification ?? 'not-verified')],
                  ['Notes', m.notes?.join('. ')],
                ] as const
              )
                .filter(([, text]) => text)
                .map(([label, text]) => {
                  const link = (label === 'Items link' || label === 'Article link') && typeof text === 'string' && webAddress(text);
                  return (
                    <div key={label}>
                      <dt>{label}</dt>
                      <dd className={label === 'Source' ? 'hanging' : 'entry-text'}>
                        {link ? (
                          // Opens in the person's own browser; the window itself never leaves Prism Survey.
                          <a
                            href={link}
                            className="web-link"
                            title="Opens in your browser"
                            onClick={(e) => {
                              e.preventDefault();
                              openLink(link).catch(fail);
                            }}
                          >
                            {text}
                          </a>
                        ) : (
                          text
                        )}
                      </dd>
                    </div>
                  );
                })}
            </dl>
          )}
          <BringIn
            measure={{ key: m.id }}
            reference={m.source}
            onFindInArticle={onFindInArticle}
            onImportStored={onImportStored}
            onStartBlank={onStartBlank}
            say={say}
            fail={fail}
          />
          {!opened.entry && info.rights && <p className="small-print muted">{info.rights}</p>}
        </section>
      )}
    </div>
  );
}
