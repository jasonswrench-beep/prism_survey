//! The measure library's records and their groups and filter values (docs/MEASURE-GROUPS.md): each record describes a
//! published measure and says where its items are printed. It never holds the items. It is stored once and carries as
//! many of the groups as fit, kept apart from free tags. The search is in `measures.rs`.

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

pub const CATALOGUE_VERSION: u32 = 1;

/// An id kept in the records and the name shown for it, so a name can change without touching the records.
pub type Choice = (&'static str, &'static str);

pub const GROUPS: &[Choice] = &[
    ("mental-health", "Mental health and clinical symptoms"),
    ("substance-use", "Substance use and addictive behaviors"),
    ("personality", "Personality and individual differences"),
    ("emotion-wellbeing", "Emotion and well-being"),
    ("cognition-motivation", "Cognition, beliefs and motivation"),
    (
        "relationships-family",
        "Relationships, family and parenting",
    ),
    ("sexuality-gender", "Sexuality and gender"),
    (
        "health-physical",
        "Health, illness and physical functioning",
    ),
    (
        "social-attitudes-culture",
        "Social attitudes, prejudice and culture",
    ),
    ("politics-civic", "Politics and civic life"),
    ("religion-spirituality", "Religion and spirituality"),
    (COMMUNICATION, "Communication"),
    ("work-organizations", "Work and organizations"),
    ("education-learning", "Education and learning"),
    ("marketing-consumer", "Marketing and consumer behavior"),
    ("technology-media", "Technology and media"),
    ("business-entrepreneurship", "Business and entrepreneurship"),
    (OTHER, "Other"),
];
pub const COMMUNICATION: &str = "communication";
/// Used only when none of the other groups fits, and never with another.
pub const OTHER: &str = "other";
/// The list of measures with no group yet. It is not a group, and not the same as Other.
pub const NOT_TAGGED: &str = "not-yet-tagged";

pub const RESPONDENTS: &[Choice] = &[
    ("self", "Self-report"),
    ("other", "Other-report"),
    ("both", "Both"),
];
pub const POPULATIONS: &[Choice] = &[
    ("adults", "Adults"),
    ("older-adults", "Older adults"),
    ("adolescents", "Adolescents"),
    ("children", "Children"),
    ("college-students", "College students"),
    ("couples", "Couples"),
    ("parents-families", "Parents and families"),
    ("patients", "Patients"),
    ("employees", "Employees"),
    ("managers-firms", "Managers and firms"),
    ("consumers", "Consumers"),
    ("general", "General"),
];
pub const LENGTHS: &[Choice] = &[
    ("1-9", "1 to 9 items"),
    ("10-30", "10 to 30 items"),
    ("31+", "31 or more items"),
    ("not-recorded", "Not recorded"),
];
pub const VERIFICATION: &[Choice] = &[
    ("verified", "Verified"),
    (NOT_VERIFIED, "Not yet verified"),
    ("needs-checking", "Needs checking"),
];
pub const NOT_VERIFIED: &str = "not-verified";

pub fn length(items: Option<u32>) -> &'static str {
    match items.unwrap_or(0) {
        0 => "not-recorded",
        1..=9 => "1-9",
        10..=30 => "10-30",
        _ => "31+",
    }
}

/// Who answers, from a "Test Type" as written ("Parent-report questionnaire"). None when the words do not say.
pub fn who_answers(written: &str) -> Option<&'static str> {
    static ITSELF: OnceLock<Regex> = OnceLock::new();
    static OTHERS: OnceLock<Regex> = OnceLock::new();
    if let Some(c) = code(RESPONDENTS, written) {
        return Some(c);
    }
    // "Self-care" and "self-esteem" are topics, not who answers.
    let itself = ITSELF.get_or_init(|| {
        Regex::new(r"(?i)\bself[- ]?(report|rat(ed|ing)|administ|complet|assess|descri|evaluat)")
            .unwrap()
    });
    let others = OTHERS.get_or_init(|| {
        let who = "clinician|observer|parent|parental|teacher|guardian|caregiver|informant|peer|proxy|staff|nurse|supervisor|spouse|partner|other|hetero";
        Regex::new(&format!(r"(?i)\b({who})s?[- ](report|rat(ed|ing)|complet)")).unwrap()
    });
    match (itself.is_match(written), others.is_match(written)) {
        (true, true) => Some("both"),
        (true, false) => Some("self"),
        (false, true) => Some("other"),
        (false, false) => None,
    }
}

