# What only a person can check

## 1.2.1: 107 more measures (2026-12-16)

- [ ] Install the 1.2.1 setup over 1.2.0, or let Help, Check for updates install it: the Measures tab holds 4,896 measures.
- [ ] Search for two of the new measures (Life Orientation Test-Revised, for one) and open their records; an article link opens the article.
- [ ] Spot-check the populations of the new measures: they were filled from words in each measure's name, purpose and sample.

## 1.2.0: open questions and the books' fixes (2026-12-16)

- [ ] Install the 1.2.0 setup over 1.1.1, or let Help, Check for updates install it: Help says 1.2.0, and the Start menu and desktop shortcuts are there.
- [ ] Open a questionnaire of your own made in 1.1.1 and export the respondent copy: its title prints at the top, and turning off Questionnaire title on the respondent copy takes it away.
- [ ] Add an Open question with a box 6 lines high, export the respondent copy, and write in the box in Word and by hand on a printed page.
- [ ] On one of your own scales, fill in Items that must be answered and Item names in the data start with, then export the researcher copy: both are there.
- [ ] Use Find in an article on two of your own articles and check every point label, the scoring and the instructions against the page.
- [ ] Use Change the context on a scale whose target has a plural that changes the word, and read every reworded item, the title and the instructions.

## 1.1.1: 84 more measures (2026-12-12)

- [ ] Install the 1.1.1 setup over 1.1.0, or let Help, Check for updates install it: the Measures tab holds 4,789 measures.
- [ ] Search for two of the new measures (Blood Donation Worry Scale, for one) and open their records; an article link opens the article.
- [ ] Spot-check the populations of the new measures: they were filled from words in each measure's name, purpose and sample.

## 1.1.0: the measure library (2026-12-11)

- [ ] Install the 1.1.0 setup over 1.0.1: the Measures tab replaces the Comm Directory tab and holds 4,705 measures (the catalogue's 4,094 and the Comm Directory's, with the measures in both kept once).
- [ ] Open a measure's record and click Article link: the article opens in your own web browser, not in Prism Survey. The same on a Mac.
- [ ] Search by an abbreviation written three ways ("PRCA24", "PRCA-24", "PRCA 24"), then narrow by Category and each filter. A filter list closes on a click outside it.
- [ ] Edit a measure's groups, close and reopen Prism Survey: the change is still there. Use the original groups puts the shipped ones back.
- [ ] From a record, start a blank scale, find it in an article, and import a stored copy that holds several scales: each scale opens at the top of the page, and the several scales are listed to choose from.
- [ ] Choose Communication and open About the Comm Directory: the book's preface shows as before.
- [ ] Import the three text files from Prism Codebook's testing (decision 92) and check the reversals, subscales, total and range.
- [ ] A keyboard and screen reader pass on the Measures tab.

## 1.0.1: the Mac version (2026-12-05)

- [ ] Install the signed .dmg on a Mac with Apple silicon: it opens with no Gatekeeper warning.
- [ ] Import a Word file and a PDF with text, confirm a scale, and build a Word questionnaire on a Mac.
- [ ] A scanned PDF on a Mac says plainly that scanned pages cannot be read yet.
- [ ] Help, Updates on a Mac says the Mac version does not update itself, and makes no connection.
- [ ] Pairing with Prism Reference Manager on a Mac, and the token file (~/Library/Application Support/Prism Survey/reference-manager.token) readable only by its owner.
- [ ] A keyboard and VoiceOver pass on a Mac.

## Phase 1

- [ ] Run **Prism Survey Import Check.bat** on the `Jason` folder of the stored scales and on the folder that holds the three templates. Set each researcher copy beside its original in Word and note any field that differs.
  - The build session ran it on 2026-11-17: all eight named scales, the three templates and the other files in those folders imported with no file left unread. The report lists anything the importer did not place.
- [ ] Open a respondent copy of each format in Word, add enough items to cross a page, and check that the box grid and semantic differential header rows repeat and no row splits.
- [ ] Start the window (**RUN PRISM SURVEY.bat**): make a new scale in each format, switch format and points, import a stored scale, save it to the library and export both copies.
- [ ] Keyboard only: Tab through the confirm form, F8 to the next field marked Check, Ctrl+S to save.
- [ ] A screen reader pass on the confirm form.

## Phase 2

