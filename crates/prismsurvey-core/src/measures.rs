//! Search over the measure library (docs/MEASURE-GROUPS.md, sections 3 and 4). It looks in a measure's name, abbreviation,
//! purpose, authors and year, and ignores capitals, accents, spaces and hyphens. An exact abbreviation comes first, then
//! names, then authors and years, then purposes. Everything runs on this computer.

use crate::catalogue::{self, Measure, NOT_TAGGED, NOT_VERIFIED};
use crate::text::edit_distance;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Facet {
    Group,
    Respondent,
    Population,
    Length,
    Language,
    Collection,
    Verification,
    /// The Comm Directory's chapters.
    Chapter,
}

/// Values chosen in one facet widen the list; different facets narrow it.
pub type Filters = BTreeMap<Facet, Vec<String>>;

/// What the list shows for a measure.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub key: String,
    pub name: String,
    pub abbreviation: Option<String>,
    pub groups: Vec<String>,
    pub items: Option<u32>,
    pub year: Option<u16>,
    pub first_author: Option<String>,
    pub collection: String,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    /// Best first, or A to Z when nothing was typed. Each measure is here once.
    pub hits: Vec<Card>,
    /// For each facet, how many measures each value gives with the search and the other facets as they are. A value
    /// that gives none is left out.
    pub counts: BTreeMap<Facet, BTreeMap<String, usize>>,
}

/// Lower case without accents.
fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.nfkd().filter(|c| !is_combining_mark(*c)) {
        match c {
            'ø' | 'Ø' => out.push('o'),
            'ł' | 'Ł' => out.push('l'),
            'đ' | 'Đ' => out.push('d'),
            'ı' => out.push('i'),
            'ß' => out.push_str("ss"),
            'æ' | 'Æ' => out.push_str("ae"),
            c => out.extend(c.to_lowercase()),
        }
    }
    out
}

/// Letters and digits only, folded: "PRCA-24", "prca 24" and "PRCA24" are the same.
pub fn squash(s: &str) -> String {
    fold(s).chars().filter(|c| c.is_alphanumeric()).collect()
}

/// A text with its spaces and punctuation taken out, and where its words began.
struct Text {
    squashed: String,
    starts: Vec<usize>,
}

impl Text {
    fn new(s: &str) -> Text {
        let mut t = Text {
            squashed: String::new(),
            starts: Vec::new(),
        };
        let mut inside = false;
        for c in fold(s).chars() {
            if c.is_alphanumeric() {
                if !inside {
                    t.starts.push(t.squashed.len());
                }
                t.squashed.push(c);
                inside = true;
            } else if c != '\'' && c != '\u{2019}' {
                inside = false;
            }
        }
        t
    }
    /// A word that is, or begins with, this one.
    fn has(&self, w: &str) -> bool {
        self.starts
            .iter()
            .any(|s| self.squashed[*s..].starts_with(w))
    }
    fn words(&self) -> impl Iterator<Item = &str> {
        self.starts.iter().enumerate().map(|(k, s)| {
            let end = self.starts.get(k + 1).copied();
            &self.squashed[*s..end.unwrap_or(self.squashed.len())]
        })
    }
}

struct Entry {
    card: Card,
    sort: String,
    name: String,
    abbreviation: String,
    /// Name with abbreviation, authors with year, and purpose: a match ranks in this order.
    texts: [Text; 3],
    facets: Vec<(Facet, String)>,
}

/// The library made ready for searching.
pub struct Index {
    entries: Vec<Entry>,
    words: HashSet<String>,
}

fn facets(m: &Measure) -> Vec<(Facet, String)> {
    let many = |f: Facet, v: &[String]| v.iter().map(|x| (f, x.clone())).collect::<Vec<_>>();
    let mut out = many(Facet::Group, &m.groups);
    if out.is_empty() {
        out.push((Facet::Group, NOT_TAGGED.into()));
    }
    out.extend(many(Facet::Population, &m.populations));
    out.extend(many(Facet::Language, &m.languages));
    out.extend(m.respondent.iter().map(|r| (Facet::Respondent, r.clone())));
    out.extend(m.chapter.iter().map(|c| (Facet::Chapter, c.clone())));
    out.push((Facet::Length, catalogue::length(m.item_count).into()));
    out.push((Facet::Collection, m.collection.clone()));
    let v = m.verification.as_deref().unwrap_or(NOT_VERIFIED);
    out.push((Facet::Verification, v.into()));
    out
}

