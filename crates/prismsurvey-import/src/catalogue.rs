//! Reads a workbook of measures (.xlsx, each sheet a collection) or one UTF-8 .csv into the measure library's records
//! (docs/MEASURE-GROUPS.md). The first row of a sheet names its columns. Groups and populations must be in their lists.
//! Who answers, language and verification are read from free wording; words that do not say are listed, never guessed.

use prismsurvey_core::catalogue::{
    self, code, Choice, Measure, Problem, GROUPS, POPULATIONS, RESPONDENTS,
};
use std::collections::{BTreeMap, HashMap};
use std::io::Read;
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum TableError {
    #[error("could not read the file: {0}")]
    Io(#[from] std::io::Error),
    #[error("the workbook could not be opened: {0}")]
    Workbook(String),
    #[error("the file is not UTF-8 text; save it as \"CSV UTF-8\"")]
    NotUtf8,
    #[error("a table of measures is an .xlsx or .csv file, not .{0}")]
    Unsupported(String),
    #[error("no sheet has all the columns a measure needs; the first has no \"{0}\" column")]
    NoColumn(&'static str),
}

/// The records read, what was wrong, and what was not used.
#[derive(Debug, Default)]
pub struct Table {
    pub measures: Vec<Measure>,
    pub problems: Vec<Problem>,
    pub unused_columns: Vec<String>,
    /// Sheets without a measure's columns.
    pub unused_sheets: Vec<String>,
    /// Wording that gave no value, as (column, wording), and how many records have it.
    pub not_read: BTreeMap<(&'static str, String), usize>,
}

/// A sheet's name and its rows.
pub type Sheet = (String, Vec<Vec<String>>);

/// Reads a table. A .csv has no sheets, so it needs the name of its collection.
pub fn read_path(path: &Path, collection: &str) -> Result<Table, TableError> {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let sheets = match ext.as_str() {
        "xlsx" => xlsx_sheets(&std::fs::read(path)?)?,
        "csv" => {
            let text = String::from_utf8(std::fs::read(path)?).map_err(|_| TableError::NotUtf8)?;
            vec![(collection.to_string(), csv_rows(&text))]
        }
        _ => return Err(TableError::Unsupported(ext)),
    };
    read_sheets(&sheets)
}

pub fn read_sheets(sheets: &[Sheet]) -> Result<Table, TableError> {
    let mut out = Table::default();
    let mut missing = None;
    for (name, rows) in sheets {
        if let Err(column) = read_rows(name, rows, &mut out) {
            missing = missing.or(Some(column));
            out.unused_sheets.push(name.clone());
        }
    }
    match missing {
        Some(column) if out.unused_sheets.len() == sheets.len() => {
            Err(TableError::NoColumn(column))
        }
        _ => Ok(out),
    }
}

/// Each field's column names, as the measures workbook and its audited copy write them.
const COLUMNS: &[(&str, &[&str])] = &[
    ("id", &["measure id", "id"]),
    ("name", &["measure name", "name", "measure"]),
    ("abbreviation", &["abbreviation"]),
    ("groups", &["groups", "group"]),
    ("version", &["version"]),
    ("item_count", &["item count", "number of items"]),
    ("count_unit", &["count unit"]),
    ("response_format", &["response format", "format"]),
    ("purpose", &["what it measures", "purpose"]),
    ("authors", &["source authors or organization", "authors"]),
    ("year", &["source year", "test year", "year"]),
    (
        "source",
        &["source citation", "source (apa 7) reference", "source"],
    ),
    ("doi", &["doi"]),
    ("article_url", &["article or manual url", "article url"]),
    ("items_url", &["item source url"]),
    ("items_location", &["where to find the items"]),
    ("merged_ids", &["also indexed as"]),
    ("sample", &["sample or respondents", "original sample"]),
    ("reliability", &["reliability evidence", "reliability"]),
    ("validity", &["validity evidence", "validity"]),
    ("respondent", &["who answers", "test type"]),
    ("populations", &["population", "populations"]),
    ("languages", &["language", "languages"]),
    (
        "verification",
        &["verification", "verification status", "reference status"],
    ),
];

/// Adds a sheet's measures to the table, or names the column it lacks.
fn read_rows(collection: &str, rows: &[Vec<String>], out: &mut Table) -> Result<(), &'static str> {
    let empty = Vec::new();
    let header = rows.first().unwrap_or(&empty);
    let mut at: HashMap<&str, usize> = HashMap::new();
    let mut unused = Vec::new();
    for (k, h) in header.iter().enumerate() {
        let key = prismsurvey_core::tags::key(h);
        let field = COLUMNS.iter().find(|(_, n)| n.contains(&key.as_str()));
        match field {
            Some((field, _)) if !at.contains_key(field) => {
                at.insert(field, k);
            }
            _ if key.is_empty() => {}
            _ => unused.push(h.trim().to_string()),
        }
    }
    for (field, label) in [
        ("id", "Measure ID"),
        ("name", "Measure name"),
        ("purpose", "What it measures"),
        ("source", "Source citation"),
    ] {
        if !at.contains_key(field) {
            return Err(label);
        }
    }
    for u in unused {
        if !out.unused_columns.contains(&u) {
            out.unused_columns.push(u);
        }
    }
    for (r, row) in rows.iter().enumerate().skip(1) {
        if row.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        let get = |field: &str| -> Option<String> {
            let v = row.get(*at.get(field)?)?.trim();
            (!v.is_empty()).then(|| v.to_string())
        };
        // Lists are split at semicolons, since group names hold commas.
        let list = |field: &str| -> Vec<String> {
            let mut v: Vec<String> = Vec::new();
            for part in get(field).unwrap_or_default().split(';') {
                let part = part.trim().to_string();
                if !part.is_empty() && !v.contains(&part) {
                    v.push(part);
                }
            }
            v
        };
        let id = get("id").unwrap_or_default();
        let record = if id.is_empty() {
            let row = format!("{collection}, row {}", r + 1);
            out.problems.push(Problem::stop(&row, "There is no id."));
            row
        } else {
            id.clone()
        };
        let problems = &mut out.problems;
        let mut codes = |choices: &[Choice], field: &str, what: &str| -> Vec<String> {
            let mut v: Vec<String> = Vec::new();
            for w in list(field) {
                match code(choices, &w) {
                    Some(c) if v.iter().any(|x| x == c) => {}
                    Some(c) => v.push(c.to_string()),
                    None => problems.push(Problem::stop(
                        &record,
                        format!("\"{w}\" is not in the list for {what}."),
                    )),
                }
            }
            v
        };
        let groups = codes(GROUPS, "groups", "Groups");
        let populations = codes(POPULATIONS, "populations", "Population");
        for field in ["article_url", "items_url"] {
            if let Some(u) = get(field) {
                if !(u.starts_with("https://") || u.starts_with("http://")) {
                    let message = format!("\"{u}\" is not a web address.");
                    out.problems.push(Problem::stop(&record, message));
                }
            }
        }
        // Free wording: the value when the words say it, and the words kept beside it unless they are the value.
        let mut notes = Vec::new();
        let mut not_read = |column: &'static str, written: &str| {
            *out.not_read
                .entry((column, written.to_string()))
                .or_default() += 1;
        };
        let respondent = get("respondent").and_then(|w| {
            let c = catalogue::who_answers(&w);
            if code(RESPONDENTS, &w).is_none() {
                notes.push(format!("Test type: {w}"));
            }
            if c.is_none() {
                not_read("Who answers", &w);
            }
            c.map(str::to_string)
        });
        let languages = get("languages").map_or(Vec::new(), |w| {
            let v = catalogue::languages(&w);
            if v.join("; ") != w {
                notes.push(format!("Language: {w}"));
            }
            if v.is_empty() {
                not_read("Language", &w);
            }
            v
        });
        let verification = get("verification").and_then(|w| {
            let c = catalogue::verification(&w);
            if c.is_none() {
                notes.push(format!("Reference status: {w}"));
                not_read("Verification", &w);
            }
            c.map(str::to_string)
        });
        let mut number = |field: &str, what: &'static str| -> Option<u32> {
            let v = get(field)?;
            // A workbook can keep 12 as "12.0". "13, 25" does not say which is the measure's length.
            let n = v.strip_suffix(".0").unwrap_or(&v).parse().ok();
            if n.is_none() {
                notes.push(format!("{what}: {v}"));
                not_read(what, &v);
            }
            n
        };
        let item_count = number("item_count", "Number of items").filter(|n| *n > 0);
        let source = get("source").unwrap_or_default();
        let year = number("year", "Year")
            .and_then(|y| u16::try_from(y).ok())
            .or_else(|| catalogue::year_in(&source));
        let doi = get("doi")
            .map(|d| catalogue::doi_in(&d).unwrap_or(d))
            .or_else(|| catalogue::doi_in(&get("article_url")?))
            .or_else(|| catalogue::doi_in_reference(&source));
        out.measures.push(Measure {
            id,
            name: get("name").unwrap_or_default(),
            abbreviation: get("abbreviation"),
            collection: collection.to_string(),
            groups,
            version: get("version"),
            item_count,
            count_unit: get("count_unit").filter(|u| u != "items"),
            response_format: get("response_format"),
            purpose: get("purpose").unwrap_or_default(),
            authors: get("authors"),
            year,
            source,
            doi: doi.clone(),
            // With no link of its own, the DOI is the link to the article (decision 96: a link straight to the measure).
            article_url: get("article_url").or_else(|| doi.as_deref().map(catalogue::doi_link)),
            items_url: get("items_url"),
            items_location: get("items_location"),
            merged_ids: list("merged_ids"),
            sample: get("sample"),
            reliability: get("reliability"),
            validity: get("validity"),
            respondent,
            populations,
            languages,
            verification,
            notes,
            chapter: None,
        });
    }
    Ok(())
}

