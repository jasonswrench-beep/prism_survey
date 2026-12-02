//! Scoring formulas with a constant, such as "Score = 24 - Step 1 + Step 2" or "Score = 20 + Y - X".
//!
//! A formula of this kind reverses the items it subtracts: on items scored `lo` to `hi`, subtracting an item and adding
//! `lo + hi` is the same as adding its reversed score. So the constant should be `(lo + hi)` times the number of
//! subtracted items, and the scores then run from `lo` to `hi` times the number of items in the formula.
//!
//! The reader finds such formulas in the scoring lines and counts the items behind each part: an item list, a step or
//! a total defined on another line ("Step 1: Add your scores for items 2, 4 and 6"), a letter defined by an item list
//! or by a key giving each item a letter, or a subscale. It also follows steps written out in words ("Step 3: Add 30 to
//! Step 1", "Step 4: Subtract Step 2 from Step 3", "Start with a score of 30 and add..."). It reports a constant that
//! does not fit, and nothing about a formula any part of which it could not read.

use regex::Regex;
use std::sync::OnceLock;

macro_rules! re {
    ($name:ident, $pat:expr) => {
        fn $name() -> &'static Regex {
            static R: OnceLock<Regex> = OnceLock::new();
            R.get_or_init(|| Regex::new($pat).unwrap())
        }
    };
}

const NUMBER_WORDS: &str = "one|two|three|four|five|six|seven|eight|nine|ten";
const LIST: &str = r"\d+(?:\s*(?:,\s*(?:&|and)?|&|and|-|–|to|through)\s*\d+)*";
/// "Step 2", "step two", "the score for Step 2", "the total from step 2".
const STEP: &str = r"(?:the\s+)?(?:(?:score|total|sum)s?\s+(?:of|for|from)\s+)?(?:the\s+)?step\s*";

fn num() -> String {
    format!(r"(\d+|{NUMBER_WORDS})\b")
}

re!(
    step_items,
    &format!(
        r"(?i)\b(step|total)\s*{}\s*[:.)\-–=]?\s*[^=\d+\-–]*?\bitems?\s*:?\s*({LIST})",
        num()
    )
);
re!(
    step_start,
    &format!(
        r"(?i)\bstep\s*{}\s*[:.)\-–]?\s*start\s+with\s+(?:a\s+)?(?:score\s+of\s+)?(\d+)\b[^=\d+\-–]*?\bitems?\s*:?\s*({LIST})",
        num()
    )
);
re!(
    step_add,
    &format!(
        r"(?i)\bstep\s*{}\s*[:.)\-–]?\s*add\s+(\d+)\s+to\s+{STEP}{}",
        num(),
        num()
    )
);
re!(
    step_subtract,
    &format!(
        r"(?i)(?:\bstep\s*{}\s*[:.)\-–]?\s*)?\bsubtract\s+{STEP}{}\s+from\s+{STEP}{}",
        num(),
        num(),
        num()
    )
);
re!(
    letter_def,
    &format!(r"\b([A-Z][A-Za-z]?\d?)\s*=\s*[^=\d+\-–]*?\bitems?\s*:?\s*({LIST})")
);
re!(
    step_ref,
    &format!(
        r"(?i)^(?:the\s+)?(?:(?:total|sum|score)s?\s+(?:from|of|for)\s+)?(?:the\s+)?(step|total)\s*{}(?:\s+(?:total|sum|score))?$",
        num()
    )
);
re!(letter_ref, r"^[A-Za-z][A-Za-z]?\d?$");
// A letter followed by words that only describe the score: "X which is the total".
re!(
    letter_then_words,
    r"^([A-Z][A-Za-z]?\d?)\s+(?i:this|that|which|is|gives|for)\b[^=+\d]*$"
);
// Words before the constant: "for the score is 30".
re!(
    words_then_constant,
    r"(?i)^[A-Za-z ,]*\b(?:is|equals)\s+(\d+)$"
);
// A key giving each item a letter: "1 = A   2 = B".
re!(key_line, r"^\s*(?:\d{1,3}\s*=\s*[A-Z]\b[\s,;.]*)+$");
re!(key_pair, r"(\d{1,3})\s*=\s*([A-Z])\b");
re!(constant, r"^\d+$");
re!(item_word, r"(?i)\bitems?\b");
re!(list_only, r"^[\d\s,&+]+$");
re!(range, r"(\d+)\s*(?:-|–|to|through)\s*(\d+)");
re!(number, r"\d+");
re!(trailing_blank, r"[\s=_]+$");