/// The verification value for a "Reference Status" as written. Corrected counts as verified.
pub fn verification(written: &str) -> Option<&'static str> {
    if let Some(c) = code(VERIFICATION, written) {
        return Some(c);
    }
    let w = crate::tags::key(written);
    let begins = |with: &[&str]| with.iter().any(|x| w.starts_with(x));
    if begins(&["verified", "corrected"]) {
        Some("verified")
    } else if begins(&["not ", "unverified", "pending"]) {
        Some(NOT_VERIFIED)
    } else if begins(&["need", "check"]) {
        Some("needs-checking")
    } else {
        None
    }
}

const LANGUAGES: &str = "Afrikaans Albanian Amharic Arabic Armenian Basque Bengali Bosnian Bulgarian Cantonese Catalan \
    Chinese Croatian Czech Danish Dutch English Estonian Farsi Filipino Finnish French Galician Georgian German Greek \
    Hebrew Hindi Hungarian Icelandic Indonesian Italian Japanese Kannada Korean Kurdish Latvian Lithuanian Malay \
    Malayalam Mandarin Marathi Nepali Norwegian Persian Polish Portuguese Punjabi Romanian Russian Serbian Sinhala \
    Slovak Slovenian Somali Spanish Swahili Swedish Tagalog Tamil Telugu Thai Turkish Ukrainian Urdu Vietnamese Xhosa \
    Yoruba Zulu";

/// The languages a text names ("English (Original), French-Canadian (Adaptation)" gives English and French).
pub fn languages(written: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for w in written.split(|c: char| !c.is_alphabetic()) {
        if LANGUAGES.split(' ').any(|x| x == w && !w.is_empty()) && !out.iter().any(|x| x == w) {
            out.push(w.to_string());
        }
    }
    out
}

/// The code for a choice written as its code or its name, in any capitals and spacing.
pub fn code(list: &[Choice], written: &str) -> Option<&'static str> {
    let w = crate::tags::key(written);
    list.iter()
        .find(|(c, n)| *c == w || crate::tags::key(n) == w)
        .map(|(c, _)| *c)
}

pub fn name(list: &[Choice], code: &str) -> Option<&'static str> {
    list.iter().find(|(c, _)| *c == code).map(|(_, n)| *n)
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Measure {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub abbreviation: Option<String>,
    /// The collection the record came from: the workbook's sheet, or the Comm Directory.
    pub collection: String,
    /// Group ids. Empty until the measure is tagged.
    pub groups: Vec<String>,
    /// Which form of the measure the record describes ("Original 10-item form").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Empty when it is not known or not fixed (a branching form).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_count: Option<u32>,
    /// What is counted when it is not plain items: "scored items", "descriptors", "situations".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count_unit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_format: Option<String>,
    pub purpose: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authors: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year: Option<u16>,
    pub source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub doi: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub article_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items_url: Option<String>,
    /// Where the items are printed, in words: "Smith (2001), Appendix, page 12".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items_location: Option<String>,
    /// Ids of repeats merged into this record. They are never given to another measure.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub merged_ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reliability: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub respondent: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub populations: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub languages: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verification: Option<String>,
    /// The words a value was read from, kept as they were written.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// The Comm Directory's chapter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chapter: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalogue {
    pub catalogue_version: u32,
    #[serde(default)]
    pub rights: String,
    pub entries: Vec<Measure>,
}

