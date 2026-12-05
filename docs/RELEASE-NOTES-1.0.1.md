# Prism Survey 1.0.1

Prism Survey turns a published measure into a correctly scored scale for a Word questionnaire. 1.0.1 adds a Mac version. Nothing changes on Windows: if 1.0.0 works for you, you can stay on it.

## New in 1.0.1

- **A Mac version, for Macs with Apple silicon** (M1 and later). It is signed with an Apple Developer ID and notarized by Apple, so it opens without a warning.
- **On a Mac, updates come from the releases page.** Help, Updates says so and makes no connection: the update feed and its signed setup are for Windows.
- **On a Mac, scanned pages cannot be read yet.** Reading a PDF page that has no text in it (a scan) uses the text recogniser built into Windows. Word files, PDFs with text, and typed or pasted text all work as on Windows.
- On a Mac, Prism Survey keeps its settings in `~/Library/Application Support/Prism Survey`. The token that pairs it with Prism Reference Manager is kept there in a file that only your account can read (Windows seals it with your Windows sign-in instead).

What still needs a person to try is listed in [TESTING-TODO.md](../TESTING-TODO.md). The Mac version has been built and checked by its tests on a Mac, but not yet tried by a person on a Mac.

## Installing

- **Windows 11, 64-bit.** Run `Prism Survey_1.0.1_x64-setup.exe`; it installs for your Windows account only and needs no administrator rights. The `.sha256.txt` file beside it holds its SHA-256. If 1.0.0 is installed, Help, Check for updates offers this version.
- **Mac with Apple silicon.** Open `Prism-Survey-1.0.1-mac-apple-silicon.dmg`, agree to the licence, and drag Prism Survey into Applications. The `.sha256` file beside it holds its SHA-256.
