//! A study (specification, "Study builder and Word export"): an ordered stack of scales, with optional pieces between
//! them, exported as one Word document that drops into a larger questionnaire. Each scale keeps its own title,
//! instructions, anchors and numbering. A study is saved as one `.pstudy` JSON file that carries its own copy of each
//! scale (so it opens anywhere) and the library file it came from (so it can be brought up to date).

use crate::demographics::count_questions;
use crate::model::{HistoryEntry, Scale, SourcePlacement};
use crate::pscale::{now_rfc3339, write_atomic, PscaleError};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// The newest study file this build reads. A study is written as version 1 unless it holds an open question, which
/// releases up to 1.1.1 cannot read; those say the file is too new instead of failing on it.
pub const STUDY_VERSION: u32 = 2;
/// Seconds a rating item or a short typed question takes, a common rule of thumb.
const SHORT_SECONDS: u32 = 7;
/// Seconds a question answered in the respondent's own words takes.
const OPEN_SECONDS: u32 = 60;
pub const STUDY_EXTENSION: &str = "pstudy";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Numbering {
    /// Each scale starts again at 1, as in the study template.
    #[default]
    RestartEach,
    /// Numbers run on through the study.
    RunOn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum TitleMode {
    /// The scale's title, as in the stored files.
    #[default]
    Show,
    /// A neutral label instead ("Section 3"), for the respondent copy.
    Neutral,
    Hide,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct StudyOptions {
    pub numbering: Numbering,
    pub titles: TitleMode,
    /// The word before a neutral label's number.
    pub neutral_word: String,
    /// Where sources print: under each scale, in a References section at the end, or not at all.
    pub sources: SourcePlacement,
    pub font: String,
    pub size_pt: u32,
    /// A page break before each scale after the first.
    pub break_between_scales: bool,
    /// Section headings print on the respondent copy too (the researcher copy always has them).
    pub section_headings: bool,
    /// The questionnaire's title prints at the top of the respondent copy (the researcher copy always has it).
    pub print_title: bool,
}

impl Default for StudyOptions {
    fn default() -> Self {
        StudyOptions {
            numbering: Numbering::RestartEach,
            titles: TitleMode::Show,
            neutral_word: "Section".into(),
            sources: SourcePlacement::UnderScale,
            font: "Times New Roman".into(),
            size_pt: 12,
            break_between_scales: false,
            section_headings: true,
            print_title: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
// A study holds a handful of parts, so a scale held in place costs nothing worth boxing it for.
#[allow(clippy::large_enum_variant)]
pub enum Part {
    Scale {
        scale: Scale,
        /// The library file this copy came from, when it came from one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        library_path: Option<String>,
    },
    PageBreak,
    /// A short sentence between scales ("The next questions ask about your workplace.").
    Transition {
        text: String,
    },
    /// A block the researcher types: demographic questions, one per line.
    Demographics {
        title: String,
        text: String,
    },
    /// A question answered in the respondent's own words, printed with a box to write in.
    OpenQuestion {
        text: String,
        /// The height of the box, in lines of writing.
        #[serde(default = "default_lines")]
        lines: u32,
    },
    /// The start of a named section (decision 79): the parts after it, up to the next section, belong to it and move
    /// with it. A page break lives here, between sections, as "start on a new page".
    Section {
        title: String,
        #[serde(default)]
        new_page: bool,
    },
    /// The letter respondents read before the questions (cover_letter.rs): one paragraph per line, a line starting
    /// with "## " is a heading. It is always the first part and prints on a page of its own.
    CoverLetter {
        title: String,
        text: String,
    },
}

fn default_lines() -> u32 {
    6
}

/// How long a questionnaire is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Length {
    /// The scales' items.
    pub items: usize,
    /// Typed and open questions.
    pub questions: usize,
    pub minutes: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Study {
    pub pstudy_version: u32,
    pub id: String,
    pub title: String,
    pub parts: Vec<Part>,
    #[serde(default)]
    pub options: StudyOptions,
    #[serde(default)]
    pub history: Vec<HistoryEntry>,
}

impl Study {
    pub fn new(title: &str) -> Study {
        Study {
            pstudy_version: 1,
            id: crate::scale::new_id(),
            title: title.into(),
            parts: Vec::new(),
            options: StudyOptions::default(),
            history: Vec::new(),
        }
    }

    pub fn scales(&self) -> impl Iterator<Item = &Scale> {
        self.parts.iter().filter_map(|p| match p {
            Part::Scale { scale, .. } => Some(scale),
            _ => None,
        })
    }

    /// The item number each scale's first item prints as (1 for every scale unless numbering runs on).
    pub fn number_offsets(&self) -> Vec<u32> {
        let mut out = Vec::new();
        let mut next = 0u32;
        for s in self.scales() {
            out.push(match self.options.numbering {
                Numbering::RestartEach => 0,
                Numbering::RunOn => next,
            });
            next += s.items.len() as u32;
        }
        out
    }

    /// Items, typed questions, and a rough time to complete: about seven seconds for an item or a short question and a
    /// minute for a question answered in the respondent's own words.
    pub fn length(&self) -> Length {
        let items: usize = self.scales().map(|s| s.items.len()).sum();
        let (mut short, mut open) = (0, 0);
        for p in &self.parts {
            match p {
                Part::Demographics { text, .. } => {
                    let (s, o) = count_questions(text);
                    short += s;
                    open += o;
                }
                Part::OpenQuestion { text, .. } if !text.trim().is_empty() => open += 1,
                _ => {}
            }
        }
        let seconds = (items + short) as u32 * SHORT_SECONDS + open as u32 * OPEN_SECONDS;
        Length {
            items,
            questions: short + open,
            minutes: seconds.div_ceil(60),
        }
    }
}

pub fn study_from_json(text: &str) -> Result<Study, PscaleError> {
    let value: serde_json::Value = serde_json::from_str(text)?;
    let version = value
        .get("pstudyVersion")
        .and_then(|v| v.as_u64())
        .ok_or(PscaleError::NoVersion)? as u32;
    if version > STUDY_VERSION {
        return Err(PscaleError::TooNew(version));
    }
    Ok(serde_json::from_value(value)?)
}

pub fn load_study(path: &Path) -> Result<Study, PscaleError> {
    let text = std::fs::read_to_string(path)?;
    study_from_json(text.trim_start_matches('\u{feff}'))
}

pub fn save_study(study: &mut Study, path: &Path, summary: &str) -> Result<(), PscaleError> {
    let open = study
        .parts
        .iter()
        .any(|p| matches!(p, Part::OpenQuestion { .. }));
    study.pstudy_version = if open { 2 } else { 1 };
    let version = study.history.last().map(|h| h.version + 1).unwrap_or(1);
    study.history.push(HistoryEntry {
        version,
        saved_at: now_rfc3339(),
        summary: summary.into(),
    });
    write_atomic(
        path,
        serde_json::to_string_pretty(study)
            .expect("a study always serialises")
            .as_bytes(),
    )
}

/// Brings each scale up to date from its library file, when that file is newer. Returns the titles brought up to date.
pub fn refresh_from_library(study: &mut Study) -> Vec<String> {
    let mut changed = Vec::new();
    for p in &mut study.parts {
        if let Part::Scale {
            scale,
            library_path: Some(path),
        } = p
        {
            if let Ok(fresh) = crate::pscale::load(Path::new(path)) {
                let newer = fresh.history.last().map(|h| h.saved_at.clone())
                    > scale.history.last().map(|h| h.saved_at.clone());
                if newer {
                    changed.push(fresh.title.clone());
                    *scale = fresh;
                }
            }
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Format;
    use crate::scale::new_blank;

    fn scale(n: usize) -> Scale {
        let mut s = new_blank(Format::LikertBlankLine);
        s.items.truncate(n);
        s
    }

    #[test]
    fn numbering_restarts_or_runs_on() {
        let mut st = Study::new("Spring study");
        st.parts.push(Part::Scale {
            scale: scale(10),
            library_path: None,
        });
        st.parts.push(Part::PageBreak);
        st.parts.push(Part::Scale {
            scale: scale(5),
            library_path: None,
        });
        st.parts.push(Part::Scale {
            scale: scale(3),
            library_path: None,
        });
        assert_eq!(st.number_offsets(), vec![0, 0, 0]);
        st.options.numbering = Numbering::RunOn;
        assert_eq!(st.number_offsets(), vec![0, 10, 15]);
        assert_eq!(
            st.length(),
            Length {
                items: 18,
                questions: 0,
                minutes: 3
            }
        );
    }

    #[test]
    fn typed_questions_count_towards_the_length() {
        let mut st = Study::new("Typed");
        st.parts.push(Part::Demographics {
            title: "About you".into(),
            text: "Age? ____\nDo you drive?\n☐ Yes\n☐ No\nYour year? ____".into(),
        });
        let l = st.length();
        assert_eq!((l.items, l.questions, l.minutes), (0, 3, 1));
        st.parts.push(Part::OpenQuestion {
            text: "What would you change?".into(),
            lines: 6,
        });
        let l = st.length();
        assert_eq!((l.questions, l.minutes), (4, 2));
    }

    #[test]
    fn only_a_study_with_an_open_question_is_written_as_version_2() {
        let dir = std::env::temp_dir().join(format!("ps-study2-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("s.pstudy");
        let mut st = Study::new("A");
        save_study(&mut st, &path, "Created").unwrap();
        assert_eq!(st.pstudy_version, 1);
        st.parts.push(Part::OpenQuestion {
            text: "Why?".into(),
            lines: 4,
        });
        save_study(&mut st, &path, "Saved").unwrap();
        assert_eq!(st.pstudy_version, 2);
        assert_eq!(load_study(&path).unwrap(), st);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_study_round_trips() {
        let dir = std::env::temp_dir().join(format!("ps-study-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("s.pstudy");
        let mut st = Study::new("A");
        st.parts.push(Part::Transition {
            text: "Next, some questions about you.".into(),
        });
        save_study(&mut st, &path, "Created").unwrap();
        assert_eq!(load_study(&path).unwrap(), st);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