/// The words typed. Words in quotation marks stay together.
fn typed(query: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (k, part) in query.split(['"', '\u{201c}', '\u{201d}']).enumerate() {
        if k % 2 == 1 {
            out.push(squash(part));
        } else {
            out.extend(part.split_whitespace().map(squash));
        }
    }
    out.retain(|w| !w.is_empty());
    out
}

impl Index {
    pub fn new(measures: &[Measure]) -> Index {
        let mut words = HashSet::new();
        let entries = measures
            .iter()
            .map(|m| {
                let abbreviation = m.abbreviation.clone().unwrap_or_default();
                let year = m.year.map(|y| y.to_string()).unwrap_or_default();
                let authors = m.authors.as_deref().unwrap_or("");
                let texts = [
                    Text::new(&format!("{} {abbreviation}", m.name)),
                    Text::new(&format!("{authors} {} {year}", m.reference_authors())),
                    Text::new(&m.purpose),
                ];
                for t in &texts {
                    words.extend(t.words().map(str::to_string));
                }
                Entry {
                    card: Card {
                        key: m.id.clone(),
                        name: m.name.clone(),
                        abbreviation: m.abbreviation.clone(),
                        groups: m.groups.clone(),
                        items: m.item_count,
                        year: m.year,
                        first_author: m.first_author(),
                        collection: m.collection.clone(),
                    },
                    sort: fold(&m.name),
                    name: squash(&m.name),
                    abbreviation: squash(&abbreviation),
                    texts,
                    facets: facets(m),
                }
            })
            .collect();
        Index { entries, words }
    }

    /// A word as typed and, when it ends like a plural, without the s. A word no measure has gives close spellings.
    fn forms(&self, w: &str) -> Vec<String> {
        let mut out = vec![w.to_string()];
        if w.len() > 4 && w.ends_with('s') && !w.ends_with("ss") {
            out.push(w[..w.len() - 1].to_string());
        }
        let known = |w: &String| {
            self.entries
                .iter()
                .any(|e| e.texts.iter().any(|t| t.has(w)))
        };
        let length = w.chars().count();
        if length >= 5 && !w.chars().any(|c| c.is_ascii_digit()) && !out.iter().any(known) {
            let limit = if length >= 8 { 2 } else { 1 };
            out.extend(
                self.words
                    .iter()
                    .filter(|x| edit_distance(w, x, limit) <= limit)
                    .cloned(),
            );
        }
        out
    }

