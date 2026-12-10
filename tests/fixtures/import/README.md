# Text import fixtures

Invented scales, with no study data, that Prism Codebook's testing found imported wrong (2026-12-10). `crates/prismsurvey-import/tests/text_import_fixtures.rs` imports each one and checks every field Prism Codebook reads.

- **Commute Calm-8 Scale.txt**: recode list, value pairs, total, subscales and range in one scoring paragraph.
- **Desk Clutter-6 Scale.txt**: the same on a 0 to 4 scale scored as a mean, ending "higher scores mean more clutter".
- **Library Visit-5 Scale.txt**: a semantic differential with no item numbers. The tabs between the parts matter.
