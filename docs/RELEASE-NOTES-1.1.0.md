# Prism Survey 1.1.0

Prism Survey turns a published measure into a correctly scored scale for a Word questionnaire. 1.1.0 adds the measure library: more than 4,000 published measures to search and bring in, in one Measures tab. It also fixes scoring written as a paragraph in a text import.

Keep copies of your scale files. What still needs a person to try is listed in [TESTING-TODO.md](../TESTING-TODO.md).

## New in 1.1.0

- **The Measures tab.** 4,094 published measures in 18 categories, from mental health to marketing, with the Directory of Communication Related Mental Measures as the Communication category: 4,705 measures in all. It replaces the Comm Directory tab, and the Comm Directory's chapters and preface are still there under Communication.
- **Search and filters.** Search by a measure's name, abbreviation, purpose, authors or year; an abbreviation is found however its hyphens and spaces are written, and a small spelling slip is forgiven. Narrow the list by category, who answers, population, length, language, collection and verification. A measure that fits more than one category shows in each.
- **A record for each measure.** Its purpose, number of items, response format, sample, reliability, validity and reference. 3,962 records link straight to the original article, which opens in your own web browser, so you take the items from the article. Prism Survey never holds a measure's items.
- **Your own groups.** Edit groups changes the categories and populations a measure is in, on this computer only; Use the original groups puts them back.
- **Bringing a measure in** works as it did from the Comm Directory: find it in the article, import a stored copy, or type it into a blank scale linked to the record.

## Fixed in 1.1.0

- **Scoring written as a paragraph in a text import.** "Items 4, 6 and 8 are reverse scored (1=5, 2=4, ...)" reversed item 1 with no warning; the item list before the words now wins, and value pairs are never taken for item numbers. A scoring paragraph now also gives its subscales, its total and its stated range ("Scores range from 8 to 40"). "Higher scores mean more" no longer turns a sum into a mean. Adjective pairs typed with no item numbers are read. These faults were in every release up to 1.0.1.

## Installing

- **Windows 11, 64-bit.** Run `Prism Survey_1.1.0_x64-setup.exe`; it installs for your Windows account only and needs no administrator rights. The `.sha256.txt` file beside it holds its SHA-256. If 1.0.0 or 1.0.1 is installed, Help, Check for updates offers this version.
- **Mac with Apple silicon.** Open `Prism-Survey-1.1.0-mac-apple-silicon.dmg`, agree to the licence, and drag Prism Survey into Applications. The `.sha256` file beside it holds its SHA-256.