    /// Every word typed must be in the measure. With nothing typed, every measure the filters pass, A to Z.
    pub fn search(&self, query: &str, filters: &Filters) -> Found {
        let words = typed(query);
        let whole = words.concat();
        let forms: Vec<Vec<String>> = (0..words.len())
            .map(|k| {
                let mut f = self.forms(&words[k]);
                // Two words may be written as one: "well being" finds "Wellbeing".
                if k > 0 {
                    f.push(format!("{}{}", words[k - 1], words[k]));
                }
                if let Some(next) = words.get(k + 1) {
                    f.push(format!("{}{next}", words[k]));
                }
                f
            })
            .collect();
        // Lower is better: the exact abbreviation, the exact name, a name that begins so, then where the words are.
        let rank = |e: &Entry| -> Option<usize> {
            if words.is_empty() || e.abbreviation == whole {
                return Some(0);
            }
            let mut worst = 0;
            for f in &forms {
                let place = e.texts.iter().position(|t| f.iter().any(|w| t.has(w)))?;
                worst = worst.max(place);
            }
            Some(match worst {
                0 if e.name == whole => 1,
                0 if e.name.starts_with(&whole) => 2,
                k => k + 3,
            })
        };
        let mut found = Found::default();
        let mut hits: Vec<(usize, &Entry)> = Vec::new();
        for e in &self.entries {
            let Some(r) = rank(e) else { continue };
            let refused: Vec<Facet> = filters
                .iter()
                .filter(|(f, chosen)| {
                    !chosen.is_empty()
                        && !e.facets.iter().any(|(x, v)| x == *f && chosen.contains(v))
                })
                .map(|(f, _)| *f)
                .collect();
            // A measure that only one facet refuses still counts for that facet's other values.
            if refused.len() <= 1 {
                for (f, v) in &e.facets {
                    if refused.is_empty() || refused[0] == *f {
                        let of = found.counts.entry(*f).or_default();
                        *of.entry(v.clone()).or_default() += 1;
                    }
                }
            }
            if refused.is_empty() {
                hits.push((r, e));
            }
        }
        hits.sort_by(|(ra, a), (rb, b)| ra.cmp(rb).then_with(|| a.sort.cmp(&b.sort)));
        found.hits = hits.into_iter().map(|(_, e)| e.card.clone()).collect();
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(id: &str, name: &str, short: &str, source: &str, purpose: &str, groups: &str) -> Measure {
        Measure {
            id: id.into(),
            name: name.into(),
            abbreviation: (!short.is_empty()).then(|| short.into()),
            collection: "Kites".into(),
            source: source.into(),
            year: catalogue::year_in(source),
            purpose: purpose.into(),
            groups: groups.split_whitespace().map(str::to_string).collect(),
            ..Measure::default()
        }
    }

    fn index() -> Index {
        let mut a = m(
            "a",
            "Report of Kite Apprehension",
            "RKA-24",
            "Müller, A. (1982). Kites.",
            "Fear of flying a kite.",
            "communication emotion-wellbeing",
        );
        a.item_count = Some(24);
        a.populations = vec!["adults".into(), "patients".into()];
        let mut b = m(
            "b",
            "Breeze Wellbeing Index",
            "BWI",
            "Example, B. (1999). Wind.",
            "Comfort in the wind, unlike the RKA 24.",
            "emotion-wellbeing",
        );
        b.item_count = Some(9);
        b.populations = vec!["children".into()];
        let c = m(
            "c",
            "Wind Scale",
            "",
            "Breeze, C. (2001). Gusts.",
            "Attitudes to kites.",
            "other",
        );
        let d = m(
            "d",
            "Anemometer Trust",
            "AT",
            "Dale, D. (2001). Cups.",
            "Trust in a breeze gauge.",
            "",
        );
        Index::new(&[a, b, c, d])
    }

    fn keys(query: &str, filters: &[(Facet, &[&str])]) -> Vec<String> {
        let f = filters
            .iter()
            .map(|(f, v)| (*f, v.iter().map(|x| x.to_string()).collect()))
            .collect();
        let found = index().search(query, &f);
        found.hits.into_iter().map(|h| h.key).collect()
    }

    #[test]
    fn capitals_accents_spaces_and_hyphens_are_ignored() {
        for q in ["RKA24", "rka-24", "RKA 24", "rka 24"] {
            assert_eq!(keys(q, &[])[0], "a", "{q}");
        }
        assert_eq!(keys("muller", &[]), ["a"]);
        assert_eq!(keys("Müller 1982", &[]), ["a"]);
        for q in ["well-being", "well being", "breeze well being index"] {
            assert_eq!(keys(q, &[]), ["b"], "{q}");
        }
    }

    #[test]
    fn names_come_before_authors_and_authors_before_purposes() {
        assert_eq!(keys("breeze", &[]), ["b", "c", "d"]);
        assert_eq!(keys("AT", &[])[0], "d", "the exact abbreviation is first");
    }

    #[test]
    fn results_follow_the_typing_and_forgive_slips() {
        assert_eq!(keys("appre", &[]), ["a"]);
        assert_eq!(keys("aprehension", &[]), ["a"]);
        assert_eq!(keys("kites", &[]), ["a", "c"]);
        assert!(keys("kite zebra", &[]).is_empty());
    }

    #[test]
    fn with_nothing_typed_a_group_is_listed_a_to_z() {
        assert_eq!(keys("", &[]), ["d", "b", "a", "c"]);
        let group = |g: &str| keys("", &[(Facet::Group, &[g])]);
        assert_eq!(group("emotion-wellbeing"), ["b", "a"]);
        assert_eq!(group("communication"), ["a"]);
        assert_eq!(group(NOT_TAGGED), ["d"]);
    }

    #[test]
    fn values_widen_within_a_filter_and_narrow_across_filters() {
        let two: &[&str] = &["children", "patients"];
        assert_eq!(keys("", &[(Facet::Population, two)]), ["b", "a"]);
        let narrower = [(Facet::Population, two), (Facet::Length, &["10-30"])];
        assert_eq!(keys("", &narrower), ["a"]);
        assert_eq!(keys("", &[(Facet::Length, &["not-recorded"])]), ["d", "c"]);
        assert!(keys("", &[(Facet::Verification, &["verified"])]).is_empty());
    }

    #[test]
    fn counts_respect_the_search_and_the_other_filters() {
        let f = Filters::from([
            (Facet::Group, vec!["communication".to_string()]),
            (Facet::Length, vec!["10-30".to_string(), "1-9".to_string()]),
        ]);
        let groups = &index().search("", &f).counts[&Facet::Group];
        assert_eq!(groups["emotion-wellbeing"], 2);
        assert_eq!(groups.get("other"), None);
        let searched = index().search("kite", &Filters::new()).counts;
        assert_eq!(searched[&Facet::Group]["other"], 1);
        assert_eq!(searched[&Facet::Group].get(NOT_TAGGED), None);
    }
}