/// Where a constant is written: its value, the scoring line, and its place in that line.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Constant {
    value: i64,
    line: usize,
    start: usize,
    end: usize,
}

#[derive(Debug, Clone, PartialEq)]
enum Part {
    Constant(Constant),
    Items(Vec<u32>),
    Step(u32),
    Total(u32),
    Name(String),
}

/// A sum of signed parts.
type Expr = Vec<(i64, Part)>;

/// A formula the reader understood, with the constant it should have.
#[derive(Debug, Clone, PartialEq)]
pub struct FormulaCheck {
    /// The scoring line that gives the formula, as stated.
    pub formula: String,
    /// The scoring line the constant is written in (often the formula's own), and that line with the constant
    /// corrected.
    pub line: String,
    pub corrected: String,
    pub constant: i64,
    pub expected: i64,
    /// Items the formula adds and subtracts.
    pub added: Vec<u32>,
    pub subtracted: Vec<u32>,
    /// The scores the formula gives as stated, and with the expected constant.
    pub stated_range: (i64, i64),
    pub expected_range: (i64, i64),
}

impl FormulaCheck {
    pub fn fits(&self) -> bool {
        self.constant == self.expected
    }
}

fn word_number(s: &str) -> Option<u32> {
    let s = s.to_ascii_lowercase();
    if let Ok(n) = s.parse() {
        return Some(n);
    }
    NUMBER_WORDS
        .split('|')
        .position(|w| w == s)
        .map(|i| i as u32 + 1)
}

/// Item numbers in a list such as "2, 4, 6 and 8" or "1-5", ranges expanded.
fn items_in(s: &str) -> Vec<u32> {
    let mut out = Vec::new();
    let mut rest = s.to_string();
    for c in range().captures_iter(s) {
        let a: u32 = c[1].parse().unwrap_or(0);
        let b: u32 = c[2].parse().unwrap_or(0);
        if a > 0 && b >= a && b - a < 200 {
            out.extend(a..=b);
        }
        rest = rest.replacen(&c[0], " ", 1);
    }
    for m in number().find_iter(&rest) {
        if let Ok(n) = m.as_str().parse() {
            out.push(n);
        }
    }
    out.sort();
    out.dedup();
    out
}

/// One part of a formula's right-hand side. `at` is where `text` starts in line `line`.
fn part(text: &str, line: usize, at: usize) -> Option<Part> {
    let lead = text.len() - text.trim_start().len();
    let mut t = text.trim().trim_end_matches(['.', ';', ',']).trim();
    let bracketed = t.starts_with('(') && t.ends_with(')');
    if bracketed {
        t = t[1..t.len() - 1].trim();
    }
    if t.is_empty() {
        return None;
    }
    if !bracketed && (constant().is_match(t) || words_then_constant().is_match(t)) {
        let m = number().find_iter(t).last()?;
        return Some(Part::Constant(Constant {
            value: m.as_str().parse().ok()?,
            line,
            start: at + lead + m.start(),
            end: at + lead + m.end(),
        }));
    }
    if let Some(c) = step_ref().captures(t) {
        let n = word_number(&c[2])?;
        return Some(if c[1].eq_ignore_ascii_case("step") {
            Part::Step(n)
        } else {
            Part::Total(n)
        });
    }
    if item_word().is_match(t) || (bracketed && list_only().is_match(t)) {
        let after = item_word().split(t).last().unwrap_or(t);
        let items = items_in(after);
        let leftover = number()
            .replace_all(after, "")
            .replace([',', '&', '+', '-', '–', ':'], "")
            .replace("and", "")
            .replace("to", "")
            .replace("through", "");
        if items.is_empty() || !leftover.trim().is_empty() {
            return None;
        }
        return Some(Part::Items(items));
    }
    if letter_ref().is_match(t) {
        return Some(Part::Name(t.to_string()));
    }
    if let Some(c) = letter_then_words().captures(t) {
        return Some(Part::Name(c[1].to_string()));
    }
    None
}

