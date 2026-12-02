# Prism Survey 1.0.0

Prism Survey turns a published measure into a correctly scored scale for a Word questionnaire. 1.0.0 follows 0.2.0: the versions numbered 0.2.1 and 0.3.0 in between were never released, and everything in them is here. Check for updates in 0.2.0 offers 1.0.0.

Keep copies of your scale files. What still needs a person to try is listed in [TESTING-TODO.md](../TESTING-TODO.md).

## New since 0.2.0

- **Newer measures in the Comm Directory.** 135 communication measures published since the book, written up from their articles in the book's fields and placed after the book's 509 entries. The window marks each one as newer than the book, with its description and critique as drafts until reviewed. No items are included.
- **The scoring formula check.** A formula with a constant, such as "Score = 24 - Step 1 + Step 2", reverses the items it subtracts only when the constant is right. The self-check reads such formulas (item lists, steps, totals, letters and subscales, and steps written out in words), says when a constant does not fit, shows both score ranges, and offers the right one.
- **Reversals a formula implies.** A stored scale scored by such a formula, with no recode line, now comes in with the subtracted items marked reversed, as the file's own statement, for you to check on the confirm form.
- **Scoring set out in a Word table.** Steps, subscale lists, recode tables and score bands laid out in table rows are read as scoring, and scoring rows under an item grid are no longer taken for items.
- **Items marked only by underlining.** A scoring step such as "Add your scores for the underlined items" or "the items not underlined" now gets the item numbers from the underlining in the Word file, and the confirm form says which numbers were written in. A text copy keeps no underlining, so there you are asked for the numbers.
- **A recode line with its list first,** such as "Items 2, 4 and 6 are reverse scored", is read.

## Fixed since 0.2.0

- Questions before unsaved work is thrown away now wait for your answer; before, they passed without asking.
- A damaged PDF no longer closes the program.
- An update is accepted only if it is exactly the installer of the version it names, on that version's own release, signed for that file; Return to the previous version checks the same.
- A Word file whose text would unpack to more than 200 MB is refused.
- Uninstalling with "delete the application data" ticked also removes the settings and the pairing token.
- Fourteen smaller faults found while the manual was written: status messages, errors labelled in words, layout at high zoom, hint text contrast, Escape in two boxes, a semantic differential with its numbers in one cell, brackets left in a cover letter, and wording in several places.

## Installing

Windows 11, 64-bit. Run `Prism Survey_1.0.0_x64-setup.exe`; it installs for your Windows account only and needs no administrator rights. The `.sha256.txt` file beside it holds its SHA-256. If 0.2.0 is installed, Help, Check for updates offers this version.