/// Rows of a CSV file: commas, quoted fields, doubled quotes, and line breaks inside quotes.
pub fn csv_rows(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.trim_start_matches('\u{feff}').chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                field.push('"');
            }
            '"' if quoted => quoted = false,
            '"' if field.is_empty() => quoted = true,
            ',' if !quoted => row.push(std::mem::take(&mut field)),
            '\r' if !quoted && chars.peek() == Some(&'\n') => {}
            '\n' if !quoted => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            c => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

/// The most one part of a workbook may unpack to, as for a .docx (a crafted file can unpack to more than the memory).
const MAX_PART: u64 = 200 * 1024 * 1024;
/// The most columns and rows a workbook can have.
const MAX_COLUMNS: usize = 16_384;
const MAX_ROWS: usize = 1_048_576;

type Zip<'a> = zip::ZipArchive<std::io::Cursor<&'a [u8]>>;

fn part(zip: &mut Zip, name: &str) -> Result<Option<String>, TableError> {
    let bad = |e: String| TableError::Workbook(e);
    let entry = match zip.by_name(name) {
        Ok(e) => e,
        Err(zip::result::ZipError::FileNotFound) => return Ok(None),
        Err(e) => return Err(bad(e.to_string())),
    };
    let mut raw = Vec::new();
    entry
        .take(MAX_PART + 1)
        .read_to_end(&mut raw)
        .map_err(|e| bad(e.to_string()))?;
    if raw.len() as u64 > MAX_PART {
        return Err(bad("it unpacks to more than 200 MB".into()));
    }
    String::from_utf8(raw)
        .map(Some)
        .map_err(|e| bad(e.to_string()))
}

