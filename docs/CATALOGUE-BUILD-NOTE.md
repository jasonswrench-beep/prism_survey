# Build note: the measure library

2026-12-10. The design is [MEASURE-GROUPS.md](MEASURE-GROUPS.md), agreed with Jason. This note says how it is built, what the audited workbook should hold, and what is still open.

## What is built

- **The record, groups and filter values:** `crates/prismsurvey-core/src/catalogue.rs`.
- **The search:** `crates/prismsurvey-core/src/measures.rs`. At 6,000 measures a search takes a few milliseconds. A small spelling slip is forgiven when the word is in no measure.
- **The reader and the check:** `crates/prismsurvey-import/src/catalogue.rs`, run by **Prism Survey Measures Check.bat**. It writes a report, and `catalogue.json` when nothing needs fixing.
- **The window:** one tab, Measures, with one Category list that Communication is part of, the filters, and the record with its groups to edit by hand. The tab appears when a catalogue is installed as the add-on `measures/catalogue.json`. Until then the Comm Directory has its tab as before.

## How the Comm Directory fits in

- It stays a collection of its own, and more measures may be added to it. All its measures are in the Communication category, where its chapters are a second list.
- A measure that also fits another group is given that group as well and shows in both. It is still one record.
- A measure that is in both collections is kept once, as the Comm Directory's record, which gains the other record's groups and filter values. Two records are the same measure when the name matches and the DOI does too, or, where one has no DOI, the first author and year.

## What the workbook should hold

Each sheet with a measure's columns is a collection, under the sheet's name. Other sheets are passed over. Column names can be those of the measures workbook or of its audited copy.

| Column | Read as |
|---|---|
| Groups | Group ids or names, separated by semicolons. One that is not in the list stops the build. Empty means not yet tagged. |
| Population | As Groups, from the population list. |
| Test Type | Self-report, Other-report or Both, when the words say so ("Parent-report questionnaire"). "Original" and "Rating Scale" do not say. |
| Language | The languages the text names. "English (Original)" is English. |
| Reference Status | Verified and Corrected count as Verified. Empty is Not yet verified. |
| Number of Items | A plain number. "13, 25" does not say which is the measure's length, so it is Not recorded. |

The words a value was read from are kept in the record's notes. The report lists every wording that gave no value. No value is guessed.

Also needed: a stable id that is never used again for another measure, with merged ids under "Also indexed as"; a short form or a revision as a record of its own; and descriptions written for this project or allowed by their owner.

## What a record may carry

Jason's ruling of 2026-12-10 (decision 96): the measure's name, its basic use, its reliability and its reference, with a link straight to the measure so people take the items from the original article. Never the items' text. The record's other fields stay, since they describe the measure and do not reproduce it. The links open in the person's own browser.

## Still open

1. Groups edited in the window are saved on that computer only (`measure-tags.json` in the settings folder). They do not go back into the workbook.
2. The library's own scales keep their separate search box.
3. In the workbook: 132 measures with no DOI in their reference, 39 with a Test Year that differs from their reference, and four references that point to the outside site (taken out of the shipped copy, decision 97).

## What ships

The finalized workbook of 2026-12-11, with the second batch of 2026-12-12 (decision 98) and the third of 2026-12-16 (decision 101) added, is `addons/measures/catalogue.json` (decision 97), listed in `app/src-tauri/tauri.conf.json` so the installer puts it beside the program. A development build reads it from the repository. A catalogue in the person's own add-ons folder comes first. Its rights statement is empty, by Jason's choice of 2026-12-11, so none shows under the records.