/// Splits a right-hand side into signed parts at the + and - signs outside brackets, each with its byte offset.
fn split_terms(rhs: &str) -> Option<Vec<(i64, &str, usize)>> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut sign = 1i64;
    let mut start = 0usize;
    for (i, ch) in rhs.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth -= 1,
            '+' | '-' | '–' | '−' if depth == 0 => {
                let p = &rhs[start..i];
                if p.trim().is_empty() {
                    // A sign before the first part, or two signs together.
                    if !out.is_empty() {
                        return None;
                    }
                } else {
                    out.push((sign, p, start));
                }
                sign = if ch == '+' { 1 } else { -1 };
                start = i + ch.len_utf8();
            }
            _ => {}
        }
        if depth < 0 {
            return None;
        }
    }
    let p = &rhs[start..];
    if p.trim().is_empty() {
        return None;
    }
    out.push((sign, p, start));
    Some(out)
}

/// Replaces " minus " and " plus " with signs of the same length, so offsets stay those of the original line.
fn signs_for_words(line: &str) -> String {
    line.replace(" minus ", "   -   ")
        .replace(" plus ", "  +   ")
}

/// A line written as a formula: "Score = 24 - Step 1 + Step 2", "Formula: 24 - Total 1 + Total 2 =".
fn written_formula(line: &str, index: usize) -> Option<Expr> {
    let words = signs_for_words(line);
    let end = trailing_blank()
        .find(&words)
        .map(|m| m.start())
        .unwrap_or(words.len());
    let body = &words[..end];
    let cut = body
        .rfind('=')
        .or_else(|| body.rfind(':'))
        .map(|i| i + 1)
        .unwrap_or(0);
    let parts = split_terms(&body[cut..])?;
    if parts.len() < 2 {
        return None;
    }
    parts
        .into_iter()
        .map(|(s, t, at)| part(t, index, cut + at).map(|p| (s, p)))
        .collect()
}

/// What the scoring lines define: steps, totals and letters, and the formulas written out.
#[derive(Debug, Default)]
struct Definitions {
    steps: Vec<(u32, Expr, usize)>,
    totals: Vec<(u32, Expr, usize)>,
    names: Vec<(String, Vec<u32>)>,
    /// Formulas written as such, with their line.
    formulas: Vec<(Expr, usize)>,
}

impl Definitions {
    fn read(lines: &[String], subscales: &[(String, Vec<u32>)]) -> Self {
        let mut d = Definitions::default();
        let mut keyed: std::collections::BTreeMap<String, Vec<u32>> = Default::default();
        let constant_at = |line: usize, m: regex::Match| -> Option<Part> {
            Some(Part::Constant(Constant {
                value: m.as_str().parse().ok()?,
                line,
                start: m.start(),
                end: m.end(),
            }))
        };
        for (i, line) in lines.iter().enumerate() {
            // Steps this line defines in words; an item list for the same step on the line is the same step.
            let mut stepped: Vec<u32> = Vec::new();
            for c in step_start().captures_iter(line) {
                let (Some(n), Some(k)) = (word_number(&c[1]), constant_at(i, c.get(2).unwrap()))
                else {
                    continue;
                };
                d.steps
                    .push((n, vec![(1, k), (1, Part::Items(items_in(&c[3])))], i));
                stepped.push(n);
            }
            for c in step_add().captures_iter(line) {
                let (Some(n), Some(k), Some(m)) = (
                    word_number(&c[1]),
                    constant_at(i, c.get(2).unwrap()),
                    word_number(&c[3]),
                ) else {
                    continue;
                };
                d.steps.push((n, vec![(1, k), (1, Part::Step(m))], i));
                stepped.push(n);
            }
            for c in step_subtract().captures_iter(line) {
                let (Some(j), Some(k)) = (word_number(&c[2]), word_number(&c[3])) else {
                    continue;
                };
                let e = vec![(1, Part::Step(k)), (-1, Part::Step(j))];
                if let Some(n) = c.get(1).and_then(|m| word_number(m.as_str())) {
                    d.steps.push((n, e.clone(), i));
                    stepped.push(n);
                }
                d.formulas.push((e, i));
            }
            // A line can hold several steps ("Step One: Add items 1, 2 & 3. Step Two: ... Step Three: Add 6 to Step
            // 1."), as a subscale's scoring set out in one table row does.
            for c in step_items().captures_iter(line) {
                let Some(n) = word_number(&c[2]) else {
                    continue;
                };
                let e = vec![(1, Part::Items(items_in(&c[3])))];
                if c[1].eq_ignore_ascii_case("step") {
                    if !stepped.contains(&n) {
                        d.steps.push((n, e, i));
                    }
                } else {
                    d.totals.push((n, e, i));
                }
            }
            for c in letter_def().captures_iter(line) {
                d.names.push((c[1].to_string(), items_in(&c[2])));
            }
            if key_line().is_match(line) {
                for c in key_pair().captures_iter(line) {
                    let Ok(item) = c[1].parse::<u32>() else {
                        continue;
                    };
                    keyed.entry(c[2].to_string()).or_default().push(item);
                }
            }
            if let Some(e) = written_formula(line, i) {
                d.formulas.push((e, i));
            }
        }
        // A subtraction written as its own step is a formula once, not twice.
        d.formulas.dedup();
        for (name, mut items) in keyed {
            items.sort();
            items.dedup();
            if !d.names.iter().any(|(n, _)| *n == name) {
                d.names.push((name, items));
            }
        }
        // A subscale named by a letter or a short name can stand for its items too.
        for (name, items) in subscales {
            if !d.names.iter().any(|(n, _)| n == name) {
                d.names.push((name.clone(), items.clone()));
            }
        }
        d
    }

