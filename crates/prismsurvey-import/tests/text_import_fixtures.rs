//! The synthetic scales in tests/fixtures/import keep their whole scoring in one paragraph, or their adjective pairs
//! with no item numbers. Prism Codebook's testing found all three imported wrong (2026-12-10).

use prismsurvey_core::scale::reversed_numbers;
use prismsurvey_core::*;
use prismsurvey_import::document::read_txt;
use prismsurvey_import::stored::import_document;
use prismsurvey_import::{import_path, ImportReport};
use std::path::PathBuf;

fn import(name: &str) -> ImportReport {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/import")
        .join(name);
    let mut v = import_path(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert_eq!(v.len(), 1, "{name}");
    v.remove(0)
}

fn text(t: &str) -> Vec<Scale> {
    import_document(&read_txt(t.as_bytes()), "test.txt")
        .into_iter()
        .map(|r| r.scale)
        .collect()
}

/// A six-item scale on 1 to 5 with this scoring under it.
fn scored(scoring: &str) -> Scale {
    let mut v = text(&format!(
        "Kite Days\n\nRate each statement.\n\nStrongly Disagree\tDisagree\tNeutral\tAgree\tStrongly Agree\n1\t2\t3\t4\t5\n\n_____1. I fly kites.\n_____2. I lose kites.\n_____3. I mend kites.\n_____4. I fear wind.\n_____5. I like hills.\n_____6. I stay indoors.\n\n{scoring}\n"
    ));
    assert_eq!(v.len(), 1);
    v.remove(0)
}

fn confirmed(s: &Scale) -> Vec<u32> {
    s.items
        .iter()
        .filter(|i| i.reverse.state == ReverseState::Confirmed)
        .map(|i| i.number)
        .collect()
}

fn subscales(s: &Scale) -> Vec<(&str, Vec<u32>)> {
    let count = s.items.len() as u32;
    s.subscales
        .iter()
        .map(|x| (x.name.as_str(), x.items.resolve(count)))
        .collect()
}

#[test]
fn commute_calm() {
    let r = import("Commute Calm-8 Scale.txt");
    let s = &r.scale;
    assert_eq!(s.format, Format::LikertBlankLine);
    assert_eq!(s.items.len(), 8);
    assert_eq!(s.response.values, [1, 2, 3, 4, 5]);
    assert_eq!(s.recode.stated.as_ref().unwrap().numbers, [4, 6, 8]);
    assert_eq!(confirmed(s), [4, 6, 8]);
    assert_eq!(s.recode.rule, RecodeKind::Reflect);
    assert_eq!(
        subscales(s),
        [("Ease", vec![1, 2, 3, 5, 7]), ("Strain", vec![4, 6, 8])]
    );
    assert!(s.scoring.has_total);
    assert_eq!(s.scoring.total_from, TotalFrom::Items);
    assert_eq!(s.scoring.total_method, ScoreMethod::Sum);
    assert_eq!(s.scoring.subscale_method, ScoreMethod::Sum);
    assert_eq!(s.score_range.stated, Some((8.0, 40.0)));
    assert_eq!(s.score_range.computed, Some((8.0, 40.0)));
    assert!(r.notes.is_empty(), "{:?}", r.notes);
}

#[test]
fn desk_clutter() {
    let r = import("Desk Clutter-6 Scale.txt");
    let s = &r.scale;
    assert_eq!(s.items.len(), 6);
    assert_eq!(s.response.values, [0, 1, 2, 3, 4]);
    assert_eq!(s.recode.stated.as_ref().unwrap().numbers, [3, 4, 6]);
    assert_eq!(confirmed(s), [3, 4, 6]);
    assert_eq!(s.recode.rule, RecodeKind::Reflect);
    assert!(s.subscales.is_empty());
    assert_eq!(s.scoring.total_method, ScoreMethod::Mean);
    assert_eq!(s.score_range.stated, Some((0.0, 4.0)));
    assert_eq!(s.score_range.computed, Some((0.0, 4.0)));
    assert!(r.notes.is_empty(), "{:?}", r.notes);
}

#[test]
fn library_visit() {
    let r = import("Library Visit-5 Scale.txt");
    let s = &r.scale;
    assert_eq!(s.format, Format::SemanticDifferential);
    assert_eq!(s.response.points, 7);
    assert_eq!(s.response.values, [1, 2, 3, 4, 5, 6, 7]);
    let pairs: Vec<(u32, &str, &str)> = s
        .items
        .iter()
        .map(|i| {
            (
                i.number,
                i.left.as_deref().unwrap(),
                i.right.as_deref().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        pairs,
        [
            (1, "Unhelpful", "Helpful"),
            (2, "Noisy", "Quiet"),
            (3, "Cold", "Welcoming"),
            (4, "Modern", "Old-fashioned"),
            (5, "Crowded", "Spacious"),
        ]
    );
    assert_eq!(confirmed(s), [4]);
    assert_eq!(s.scoring.total_method, ScoreMethod::Sum);
    assert_eq!(s.score_range.stated, Some((5.0, 35.0)));
    assert!(r.notes.is_empty(), "{:?}", r.notes);
}

#[test]
fn numbers_elsewhere_in_the_paragraph_are_not_reversed_items() {
    for scoring in [
        "Scoring: Items 2, 4 and 6 are reverse scored. Sum all 6 items. Scores range from 6 to 30.",
        "Scoring: Reverse score items 2, 4 and 6 (1=5, 2=4, 3=3, 4=2, 5=1). Sum all 6 items.",
        "Scoring: Recode 1=5, 2=4, 3=3, 4=2, 5=1 for items 2, 4 and 6.",
        "Scoring: Items 2 and 4 are reverse scored. Item 6 is also reverse scored.",
        "Scoring: Items 2, 4 and 6 are reversed (1=5, 2=4 and so on).",
        "Scoring: Scores should range from 6 to 30. Items 2, 4 and 6 are reverse scored.",
    ] {
        let s = scored(scoring);
        assert_eq!(reversed_numbers(&s), [2, 4, 6], "{scoring}");
        assert_eq!(s.recode.rule, RecodeKind::Reflect, "{scoring}");
    }
    for scoring in [
        "Scoring: After reverse scoring, sum all 6 items.",
        "Scoring: Items 1, 3 and 5 are not reverse scored.",
    ] {
        assert!(reversed_numbers(&scored(scoring)).is_empty(), "{scoring}");
    }
    let s = scored("Scoring: Items 1 through 3 are reverse scored.");
    assert_eq!(reversed_numbers(&s), [1, 2, 3]);
}

#[test]
fn value_pairs_that_are_not_the_reflection_are_the_recode_rule() {
    let s = scored("Scoring: Items 2 and 4 are reverse scored (1=4, 2=3, 3=2, 4=1, 5=0).");
    assert_eq!(reversed_numbers(&s), [2, 4]);
    assert_eq!(
        s.recode.rule,
        RecodeKind::Table {
            pairs: vec![(1, 4), (2, 3), (3, 2), (4, 1), (5, 0)]
        }
    );
}

#[test]
fn the_verb_mean_is_not_an_average() {
    let s = scored(
        "Scoring: Item 2 is reverse scored. Sum the six items. Higher scores mean more kites.",
    );
    assert_eq!(s.scoring.total_method, ScoreMethod::Sum);
    let s = scored("Scoring: Item 2 is reverse scored. Take the mean of the six items.");
    assert_eq!(s.scoring.total_method, ScoreMethod::Mean);
}

#[test]
fn subscales_in_sentences() {
    let s = scored(
        "Scoring: The Joy of the Wind subscale consists of items 1, 3 and 5, and the Worry subscale is made up of items 2, 4 and 6. Each subscale is the mean of its items. Subscale scores range from 1 to 5.",
    );
    assert_eq!(
        subscales(&s),
        [("Joy of the Wind", vec![1, 3, 5]), ("Worry", vec![2, 4, 6])]
    );
    assert_eq!(s.scoring.subscale_method, ScoreMethod::Mean);
    assert!(!s.scoring.has_total);
    assert_eq!(s.score_range.stated, None, "a subscale's range");
}

#[test]
fn different_ranges_belong_to_parts_of_the_scale() {
    let s = scored("Scores can range from 3 to 15.\n\nScores can range from 6 to 30.");
    assert_eq!(s.score_range.stated, None);
}

#[test]
fn one_row_of_numbers_between_two_labels_is_an_anchor_row() {
    let v = text("Kite Days\n\nRate each statement.\n\nNever\t1\t2\t3\t4\t5\tAlways\n\n_____1. I fly kites.\n_____2. I lose kites.\n");
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].format, Format::LikertBlankLine);
    assert_eq!(v[0].items.len(), 2);
}

#[test]
fn pairs_with_anchor_words_and_rows_that_run_down() {
    let v = text("Kite Opinion\n\nCircle one number on each line.\n\nAgree\t1\t2\t3\t4\t5\tDisagree\nFoolish\t5\t4\t3\t2\t1\tWise\nGood\t1\t2\t3\t4\t5\tBad\n");
    assert_eq!(v.len(), 1);
    let s = &v[0];
    assert_eq!(s.items.len(), 3);
    assert_eq!(s.response.values, [1, 2, 3, 4, 5]);
    assert_eq!(s.items[1].reverse.state, ReverseState::Suggested);
}

#[test]
fn pairs_then_statements_are_two_scales() {
    let v = text("Kite Survey\n\nCircle one number on each line.\n\nGood\t1\t2\t3\t4\t5\tBad\nWise\t1\t2\t3\t4\t5\tFoolish\n\nNow rate each statement.\n\nStrongly Disagree\tDisagree\tNeutral\tAgree\tStrongly Agree\n\n_____3. I fly kites.\n_____4. I lose kites.\n");
    let formats: Vec<(Format, usize)> = v.iter().map(|s| (s.format, s.items.len())).collect();
    assert_eq!(
        formats,
        [
            (Format::SemanticDifferential, 2),
            (Format::LikertBlankLine, 2)
        ]
    );
}