/// An attribute's text with its entities resolved ("Work &amp; teams" is a sheet's name).
fn plain(s: &str) -> String {
    quick_xml::escape::unescape(s).map_or_else(|_| s.to_string(), |t| t.into_owned())
}

/// One step through a workbook part: an element opening or closing, or text with its entities resolved.
enum Step {
    Open(String, HashMap<String, String>),
    Close(String),
    Text(String),
}

fn steps(xml: &str, mut each: impl FnMut(Step)) -> Result<(), TableError> {
    use quick_xml::events::Event;
    let bad = |e: String| TableError::Workbook(e);
    let mut reader = quick_xml::Reader::from_str(xml);
    loop {
        let event = reader.read_event().map_err(|e| bad(e.to_string()))?;
        match &event {
            Event::Start(e) | Event::Empty(e) => {
                let name = String::from_utf8_lossy(e.local_name().as_ref()).into_owned();
                let attributes = e
                    .attributes()
                    .flatten()
                    .map(|a| {
                        (
                            String::from_utf8_lossy(a.key.local_name().as_ref()).into_owned(),
                            plain(&String::from_utf8_lossy(&a.value)),
                        )
                    })
                    .collect();
                each(Step::Open(name.clone(), attributes));
                if matches!(event, Event::Empty(_)) {
                    each(Step::Close(name));
                }
            }
            Event::End(e) => each(Step::Close(
                String::from_utf8_lossy(e.local_name().as_ref()).into_owned(),
            )),
            Event::Text(t) => each(Step::Text(
                t.decode().map_err(|e| bad(e.to_string()))?.into(),
            )),
            Event::GeneralRef(r) => {
                let s = match r.resolve_char_ref() {
                    Ok(Some(c)) => c.to_string(),
                    _ => match r.decode().map_err(|e| bad(e.to_string()))?.as_ref() {
                        "amp" => "&".into(),
                        "lt" => "<".into(),
                        "gt" => ">".into(),
                        "quot" => "\"".into(),
                        "apos" => "'".into(),
                        _ => String::new(),
                    },
                };
                each(Step::Text(s));
            }
            Event::Eof => return Ok(()),
            _ => {}
        }
    }
}