    /// The step or total numbered `n`. A number defined more than once (each subscale's scoring restarting at Step
    /// One, one subscale to a line) is the one defined on `line`, the line of the formula that uses it.
    fn lookup(v: &[(u32, Expr, usize)], n: u32, line: usize) -> Option<&Expr> {
        let found: Vec<&(u32, Expr, usize)> = v.iter().filter(|(k, _, _)| *k == n).collect();
        match found.as_slice() {
            [only] => Some(&only.1),
            _ => match found
                .iter()
                .filter(|(_, _, j)| *j == line)
                .collect::<Vec<_>>()
                .as_slice()
            {
                [only] => Some(&only.1),
                _ => None,
            },
        }
    }

    /// Adds up an expression: its constants (each with the sign it is used with), and the items added and subtracted.
    fn eval(&self, e: &Expr, sign: i64, depth: u32, line: usize, out: &mut Sum) -> Option<()> {
        if depth > 6 {
            return None;
        }
        for (s, p) in e {
            let s = s * sign;
            match p {
                Part::Constant(k) => out.constants.push((s, *k)),
                Part::Items(v) => {
                    if s > 0 {
                        out.added.extend(v);
                    } else {
                        out.subtracted.extend(v);
                    }
                }
                Part::Step(n) => self.eval(
                    Self::lookup(&self.steps, *n, line)?,
                    s,
                    depth + 1,
                    line,
                    out,
                )?,
                // "Total 1" is often the total of Step 1.
                Part::Total(n) => {
                    let e = Self::lookup(&self.totals, *n, line)
                        .or_else(|| Self::lookup(&self.steps, *n, line))?;
                    self.eval(e, s, depth + 1, line, out)?
                }
                Part::Name(name) => {
                    let found: Vec<&Vec<u32>> = self
                        .names
                        .iter()
                        .filter(|(k, _)| k == name)
                        .map(|(_, i)| i)
                        .collect();
                    let [v] = found.as_slice() else { return None };
                    if s > 0 {
                        out.added.extend(v.iter());
                    } else {
                        out.subtracted.extend(v.iter());
                    }
                }
            }
        }
        Some(())
    }
}

#[derive(Debug, Default)]
struct Sum {
    constants: Vec<(i64, Constant)>,
    added: Vec<u32>,
    subtracted: Vec<u32>,
}