/// Something wrong with a record, or worth a look.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Problem {
    /// The record's id, or its row when it has none.
    pub record: String,
    pub message: String,
    /// Stops the catalogue from being written.
    pub stops: bool,
}

impl Problem {
    pub fn stop(record: &str, message: impl Into<String>) -> Problem {
        Problem {
            record: record.into(),
            message: message.into(),
            stops: true,
        }
    }
    pub fn look(record: &str, message: impl Into<String>) -> Problem {
        Problem {
            stops: false,
            ..Problem::stop(record, message)
        }
    }
}

/// What is wrong with a set of groups: one that is not in the list, or Other with another.
pub fn check_groups(groups: &[String]) -> Option<String> {
    if let Some(g) = groups.iter().find(|g| name(GROUPS, g).is_none()) {
        return Some(format!("\"{g}\" is not a group."));
    }
    (groups.len() > 1 && groups.iter().any(|g| g == OTHER)).then(|| {
        "Other is combined with another group. It is used only when no other group fits.".into()
    })
}

/// Checks the tagging rules, the ids and the fields every record needs. A record may have no group yet.
pub fn check(entries: &[Measure]) -> Vec<Problem> {
    let mut out = Vec::new();
    let mut ids: HashSet<&str> = HashSet::new();
    for m in entries {
        if !ids.insert(&m.id) {
            out.push(Problem::stop(&m.id, "The id is used twice."));
        }
    }
    let mut merged: HashSet<&str> = HashSet::new();
    let mut same: HashMap<(String, String), &str> = HashMap::new();
    for m in entries {
        for id in &m.merged_ids {
            if ids.contains(id.as_str()) || !merged.insert(id) {
                out.push(Problem::stop(
                    &m.id,
                    format!("The merged id {id} also belongs to another record."),
                ));
            }
        }
        for (what, value) in [
            ("name", &m.name),
            ("purpose", &m.purpose),
            ("source", &m.source),
        ] {
            if value.trim().is_empty() {
                out.push(Problem::stop(&m.id, format!("There is no {what}.")));
            }
        }
        if let Some(wrong) = check_groups(&m.groups) {
            out.push(Problem::stop(&m.id, wrong));
        }
        if m.year.is_some_and(|y| !m.source.contains(&y.to_string())) {
            out.push(Problem::look(&m.id, "The year is not in its reference."));
        }
        // The same name from the same source in the same form is one measure.
        let key = (
            format!(
                "{} / {}",
                crate::tags::key(&m.name),
                crate::tags::key(m.version.as_deref().unwrap_or(""))
            ),
            crate::tags::key(&m.source),
        );
        if let Some(first) = same.insert(key, &m.id) {
            out.push(Problem::stop(
                &m.id,
                format!("It repeats {first}: the same name, form and source."),
            ));
        }
    }
    out
}

/// The DOI in a link such as "https://doi.org/10.1000/abc".
pub fn doi_in(url: &str) -> Option<String> {
    let at = url.to_ascii_lowercase().find("doi.org/10.")?;
    let doi = url[at + 8..].split(['?', '#', ' ']).next()?;
    Some(doi.trim_end_matches(['.', ',', ';']).to_string()).filter(|d| d.contains('/'))
}

/// The DOI in a reference, written as a link ("https://doi.org/10.1037/a0012345"), after "doi:", or bare.
pub fn doi_in_reference(reference: &str) -> Option<String> {
    static DOI: OnceLock<Regex> = OnceLock::new();
    let re = DOI.get_or_init(|| Regex::new(r"(?i)\b(10\.\d{4,9}/\S+)").unwrap());
    doi_in(reference).or_else(|| {
        let doi = re.captures(reference)?[1]
            .trim_end_matches(['.', ',', ';'])
            .to_string();
        Some(doi)
    })
}

/// The link to the article that a DOI names.
pub fn doi_link(doi: &str) -> String {
    format!("https://doi.org/{doi}")
}