/// A workbook's sheets, as text. A row's place in the list is its place in the sheet.
pub fn xlsx_sheets(bytes: &[u8]) -> Result<Vec<Sheet>, TableError> {
    let bad = |e: &str| TableError::Workbook(e.to_string());
    let mut zip =
        zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| bad(&e.to_string()))?;
    let mut named: Vec<(String, String)> = Vec::new();
    let book = part(&mut zip, "xl/workbook.xml")?.ok_or_else(|| bad("it has no sheets"))?;
    steps(&book, |s| {
        if let Step::Open(n, mut a) = s {
            if n == "sheet" {
                // Both `sheetId` and `r:id`; the second, without its prefix, is "id".
                let id = a.remove("id").unwrap_or_default();
                named.push((a.remove("name").unwrap_or_default(), id));
            }
        }
    })?;
    let mut files: HashMap<String, String> = HashMap::new();
    let relations = part(&mut zip, "xl/_rels/workbook.xml.rels")?.unwrap_or_default();
    steps(&relations, |s| {
        if let Step::Open(_, mut a) = s {
            if let (Some(id), Some(target)) = (a.remove("Id"), a.remove("Target")) {
                let file = match target.strip_prefix('/') {
                    Some(whole) => whole.to_string(),
                    None => format!("xl/{target}"),
                };
                files.insert(id, file);
            }
        }
    })?;
    // Text shared between cells. A phonetic guide (rPh) is not part of the text.
    let mut shared: Vec<String> = Vec::new();
    let (mut in_text, mut in_guide) = (false, false);
    let strings = part(&mut zip, "xl/sharedStrings.xml")?.unwrap_or_default();
    steps(&strings, |s| match s {
        Step::Open(n, _) if n == "si" => shared.push(String::new()),
        Step::Open(n, _) if n == "rPh" => in_guide = true,
        Step::Close(n) if n == "rPh" => in_guide = false,
        Step::Open(n, _) if n == "t" => in_text = true,
        Step::Close(n) if n == "t" => in_text = false,
        Step::Text(t) if in_text && !in_guide => {
            if let Some(last) = shared.last_mut() {
                last.push_str(&t);
            }
        }
        _ => {}
    })?;
    let mut out = Vec::new();
    for (name, id) in named {
        // A chart sheet has no rows.
        let Some(file) = files.get(&id).filter(|f| f.contains("worksheets/")) else {
            continue;
        };
        let xml = part(&mut zip, file)?.ok_or_else(|| bad("a sheet is missing"))?;
        out.push((name, sheet_rows(&xml, &shared)?));
    }
    Ok(out)
}

