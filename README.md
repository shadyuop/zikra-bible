# Sirag Bible (سِراج)

Learn the Bible in its original languages. *Sirag* is Arabic for "lamp": "Your word is a lamp to my feet, and a light for my path" (Psalm 119:105). Until alpha 4 it was called Zikra Bible. The app's identifier and its progress files keep that name inside, so that updates install over it and older files can be imported.

An app for computers and Android phones, for learning Biblical Hebrew and New Testament Greek by translating the Bible, with help from Arabic. With **New words** on, it teaches a verse's new words before you translate it; off, it goes straight from verse to verse. On a touch screen, swipe to turn to another verse: to the right in Hebrew, to the left in Greek. Choosing a word says it. The gear opens **Settings**: what stands under each word, what is written over the picture, the translations, and what the cards show. It covers the Old Testament in Hebrew and Aramaic, and the New Testament in Greek (Scrivener's Received Text, which the Van Dyck is close to).

**See it: https://shadyuop.github.io/sirag-bible/**

Created by Shady Sa3id Samuel (شادي سعيد رياض صموئيل).

## Download the alpha

Get it from [Releases](https://github.com/shadyuop/sirag-bible/releases). The Hebrew Old Testament came in alpha 1, and the Greek New Testament in alpha 2. The app is not signed yet, so your computer warns you the first time.

- **Windows 10 or 11**: run the `.exe` file. If Windows says it protected your PC, choose **More info**, then **Run anyway**. If Smart App Control is on, Windows blocks the app completely.
- **Mac**: open the `.dmg` file and drag Sirag Bible to Applications. The first time you open it, macOS blocks it: go to **System Settings → Privacy & Security** and choose **Open Anyway**.
- **Android**: open the `.apk` file on your phone and allow installing from that app. Play Protect may warn you, because the app isn't from Google Play. To move from alpha 2, first save your progress with **Memory → Export**, then remove alpha 2, install the new version and import the file. Later versions install over the one before.

From alpha 3, the app checks the project's website for a newer release when it opens, and offers it when there is one. On a computer it replaces itself and opens again; on Android it downloads the new file. Only this check is automatic: nothing is installed until you choose **Update**.

Pictures and recordings download the first time you open a chapter, so you need the internet then.

## Parts

- `crates/core`: word tracking, review schedule, saved translations. Most tests are here.
- `crates/mcp`: lets Claude read the current verse and save feedback.
- `app`: the screens (Svelte) and the desktop shell (Tauri).
- `data`: the Bible texts, dictionaries and lists of media, built by `python3 tools/build_bible.py` from `reference`; the script describes the two packed files. Edit `related_arabic.json` by hand, then run it again.
- `reference`: downloaded apps and texts, for ideas and source data.

Claude's notes about the learner are Markdown files in the `memory` folder beside the progress file. The version before the last change is kept as `*.previous.md`.

Progress is saved in `study.db`, in `~/Library/Application Support/BibleLanguagesStudy` on a Mac and `%APPDATA%\BibleLanguagesStudy` on Windows.

## Commands

Rust and Bun are in `~/.cargo/bin` and `~/.bun/bin`. Add them to the PATH first:

```bash
export PATH="$HOME/.cargo/bin:$HOME/.bun/bin:$PATH"
```

- Test: `cargo test --workspace`. The download test uses the internet: `cargo test -p study-core downloads -- --ignored`
- Work on the app, with live screen updates: `cd app && bun run tauri dev`
- See the phone design: run `cargo run -p study-core --example dev_api` and, in `app`, `bun run dev`. Then open http://127.0.0.1:1420/phones.html
- Build the Mac app: `cd app && bun run tauri build`
- Build the Claude connection: `cargo build --release -p study-mcp`

- Show "Ask Claude here": put `VITE_ASK_CLAUDE=1` in `app/.env.local` before building. It is off in published versions.
- Publish a version to try:

  1. Commit your changes.
  2. Run `python3 tools/release.py 0.1.0-alpha.3`. It sets the number everywhere, tests, and pushes a tag. GitHub builds the Mac, Windows and Android files in about 20 minutes and makes a draft that only you can see.
  3. Read the draft under [Releases](https://github.com/shadyuop/sirag-bible/releases) and choose **Publish release**. The website then offers its files, and the app offers it as an update.

  The numbers go `0.1.0-alpha.1`, `alpha.2`, … while big parts are missing, then `beta.1`, … while only mistakes are being fixed, then `0.1.0`. The app shows its number at the bottom of every screen. The installers are not signed, so both systems warn before the first start.

## Sources

- Hebrew and Greek texts, parsing, glosses and dictionaries: STEPBible.org, CC BY 4.0.
- Arabic Van Dyck text linked to the Hebrew and Greek: STEPBible.org and Arabic Bible Outreach Ministry, CC BY-SA 4.0. Rearranged here by Hebrew and Greek word; `data/bible.pack` is shared under the same licence.
- Pictures (CC0) and word recordings (CC BY 4.0): Hinneh, https://hinneh.us/. Whole-verse readings: Rabbi Dan Be'eri, CC BY-SA 3.0. Where no one has read a verse, the app joins the word recordings. `data/media.pack` lists every file and its checksum. The app downloads each from hinneh.us when its chapter is first opened, then keeps it in the `media` folder beside the progress file. The app lists the full credits.
- Greek chapter readings: Theodosis Karvounakis, produced by Matthias Müller, https://archive.org/details/acts-19-28, public domain. `data/greek_readings.json` lists them. Verse times: Global Bible Tools.
- Good News Arabic 2025 (الترجمة العربية المشتركة), © 2026 Bible Society in Lebanon, https://ebible.org/arbgn/, **CC BY-NC-ND 4.0**. `data/mushtaraka.pack` holds its words and punctuation unchanged; only the verse numbers follow the Van Dyck. This file isn't covered by the app's licence: don't sell it or anything that includes it, and don't change its text. To use the app otherwise, remove it.
- كتاب الحياة مجانى (Biblica® Open New Arabic Version), © 1988, 1997, 2012 Biblica, Inc.®, https://ebible.org/arbnav/, CC BY-SA 4.0, unchanged, in `data/hayat.pack`. `python3 tools/build_translations.py` builds these files and the English ones below.
- English: World English Bible, https://ebible.org/web/, Berean Standard Bible, https://ebible.org/engbsb/ (`data/bsb.pack`), and King James Version, https://ebible.org/eng-kjv2006/ (`data/kjv.pack`), all public domain. In the United Kingdom, printing the King James Version needs the Crown's permission.
- Literal Standard Version, © 2020 Covenant Press, https://ebible.org/englsv/ (`data/lsv.pack`), and Free Bible Version, © 2018 Dr. Jonathan Gallagher, https://ebible.org/engfbv/ (`data/fbv.pack`), both CC BY-SA 4.0. The words are unchanged; notes, headings and line marks are left out, and a few verse numbers follow the Van Dyck.
- Coptic: Bohairic New Testament, https://ebible.org/copcnt/, with the verses it lacks from Horner's edition, https://ebible.org/copbhc/, both public domain.
- Fonts: Ezra SIL for Hebrew (`app/src/fonts/EzraSIL-Licenses.txt`) and Noto Sans Coptic (`app/src/fonts/NotoSansCoptic-OFL.txt`).
- Review times: FSRS, the `fsrs` crate by Open Spaced Repetition, BSD 3-Clause.
- `data/arabic_words/` holds word-for-word Arabic for the Hebrew, in Van Dyck vocabulary (the whole Old Testament). `RULES.md` there says how it is written; `tools/arabic_words.py` checks it. Claude drafted it from Genesis to Malachi, checked it for missing words and consistent names, and read only samples. No specialist has checked it.
- `data/related_arabic.json` and `app/src/grammar.ts` and `greek.ts` were drafted by Claude and haven't been checked by a specialist.
- The scroll film on the website was made with Google Gemini from our own descriptions (`site/public/scroll`).

## Licence

The code is under the GNU General Public License, version 3 (see `LICENSE`). The Bible texts, recordings, pictures and fonts keep their own licences, listed above.