fn check(
    e: &Expr,
    formula_line: usize,
    defs: &Definitions,
    lines: &[String],
    lo: i64,
    hi: i64,
    count: u32,
) -> Option<FormulaCheck> {
    let mut sum = Sum::default();
    defs.eval(e, 1, 0, formula_line, &mut sum)?;
    // One constant, added.
    let [(1, k)] = sum.constants.as_slice() else {
        return None;
    };
    let k = *k;
    let (mut added, mut subtracted) = (sum.added, sum.subtracted);
    if subtracted.is_empty()
        || added
            .iter()
            .chain(&subtracted)
            .any(|&n| n == 0 || n > count)
    {
        return None;
    }
    // An item counted twice, or both added and subtracted, is not a formula this reader can judge.
    let mut all: Vec<u32> = added.iter().chain(subtracted.iter()).copied().collect();
    all.sort();
    if all.windows(2).any(|w| w[0] == w[1]) {
        return None;
    }
    added.sort();
    subtracted.sort();
    let (p, n) = (added.len() as i64, subtracted.len() as i64);
    let expected = (lo + hi) * n;
    let line = lines.get(k.line)?;
    let corrected = format!("{}{}{}", line.get(..k.start)?, expected, line.get(k.end..)?);
    Some(FormulaCheck {
        formula: lines.get(formula_line)?.clone(),
        line: line.clone(),
        corrected,
        constant: k.value,
        expected,
        added,
        subtracted,
        stated_range: (k.value + p * lo - n * hi, k.value + p * hi - n * lo),
        expected_range: ((p + n) * lo, (p + n) * hi),
    })
}

/// Every formula with a constant in `lines` that the reader understood, on items scored `lo` to `hi`. `subscales`
/// gives the scale's subscale names with their items, which a formula may name.
pub fn read_formulas(
    lines: &[String],
    subscales: &[(String, Vec<u32>)],
    lo: i64,
    hi: i64,
    count: u32,
) -> Vec<FormulaCheck> {
    let defs = Definitions::read(lines, subscales);
    // A step that another formula or step uses is judged as part of that one.
    let used = |n: u32| {
        defs.formulas
            .iter()
            .map(|(e, _)| e)
            .chain(defs.steps.iter().map(|(_, e, _)| e))
            .any(|e| {
                e.iter()
                    .any(|(_, p)| matches!(p, Part::Step(m) | Part::Total(m) if *m == n))
            })
    };
    let mut out: Vec<FormulaCheck> = Vec::new();
    for (e, i) in &defs.formulas {
        let own_step = defs
            .steps
            .iter()
            .find(|(_, s, j)| s == e && j == i)
            .map(|(n, _, _)| *n);
        if own_step.is_some_and(used) {
            continue;
        }
        if let Some(f) = check(e, *i, &defs, lines, lo, hi, count) {
            if !out.iter().any(|o| o.formula == f.formula) {
                out.push(f);
            }
        }
    }
    out
}