fn sheet_rows(xml: &str, shared: &[String]) -> Result<Vec<Vec<String>>, TableError> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let (mut column, mut kind, mut value, mut in_value) =
        (0usize, String::new(), String::new(), false);
    steps(xml, |s| match s {
        Step::Open(n, a) if n == "row" => {
            // A sheet leaves out empty rows; they are put back so that a row's number is the one the person sees.
            let number = a.get("r").and_then(|r| r.parse::<usize>().ok());
            while number.is_some_and(|r| r <= MAX_ROWS && rows.len() + 1 < r) {
                rows.push(Vec::new());
            }
            rows.push(Vec::new());
            column = 0;
        }
        Step::Open(n, a) if n == "c" => {
            if let Some(r) = a.get("r") {
                column = column_of(r);
            }
            kind = a.get("t").cloned().unwrap_or_default();
            value.clear();
        }
        // A cell's formula (f) is not its value.
        Step::Open(n, _) if n == "v" || n == "t" => in_value = true,
        Step::Close(n) if n == "v" || n == "t" => in_value = false,
        Step::Text(t) if in_value => value.push_str(&t),
        Step::Close(n) if n == "c" => {
            let text = if kind == "s" {
                value
                    .trim()
                    .parse::<usize>()
                    .ok()
                    .and_then(|k| shared.get(k).cloned())
                    .unwrap_or_default()
            } else {
                value.clone()
            };
            if let Some(row) = rows
                .last_mut()
                .filter(|_| column < MAX_COLUMNS && !text.is_empty())
            {
                if row.len() <= column {
                    row.resize(column + 1, String::new());
                }
                row[column] = text;
            }
            column += 1;
        }
        _ => {}
    })?;
    Ok(rows)
}