/// The year in an APA reference: "(1998)", "(1998a)", "(1998, May)".
pub fn year_in(reference: &str) -> Option<u16> {
    static YEAR: OnceLock<Regex> = OnceLock::new();
    let re = YEAR.get_or_init(|| Regex::new(r"\(((?:18|19|20)\d\d)[a-z]?[),]").unwrap());
    re.captures(reference)?[1].parse().ok()
}

impl Measure {
    /// The names before the year in the reference.
    pub fn reference_authors(&self) -> &str {
        self.source.split(" (").next().unwrap_or("").trim()
    }

    /// The first author's family name, or the organization.
    pub fn first_author(&self) -> Option<String> {
        let first = self.reference_authors().split(',').next()?;
        let first = first.trim().trim_end_matches('.');
        (!first.is_empty() && first.len() < 80).then(|| first.to_string())
    }
}

/// Puts the collections together. A measure the Comm Directory also has is kept once, as the directory's record, and
/// that record gains the other's groups and filter values.
pub fn join(directory: Vec<Measure>, catalogue: Vec<Measure>) -> Vec<Measure> {
    let mut out = directory;
    let mut at: HashMap<String, Vec<usize>> = HashMap::new();
    for (k, m) in out.iter().enumerate() {
        let name = crate::measures::squash(&m.name);
        at.entry(name).or_default().push(k);
    }
    for m in catalogue {
        let named = at.get(&crate::measures::squash(&m.name));
        let same = named.into_iter().flatten().copied().find(|k| {
            let d = &out[*k];
            match (&d.doi, &m.doi) {
                (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
                _ => d.year.is_some() && d.year == m.year && d.first_author() == m.first_author(),
            }
        });
        let Some(k) = same else {
            out.push(m);
            continue;
        };
        let d = &mut out[k];
        for g in m.groups.into_iter().filter(|g| g != OTHER) {
            if !d.groups.contains(&g) {
                d.groups.push(g);
            }
        }
        if d.populations.is_empty() {
            d.populations = m.populations;
        }
        if d.languages.is_empty() {
            d.languages = m.languages;
        }
        d.respondent = d.respondent.take().or(m.respondent);
        d.item_count = d.item_count.or(m.item_count);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn measure(id: &str, groups: &[&str]) -> Measure {
        Measure {
            id: id.into(),
            name: format!("Kite Scale {id}"),
            groups: groups.iter().map(|g| g.to_string()).collect(),
            purpose: "Measures feelings about kites.".into(),
            source: "Example, A. (2024). Kites. Journal B, 2, 2.".into(),
            year: Some(2024),
            ..Measure::default()
        }
    }

    fn stops(entries: &[Measure]) -> Vec<String> {
        check(entries)
            .into_iter()
            .filter(|p| p.stops)
            .map(|p| format!("{}: {}", p.record, p.message))
            .collect()
    }

    #[test]
    fn there_are_eighteen_groups_and_names_are_read_as_codes() {
        assert_eq!(GROUPS.len(), 18);
        assert_eq!(
            code(GROUPS, " emotion and  Well-Being"),
            Some("emotion-wellbeing")
        );
        assert_eq!(code(GROUPS, "politics-civic"), Some("politics-civic"));
        assert_eq!(code(GROUPS, "Kites"), None);
    }

    #[test]
    fn a_measure_takes_every_group_that_fits_but_other_stands_alone() {
        assert!(stops(&[
            measure("1", &["emotion-wellbeing", "work-organizations"]),
            measure("2", &["other"])
        ])
        .is_empty());
        let bad = stops(&[measure("1", &["other", "work-organizations"])]);
        assert!(
            bad.len() == 1 && bad[0].contains("Other is combined"),
            "{bad:?}"
        );
        assert_eq!(stops(&[measure("1", &["kites"])]).len(), 1);
    }

    #[test]
    fn a_measure_may_wait_for_its_groups() {
        assert!(check(&[measure("1", &[])]).is_empty());
    }

    #[test]
    fn who_answers_is_read_from_the_test_type() {
        for (written, want) in [
            ("Self-Report", Some("self")),
            ("Original self-rating scale.", Some("self")),
            (
                "Parent-report questionnaire (Observer-rated)",
                Some("other"),
            ),
            ("Self-report (Child) and Parent-report form", Some("both")),
            ("Both", Some("both")),
            ("Self-Care Scale", None),
            ("Original Inventory/Questionnaire", None),
        ] {
            assert_eq!(who_answers(written), want, "{written}");
        }
    }

    #[test]
    fn reference_status_and_language_are_read() {
        assert_eq!(verification("Corrected 2026-12-01"), Some("verified"));
        assert_eq!(verification("Not verified"), Some("not-verified"));
        assert_eq!(verification("Needs checking"), Some("needs-checking"));
        assert_eq!(verification("Blue"), None);
        assert_eq!(
            languages("English (Original), French-Canadian (Adaptation). Other English forms."),
            ["English", "French"]
        );
    }

    #[test]
    fn lengths_are_in_three_bands() {
        let bands = [Some(1), Some(9), Some(10), Some(30), Some(31), None].map(length);
        assert_eq!(
            bands,
            ["1-9", "1-9", "10-30", "10-30", "31+", "not-recorded"]
        );
    }

    #[test]
    fn the_directorys_record_is_kept_and_gains_the_groups() {
        let mut d = measure("1", &["communication"]);
        d.id = "dir:kite".into();
        let mut other = measure("1", &["emotion-wellbeing"]);
        other.item_count = Some(8);
        let mut later = measure("1", &["work-organizations"]);
        later.source = later.source.replace("2024", "1999");
        later.year = Some(1999);
        let all = join(vec![d], vec![other, later]);
        assert_eq!(all.len(), 2, "another year is another measure");
        assert_eq!(all[0].id, "dir:kite");
        assert_eq!(all[0].groups, ["communication", "emotion-wellbeing"]);
        assert_eq!(all[0].item_count, Some(8));
    }

    #[test]
    fn repeated_and_reused_ids_stop() {
        assert_eq!(
            stops(&[
                measure("1", &["work-organizations"]),
                measure("1", &["work-organizations"])
            ])
            .len(),
            2,
            "the id, and the same measure again"
        );
        let mut a = measure("1", &["work-organizations"]);
        a.merged_ids = vec!["2".into()];
        assert_eq!(stops(&[a, measure("2", &["work-organizations"])]).len(), 1);
    }

    #[test]
    fn two_forms_of_one_measure_are_two_records() {
        let mut a = measure("1", &["work-organizations"]);
        let mut b = measure("2", &["work-organizations"]);
        b.name = a.name.clone();
        assert_eq!(stops(&[a.clone(), b.clone()]).len(), 1);
        a.version = Some("Full form".into());
        b.version = Some("Short form".into());
        assert!(stops(&[a, b]).is_empty());
    }

    #[test]
    fn dois_are_read_from_links() {
        assert_eq!(
            doi_in("https://doi.org/10.1000/abc.1").as_deref(),
            Some("10.1000/abc.1")
        );
        assert_eq!(doi_in("https://example.org/10.1000/abc"), None);
    }

    #[test]
    fn a_reference_gives_its_doi_however_it_is_written() {
        let r = |text: &str| doi_in_reference(text);
        let apa = "Kite, A. (2024). Joy. Journal, 3(2), 1-9.";
        assert_eq!(
            r(&format!("{apa} https://doi.org/10.1000/kite.2")).as_deref(),
            Some("10.1000/kite.2")
        );
        assert_eq!(
            r(&format!("{apa} doi:10.1000/kite.")).as_deref(),
            Some("10.1000/kite")
        );
        assert_eq!(
            r(&format!("{apa} 10.1000/(SICI)1-2")).as_deref(),
            Some("10.1000/(SICI)1-2")
        );
        assert_eq!(r(apa), None, "page numbers and volumes are not a DOI");
        assert_eq!(doi_link("10.1000/kite"), "https://doi.org/10.1000/kite");
    }
}