- [ ] Read the CHECK lines in the import check report for the eight stored scales and judge each one. The build session's run on 2026-11-17 reported every worked example of the specification and nothing on Ethnocentrism item 5 or Crisis Knowledge item 6. It also reported two things the specification does not list: Risk Communicated item 4 repeats item 2 word for word, and Anal-Perfectionism item 30 is recoded though its wording runs with the kept items.
- [ ] In the window: fix one finding, keep one as it is, dismiss one with a reason, save, reopen the scale and check the decisions are still there.
- [ ] Export a researcher copy with an open finding and check the "Self-check findings still open" section.
- [ ] Source notes: on one scale, mark a finding "As published…" and "Keep as printed", and on another "Correct it", each with the original's wording and a page. Check the marker beside the item, save and reopen, then export a researcher copy and a respondent copy: the notes print under the scale in the researcher copy only.

## Answers of 2026-11-17

- [ ] Import the Intercultural Perspective Taking Scale: one scale of 20 items with four subscales named as the file's scoring lists them, and each perspective's prompt above items 6, 11 and 16. Export a respondent copy and check the prompts sit above their blocks.
- [ ] Import the Temperament Testing Scale: the bands and the reading guide are under "How to read the scores" and print in the researcher copy under "Reading the scores".
- [ ] In Comm Directory, open "About this directory" and read the preface as it ships.

## Change the context

- [ ] Open a saved scale of yours, choose "Change the context…", and turn it to a new target (physicians to AIs, or one of your own). Check the replaced wording on the side-by-side screen, edit one item, flag one, make the variant, check the self-check, and save it.
- [ ] In the library, check that the variant names its parent. Change an item in the parent and save it, then open the variant: the change is offered, carried only when you choose.
- [ ] Export the variant's researcher copy and check the Adapted variant section and the item map.

## Phase 3

- [ ] Make the answer keys: in the window, tick **Benchmark mode**, then for each article in the three article folders use **Find in an article…**, pick the right candidate (or outline the items), correct every field against the page, and save. Each save writes the article's key.
- [ ] List your article folders in `local-check\benchmark-folders.txt`, one to a line, then run **Prism Survey Benchmark.bat** and read the totals against the targets.
- [ ] In the installed program, use **Find in an article…** on a PDF that closed 0.2.0 if you have one: the window stays open. The build session checked the release program with a made-up PDF whose font names an encoding the PDF library panics on (the one the `pdf.rs` test makes; it is not a file in the repository): 0.2.0 closed, the fixed program went on.
- [ ] Try a phone photo of a printed measure (.jpg) with **Find in an article…**.
- [ ] Check that text recognition works on this computer's Windows language (Settings, Time and language, Language: the OCR language pack).

## Phase 4

- [ ] Make a study of four of your scales in the window (New study, then Add to study beside each), try each option, and export both copies. The build session made one from Homophobia, Crisis Knowledge, Physical Aggression and Sexual Communication on 2026-11-17: Word opened both copies (6 and 8 pages) with each scale on its own page and the References section at the end.
- [ ] Paste a scale with Copy for Word into an open Word document.
- [ ] Turn on Prism Reference Manager's local connections, then use Link and format with Prism Reference Manager on a scale with a source, and approve the pairing in that window.

## Phase 5

- [ ] With a few scales saved, try the search box: a word, a misspelt word, a "quoted phrase", `tag:` and `author:`; then the Tag, Format and Points filters.
- [ ] Choose a tag in the filter and use Rename or merge this tag.

## Phase 6

- [ ] Open Comm Directory, search for a few measures you know, and read their entries against the book.
- [ ] Bring one in each way: find it in its article, import a stored copy, and type it into a blank scale; check the source and tags it brings.
- [ ] Look over the tidied categories (the chapter filter and each entry's categories) and say if any should be named differently.

## Release 0.1.0

The build session built the setup on 2026-11-17, installed it silently into a test folder, opened the window (the interface drew and Comm Directory showed its 509 entries), and uninstalled it. What only a person can check:

- [ ] Run the setup (`app\src-tauri\target\release\bundle\nsis\Prism Survey_0.1.0_x64-setup.exe`) on this computer and, if you can, on a second one: it should install without administrator rights, put Prism Survey in the Start menu, and open the window. Windows warns about an unsigned setup until a signed build is made.
- [ ] In the installed program: open Comm Directory (the add-on ships inside the setup), make a scale, save it, and export it to Word.
- [ ] Double-click a `.pscale` file: it should open in Prism Survey.
- [ ] Uninstall from Windows Settings, Apps: the program goes and your library folder stays.
- [ ] Install again, pair with Prism Reference Manager, and uninstall with "delete the application data" ticked: `settings.json` and `reference-manager.token` go from `%APPDATA%\Prism Survey`, and any add-ons, corrections and answer keys there stay. Without the tick, everything there stays.