/// Whether a line reads as part of a scoring formula: a formula with a constant, or a line that defines a part of one
/// ("Step 1: Add your scores for items 2, 4 and 6", "X = the sum of items 2, 4 and 6", "Step 3: Add 30 to Step 1").
/// The importer keeps such lines with the scoring.
pub fn is_formula_line(line: &str) -> bool {
    if step_items().is_match(line)
        || step_start().is_match(line)
        || step_add().is_match(line)
        || step_subtract().is_match(line)
        || letter_def().is_match(line)
        || key_line().is_match(line)
    {
        return true;
    }
    let Some(e) = written_formula(line, 0) else {
        return false;
    };
    e.iter()
        .filter(|(_, p)| matches!(p, Part::Constant(_)))
        .count()
        == 1
        && e.iter()
            .any(|(s, p)| *s < 0 && !matches!(p, Part::Constant(_)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn one(v: &[&str], lo: i64, hi: i64, count: u32) -> FormulaCheck {
        let f = read_formulas(&lines(v), &[], lo, hi, count);
        assert_eq!(f.len(), 1, "{f:?}");
        f[0].clone()
    }

    #[test]
    fn letters_defined_on_other_lines() {
        // Five items added and four subtracted, on 1 to 7: the constant must be 32 for 9 to 63.
        let f = one(
            &[
                "Y = the sum of items 1, 2, 4, 5 and 7",
                "X = the sum of items 3, 6, 8 and 9",
                "Calm Score = 28 + Y - X",
            ],
            1,
            7,
            9,
        );
        assert_eq!((f.constant, f.expected), (28, 32));
        assert_eq!(f.stated_range, (5, 59));
        assert_eq!(f.expected_range, (9, 63));
        assert_eq!(f.subtracted, vec![3, 6, 8, 9]);
        assert_eq!(f.formula, "Calm Score = 28 + Y - X");
        assert_eq!(f.corrected, "Calm Score = 32 + Y - X");
        assert!(!f.fits());
    }

    #[test]
    fn steps_and_totals() {
        let steps = [
            "Step 1: Add your scores for items 2, 4, 6 and 7.",
            "Step 2: Add your scores for items 1, 3 and 5.",
            "Step 3: Garden Worry = 20 - Step 1 + Step 2",
        ];
        let f = one(&steps, 1, 4, 7);
        assert!(f.fits(), "{f:?}");
        assert_eq!(f.expected_range, (7, 28));

        let f = one(
            &[
                "Step One: add the scores for items 1-4",
                "Step Two: add the scores for the following items: 5-8",
                "Score = 30 - Total from Step One + Total from Step Two",
            ],
            1,
            7,
            8,
        );
        assert_eq!((f.constant, f.expected), (30, 32));

        let f = one(
            &[
                "Total 1 = the sum of items 1, 2 and 3",
                "Total 2 = the sum of items 4 and 5",
                "Formula: for the score is 10 - Total 1 + Total 2 = ____",
            ],
            1,
            4,
            5,
        );
        assert_eq!((f.constant, f.expected), (10, 15));
        assert_eq!(
            f.corrected,
            "Formula: for the score is 15 - Total 1 + Total 2 = ____"
        );
    }

    #[test]
    fn steps_written_out_in_words() {
        // Add a constant to one step, then take the other away.
        let f = one(
            &[
                "Step 1: Add the scores for the following items: 1, 3, 5, & 6.",
                "Step 2: Add the scores for the following items: 2, 4, 7 & 8.",
                "Step 3: Add 30 to the score from Step 1.",
                "Step 4: Subtract the score of Step 2 from Step 3. Scores should be between 8 and 40.",
            ],
            1,
            5,
            8,
        );
        assert_eq!((f.constant, f.expected), (30, 24));
        assert_eq!(f.subtracted, vec![2, 4, 7, 8]);
        assert_eq!(f.line, "Step 3: Add 30 to the score from Step 1.");
        assert_eq!(f.corrected, "Step 3: Add 24 to the score from Step 1.");
        assert!(f.formula.starts_with("Step 4:"));

        // Start with a constant, then subtract a step.
        let f = one(
            &[
                "Step 1. Start with a score of 20. Add the scores from the following items: 1, 2, 3 and 4.",
                "Step 2. Add the scores from the following items: 5 and 6.",
                "Total Score = Step 1 minus Step 2.",
            ],
            1,
            5,
            6,
        );
        assert_eq!((f.constant, f.expected), (20, 12));
        assert_eq!(f.stated_range, (14, 38));
        assert_eq!(f.expected_range, (6, 30));
    }

    #[test]
    fn each_subscale_restarting_its_steps_on_its_own_line() {
        // Scoring set out one subscale to a table row, each starting again at Step One.
        let f = read_formulas(
            &lines(&[
                "Scoring for the first factor: Step One: Add scores for items 1, 2 & 3. Step Two: Add scores for item 4. Step Three: Add 6 to Step 1. Step Four: Subtract the score for Step Two from Step Three.",
                "Scoring for the second factor: Step One: Add scores for items 5 & 6. Step Two: Add scores for items 7 and 8. Step Three: Add 10 to Step 1. Step Four: Subtract the score for Step Two from Step Three.",
            ]),
            &[],
            1,
            5,
            8,
        );
        assert_eq!(f.len(), 2, "{f:?}");
        assert_eq!((f[0].constant, f[0].expected), (6, 6));
        assert_eq!(f[0].subtracted, vec![4]);
        assert_eq!((f[1].constant, f[1].expected), (10, 12));
        assert_eq!(f[1].subtracted, vec![7, 8]);
    }

    #[test]
    fn items_in_brackets_and_words_for_signs() {
        let f = one(&["Score = 12 - (2 + 4) + (1 + 3 + 5 + 6)"], 1, 5, 6);
        assert_eq!((f.constant, f.expected), (12, 12));
        let f = one(
            &["Score = 15 minus (scores for items 2 and 4) plus (scores for items 1 and 3)"],
            1,
            5,
            4,
        );
        assert_eq!(f.expected, 12);
        assert_eq!(
            f.corrected,
            "Score = 12 minus (scores for items 2 and 4) plus (scores for items 1 and 3)"
        );
    }

    #[test]
    fn a_key_of_letters_and_words_after_the_formula() {
        // Each item is given a letter in a key; the formulas are followed by what they score.
        let v = [
            "1 = P   6 = Q",
            "2 = Q   7 = P",
            "3 = P   8 = R",
            "4 = S   9 = P",
            "5 = R   10 = R",
            "First Score = 10 + P - S This is your first score",
            "Second Score = 6 \u{2013} Q + R which is the second score",
        ];
        let f = read_formulas(&lines(&v), &[], 1, 5, 10);
        assert_eq!(f.len(), 2, "{f:?}");
        assert_eq!((f[0].constant, f[0].expected), (10, 6));
        assert_eq!(f[0].added, vec![1, 3, 7, 9]);
        assert_eq!(f[0].subtracted, vec![4]);
        assert_eq!(
            f[0].corrected,
            "First Score = 6 + P - S This is your first score"
        );
        assert_eq!((f[1].constant, f[1].expected), (6, 12));
        assert_eq!(f[1].subtracted, vec![2, 6]);
        assert!(is_formula_line("1 = P   6 = Q"));
        assert!(!is_formula_line(
            "1 = Strongly disagree   5 = Strongly agree"
        ));
    }

    #[test]
    fn subscales_can_be_named() {
        let subs = vec![
            ("A".to_string(), vec![1, 2]),
            ("B".to_string(), vec![3, 4, 5, 6, 7, 8]),
        ];
        let f = read_formulas(&lines(&["Score = 10 + B - A"]), &subs, 1, 5, 8);
        assert_eq!(f.len(), 1);
        assert_eq!((f[0].constant, f[0].expected), (10, 12));
        assert_eq!(f[0].stated_range, (6, 38));
    }

    #[test]
    fn anything_not_understood_reports_nothing() {
        for l in [
            "Scores should range between 10 and 50.",
            "1 = Strongly disagree, 5 = Strongly agree",
            "Score = 12 - Step 3 + Step 1", // no step 3 is defined
            "Score = 12 - Q + R",           // no letter is defined
            "Score = 12 + 6 - Step 1",      // two constants
            "Add questions 1-5 for your basic Planning Score",
            "Score = Step 1 - Step 2", // no constant
            "Step 2: Add responses to the items not underlined",
        ] {
            let f = read_formulas(
                &lines(&["Step 1: add your scores for items 1 and 2", l]),
                &[],
                1,
                5,
                10,
            );
            assert!(f.is_empty(), "{l}: {f:?}");
        }
        // Items beyond the scale, or counted twice.
        assert!(read_formulas(&lines(&["Score = 6 - (12) + (1)"]), &[], 1, 5, 10).is_empty());
        assert!(read_formulas(&lines(&["Score = 6 - (1) + (1)"]), &[], 1, 5, 10).is_empty());
        // Only additions: no reversing, nothing to judge.
        assert!(read_formulas(&lines(&["Score = 6 + (1) + (2)"]), &[], 1, 5, 10).is_empty());
        // A step defined twice is not guessed at.
        let twice = [
            "Step 1: add items 1 and 2",
            "Step 1: add items 3 and 4",
            "Score = 12 - Step 1 + (5)",
        ];
        assert!(read_formulas(&lines(&twice), &[], 1, 5, 10).is_empty());
    }

    #[test]
    fn formula_lines_are_recognised() {
        assert!(is_formula_line("Calm Score = 28 + Y - X"));
        assert!(is_formula_line(
            "Step 1: Add your scores for items 2, 4 and 6."
        ));
        assert!(is_formula_line(
            "Step 2: Add the scores for the following items: 1, 3 & 5."
        ));
        assert!(is_formula_line("Step 3: Add 30 to the score from Step 1."));
        assert!(is_formula_line(
            "Step 4: Subtract the score of Step 2 from Step 3."
        ));
        assert!(is_formula_line(
            "Step 1. Start with a score of 20. Add the scores for items 1 and 2."
        ));
        assert!(is_formula_line("X = the sum of items 3, 6 and 9"));
        assert!(is_formula_line(
            "Step 3: Complete the formula: 20 - Total from Step 1 + Total from Step 2"
        ));
        assert!(!is_formula_line("Scores should range between 10 and 50."));
        assert!(!is_formula_line("1 = Strongly disagree"));
        assert!(!is_formula_line("I feel calm before a test."));
        assert!(!is_formula_line(
            "Add the two subscales together to get your Overall Score"
        ));
    }
}
