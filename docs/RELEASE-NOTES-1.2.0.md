# Prism Survey 1.2.0

Prism Survey turns a published measure into a correctly scored scale for a Word questionnaire. 1.2.0 adds open questions, and fixes what turned up while the program was used to write two books.

## Check before you print again

- **The questionnaire's title now prints at the top of the respondent copy**, also for questionnaires you made earlier. If the title is a working name that respondents should not see, such as one that names a condition, change it or turn off **Questionnaire title on the respondent copy**. A title that is still "New questionnaire", or the same as the cover letter's heading, is not printed.
- **The time shown for a questionnaire can be longer than before.** Typed questions now count: about seven seconds for a short one, and a minute for one answered in the respondent's own words. If you copied the earlier time into a cover letter or a consent form, look at it again.

## New in 1.2.0

- **Open question.** A new block in a questionnaire: type the question and choose how many lines high its answer box is. A questionnaire that holds one cannot be opened in 1.1.1 or earlier, which say the file is too new; all others still can.
- **Items that must be answered.** The fewest answers that still give a score; the researcher copy says so beside the scoring. Left blank, every item is needed.
- **Item names in the data start with.** "tb_" names the items' columns tb_1, tb_2 and so on, and the names print in the researcher copy.

## Fixed in 1.2.0

- **Find in an article** reads every point label and its number, the paragraph that says how to score, and the instructions, and no longer splits a word after its first capital. Check each field against the page, as always.
- **Change the context** finds plurals that change the word ("library", "libraries"), rewords the instructions too, and gives a new target its capitals in a title.
- **Demographic blocks** show their heading on their card, so two blocks are easy to tell apart. A line of underscores is room to write, and is no longer counted as a question.
- **A new blank scale starts with 10 items**, not 30 or 40. Number of items changes it.
- **Common label sets** use one style of capitals ("Strongly agree"), and the agreement set keeps Anchor set on Agreement.
- **Licence status** says why a typed or imported scale starts as Local only.
- **Shortcuts.** On Windows, an update makes the Start menu and desktop shortcuts when both are missing.

Your scales open as before. What still needs a person to try is listed in [TESTING-TODO.md](../TESTING-TODO.md).

## Installing

- **Windows 11, 64-bit.** Run `Prism Survey_1.2.0_x64-setup.exe`; it installs for your Windows account only and needs no administrator rights. The `.sha256.txt` file beside it holds its SHA-256. If 1.0.0 or later is installed, Help, Check for updates offers this version.
- **Mac with Apple silicon.** Open `Prism-Survey-1.2.0-mac-apple-silicon.dmg`, agree to the licence, and drag Prism Survey into Applications. The `.sha256` file beside it holds its SHA-256. The Mac version does not update itself.
