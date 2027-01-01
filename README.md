# Zikra Bible (ذكرى)

Learn the Bible in its original languages. *Zikra* is Arabic for "remembrance", from the same root as Hebrew זָכַר, "to remember".

A desktop app for learning Biblical Hebrew by translating it, with help from related Arabic words. It covers the whole Old Testament, including its Aramaic parts.

## Download the alpha

Get it from [Releases](https://github.com/shadyuop/zikra-bible/releases). The Hebrew Old Testament is ready; the Greek New Testament is next. The app is not signed yet, so your computer warns you the first time.

- **Windows 10 or 11**: run the `.exe` file. If Windows says it protected your PC, choose **More info**, then **Run anyway**. If Smart App Control is on, Windows blocks the app completely.
- **Mac**: open the `.dmg` file and drag Zikra Bible to Applications. The first time you open it, macOS blocks it: go to **System Settings → Privacy & Security** and choose **Open Anyway**.

Pictures and recordings download the first time you open a chapter, so you need the internet then.

## Parts

- `crates/core`: word tracking, review schedule, saved translations. Most tests are here.
- `crates/mcp`: lets Claude read the current verse and save feedback.
- `app`: the screens (Svelte) and the desktop shell (Tauri).
- `data`: the Old Testament, built by `python3 tools/build_bible.py` from `reference`; the script describes the two packed files. Edit `related_arabic.json` by hand, then run it again.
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
- Publish installers: push a tag such as `v0.1.0-alpha.1`. GitHub builds them for Mac and Windows and makes a draft release. They are not signed, so both systems warn before the first start.

## Sources

- Hebrew text, parsing, glosses and dictionary: STEPBible.org, CC BY 4.0.
- Arabic Van Dyck text linked to the Hebrew: STEPBible.org and Arabic Bible Outreach Ministry, CC BY-SA 4.0. Rearranged here by Hebrew word; `data/bible.pack` is shared under the same licence.
- Pictures (CC0) and word recordings (CC BY 4.0): Hinneh, https://hinneh.us/. Whole-verse readings: Rabbi Dan Be'eri, CC BY-SA 3.0. Where no one has read a verse, the app joins the word recordings. `data/media.pack` lists every file and its checksum. The app downloads each from hinneh.us when its chapter is first opened, then keeps it in the `media` folder beside the progress file. The app lists the full credits.
- Hebrew font: Ezra SIL, see `app/src/fonts/EzraSIL-Licenses.txt`.
- `data/related_arabic.json` and `app/src/grammar.ts` were drafted by Claude and haven't been checked by a specialist.

## Licence

The code is under the GNU General Public License, version 3 (see `LICENSE`). The Bible texts, recordings, pictures and fonts keep their own licences, listed above.