/// 0 for "A7", 26 for "AA7".
fn column_of(cell: &str) -> usize {
    cell.bytes()
        .take_while(u8::is_ascii_alphabetic)
        .fold(0usize, |n, b| {
            n.saturating_mul(26)
                .saturating_add((b.to_ascii_uppercase() - b'A') as usize + 1)
        })
        .saturating_sub(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    const HEAD: &str = "Measure ID,Measure name,Groups,Item count,Count unit,What it measures,Source citation,Source year,Article or manual URL,Also indexed as,Source group,Test Type,Language,Reference Status";

    fn table(rows: &str) -> Table {
        read_sheets(&[("Kites".into(), csv_rows(&format!("{HEAD}\n{rows}")))]).unwrap()
    }

    #[test]
    fn a_csv_row_becomes_a_record() {
        let t = table("K-1,\"Kite \"\"Joy\"\" Scale\",\"Emotion and well-being; relationships-family;emotion-wellbeing\",12.0,items,Measures joy.,\"Example, A. (2024). Kites.\",2024,https://doi.org/10.1000/kite,7; 8,Old,Self-report scale,English (Original),Corrected\r\n\r\n");
        assert!(t.problems.is_empty(), "{:?}", t.problems);
        assert_eq!(t.unused_columns, ["Source group"]);
        let m = &t.measures[0];
        assert_eq!(t.measures.len(), 1);
        assert_eq!(m.name, "Kite \"Joy\" Scale");
        assert_eq!(m.groups, ["emotion-wellbeing", "relationships-family"]);
        assert_eq!(m.collection, "Kites");
        assert_eq!(m.respondent.as_deref(), Some("self"));
        assert_eq!(m.languages, ["English"]);
        assert_eq!(m.verification.as_deref(), Some("verified"));
        assert_eq!(
            m.notes,
            [
                "Test type: Self-report scale",
                "Language: English (Original)"
            ]
        );
        assert_eq!((m.item_count, m.year), (Some(12), Some(2024)));
        assert_eq!(m.count_unit, None);
        assert_eq!(m.doi.as_deref(), Some("10.1000/kite"));
        assert_eq!(m.merged_ids, ["7", "8"]);
    }

    #[test]
    fn a_doi_in_the_reference_is_the_link_to_the_article() {
        let t = table("K-1,Kite Scale,,,,Measures joy.,\"Example, A. (2024). Kites. https://doi.org/10.1000/kite\",2024,,,,,,\nK-2,Kite Two,,,,Measures joy.,\"Example, A. (2024). Kites. https://doi.org/10.1000/two\",2024,https://example.org/kite,,,,,\nK-3,Kite Three,,,,Measures joy.,\"Example, A. (2024). Kites.\",2024,,,,,,");
        let link = |i: usize| t.measures[i].article_url.as_deref();
        assert_eq!(link(0), Some("https://doi.org/10.1000/kite"));
        assert_eq!(t.measures[0].doi.as_deref(), Some("10.1000/kite"));
        assert_eq!(
            link(1),
            Some("https://example.org/kite"),
            "a link of its own comes first"
        );
        assert_eq!(link(2), None);
    }

    #[test]
    fn what_cannot_be_read_is_reported_and_never_guessed() {
        let t = table("K-1,Kite Scale,Kites,\"13, 25\",items,Measures joy.,\"Example, A. (2024). Kites.\",,example.org,,,Original\n,Kite Two,work-organizations,,variable,Measures joy.,Source,2024,,,");
        let said: Vec<String> = t
            .problems
            .iter()
            .map(|p| format!("{}: {}", p.record, p.message))
            .collect();
        assert_eq!(
            said,
            [
                "K-1: \"Kites\" is not in the list for Groups.",
                "K-1: \"example.org\" is not a web address.",
                "Kites, row 3: There is no id.",
            ]
        );
        let not_read: Vec<_> = t.not_read.keys().map(|(c, w)| (*c, w.as_str())).collect();
        assert_eq!(
            not_read,
            [("Number of items", "13, 25"), ("Who answers", "Original")]
        );
        let m = &t.measures[0];
        assert_eq!((m.item_count, m.year), (None, Some(2024)));
        assert_eq!(m.notes, ["Test type: Original", "Number of items: 13, 25"]);
        assert_eq!(t.measures[1].count_unit.as_deref(), Some("variable"));
    }

    #[test]
    fn a_missing_column_is_named() {
        let notes = || {
            (
                "Notes".to_string(),
                csv_rows("Measure ID,Measure name\n1,Kite"),
            )
        };
        let e = read_sheets(&[notes()]).unwrap_err();
        assert!(e.to_string().contains("What it measures"), "{e}");
        let kites = ("Kites".to_string(), csv_rows(HEAD));
        let t = read_sheets(&[notes(), kites]).unwrap();
        assert_eq!(
            t.unused_sheets,
            ["Notes"],
            "a sheet of notes is passed over"
        );
    }

    #[test]
    fn every_sheet_of_a_workbook_is_read() {
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, text) in [
            (
                "xl/workbook.xml",
                r#"<workbook xmlns:r="r"><sheets><sheet name="Kites &amp; wind" sheetId="4" r:id="rId9"/><sheet name="Notes" sheetId="5" r:id="rId2"/></sheets></workbook>"#,
            ),
            (
                "xl/_rels/workbook.xml.rels",
                r#"<Relationships><Relationship Id="rId2" Target="worksheets/sheet2.xml"/><Relationship Id="rId9" Target="/xl/worksheets/sheet1.xml"/></Relationships>"#,
            ),
            (
                "xl/sharedStrings.xml",
                r#"<sst><si><t>Kites &amp; </t><r><t>hills</t></r><rPh><t>no</t></rPh></si></sst>"#,
            ),
            (
                "xl/worksheets/sheet2.xml",
                "<worksheet><sheetData/></worksheet>",
            ),
            (
                "xl/worksheets/sheet1.xml",
                r#"<worksheet><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c><c r="C1"><f>6+6</f><v>12</v></c></row><row r="3"><c r="B3" t="inlineStr"><is><t>wind</t></is></c></row></sheetData></worksheet>"#,
            ),
        ] {
            z.start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            z.write_all(text.as_bytes()).unwrap();
        }
        let sheets = xlsx_sheets(&z.finish().unwrap().into_inner()).unwrap();
        let kites = vec![vec!["Kites & hills", "", "12"], vec![], vec!["", "wind"]];
        assert_eq!(sheets[0].0, "Kites & wind");
        assert_eq!(sheets[0].1, kites);
        assert_eq!(sheets[1], ("Notes".to_string(), vec![]));
    }
}
