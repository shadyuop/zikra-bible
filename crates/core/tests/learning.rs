use serde_json::json;
use study_core::{
    Grade, Kind, Media, Outbox, Progress, Status, Store, Testament, Topic, content, dispatch,
};

const DAY: i64 = 86_400;
/// Verses that modern editions leave out, so nobody has drawn them.
const UNPICTURED: [&str; 16] = [
    "Mat.17.21",
    "Mat.18.11",
    "Mat.23.14",
    "Mrk.7.16",
    "Mrk.9.44",
    "Mrk.9.46",
    "Mrk.11.26",
    "Mrk.15.28",
    "Luk.17.36",
    "Luk.23.17",
    "Act.8.37",
    "Act.15.34",
    "Act.19.41",
    "Act.24.7",
    "Act.28.29",
    "Rom.16.24",
];

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("nested/study.db")).unwrap();
    (dir, store)
}

#[test]
fn the_bible_is_complete_and_consistent() {
    let c = content();
    assert_eq!(c.books.len(), 66);
    let (mut old, mut new) = ((0, 0), (0, 0));
    for (book, number) in c
        .books
        .iter()
        .flat_map(|b| (1..=b.chapters.len() as u32).map(move |n| (b, n)))
    {
        let chapter = c.chapter(&book.id, number).unwrap();
        let outline = &book.chapters[number as usize - 1];
        assert_eq!(chapter.verses.len(), outline.verses as usize);
        let mut used = 0;
        for (i, verse) in chapter.verses.iter().enumerate() {
            assert_eq!(verse.id, format!("{}.{number}.{}", book.id, i + 1));
            assert!(
                !verse.arabic.is_empty()
                    && (verse.scene.is_some() || UNPICTURED.contains(&verse.id.as_str())),
                "{}",
                verse.id
            );
            for word in &verse.words {
                assert!(
                    c.lemma(&word.lemma_id).is_ok(),
                    "{} {}",
                    verse.id,
                    word.text
                );
                let parts: String = word.parts.iter().map(|p| p.text.as_str()).collect();
                assert_eq!(parts, word.text, "{}", verse.id);
                let senses = &c.lemmas[&word.lemma_id].senses;
                assert!(word.sense.is_none_or(|s| s < senses.len()));
                if book.testament == Testament::Old {
                    assert_eq!(word.parts.len(), word.morph.split('/').count());
                    assert!(word.lemma_id.starts_with('H'));
                } else {
                    assert!(word.lemma_id.starts_with('G') && !word.translit.is_empty());
                }
            }
            used += verse.words.len();
        }
        assert_eq!(
            outline.uses.iter().map(|u| u.1 as usize).sum::<usize>(),
            used
        );
        let sum = match book.testament {
            Testament::Old => &mut old,
            Testament::New => &mut new,
        };
        sum.0 += chapter.verses.len();
        sum.1 += used;
    }
    assert_eq!(old, (23_145, 305_482));
    assert_eq!(new, (7_959, 140_567));
    for lemma in c.lemmas.values() {
        assert!(!lemma.glosses.is_empty(), "{}", lemma.id);
        assert!(c.title(&lemma.example.verse).is_ok(), "{}", lemma.id);
        assert!(lemma.family.iter().all(|id| c.lemmas.contains_key(id)));
        assert!(
            lemma
                .hebrew
                .iter()
                .all(|id| id.starts_with('H') && c.lemmas.contains_key(id))
        );
    }
}

#[test]
fn each_hebrew_word_has_arabic() {
    let c = content();
    let verse = c.verse("Gen.1.2").unwrap();
    let literal: Vec<_> = verse
        .words
        .iter()
        .take(2)
        .map(|w| w.literal.as_deref())
        .collect();
    assert_eq!(literal, [Some("وَالأَرْضُ"), Some("كَانَتْ")]);
    for book in &c.books[..39] {
        for number in 1..=book.chapters.len() as u32 {
            for verse in c.chapter(&book.id, number).unwrap().verses {
                assert!(
                    verse.words.iter().all(|w| w.literal.is_some()),
                    "{}",
                    verse.id
                );
            }
        }
    }
    let samuel = c.verse("1Sa.10.24").unwrap();
    assert_eq!(samuel.words[1].literal.as_deref(), Some("صَمُوئِيلُ"));
    // The word lists and cards show it too.
    for lemma in c.lemmas.values().filter(|l| l.id.starts_with('H')) {
        let examples = lemma.senses.iter().map(|s| &s.example);
        assert!(
            examples
                .chain([&lemma.example])
                .all(|e| e.literal.is_some()),
            "{}",
            lemma.id
        );
    }
}

#[test]
fn verses_are_found_by_reference() {
    let c = content();
    assert_eq!(c.title("1Sa.17.4").unwrap(), "1 Samuel 17:4");
    assert_eq!(c.verse("Gen.1.1").unwrap().words.len(), 7);
    // The title of a psalm belongs to verse 1, as in the Van Dyck.
    let psalm = c.verse("Psa.3.1").unwrap();
    assert!(psalm.text().starts_with("מִזְמ֥וֹר") && psalm.arabic.starts_with("مَزْمُورٌ"));
    assert_eq!(c.book(" psalms ").unwrap().id, "Psa");
    assert_eq!(c.book("المزامير").unwrap().id, "Psa");
    // The other Arabic translations stand at the same verses, though one counts as Hebrew Bibles do.
    assert!(
        psalm.others["mushtaraka"].starts_with("مزمورٌ")
            && psalm.others["hayat"].starts_with("مَزْمُورٌ")
    );
    let malachi = c.verse("Mal.4.5").unwrap();
    assert!(
        malachi.others["mushtaraka"].contains("إيليَّا") && malachi.others["hayat"].contains("إِيلِيَّا")
    );
    for english in ["bsb", "kjv", "lsv", "fbv"] {
        assert!(malachi.others[english].contains("Elijah"), "{english}");
        assert!(
            c.verse("3Jn.1.15").unwrap().others[english].contains("eace"),
            "{english}"
        );
    }
    for book in &c.books {
        for number in 1..=book.chapters.len() as u32 {
            let chapter = c.chapter(&book.id, number).unwrap();
            assert!(
                chapter
                    .verses
                    .iter()
                    .all(|v| ["mushtaraka", "hayat", "kjv", "lsv"]
                        .iter()
                        .all(|name| !v.others[*name].is_empty())),
                "{} {number}",
                book.id
            );
        }
    }
    for wrong in [
        "Gen.1.32", "Gen.51.1", "Gen.0.1", "Gen.1.0", "Mat.1.26", "gen.1.1", "Gen.1", "", "Gen.1.x",
    ] {
        assert!(c.verse(wrong).is_err(), "{wrong}");
    }
}

#[test]
fn greek_verses_have_what_their_screens_need() {
    let c = content();
    let verse = c.verse("Jhn.1.1").unwrap();
    assert!(verse.text().starts_with("Ἐν ἀρχῇ ἦν ὁ λόγος,"));
    assert!(verse.arabic.starts_with("فِي الْبَدْءِ كَانَ الْكَلِمَةُ"));
    let word = &verse.words[4];
    assert_eq!(
        (word.translit.as_str(), word.morph.as_str()),
        ("lóghos", "N-NSM")
    );
    assert_eq!(word.arabic.as_deref(), Some("الْكَلِمَةُ،"));
    // The word it most often translates in the Greek Old Testament: דָּבָר.
    assert_eq!(c.lemma(&word.lemma_id).unwrap().hebrew[0], "H1697");
    let reading = &verse.readings[0];
    assert!(reading.start < reading.end);
    // The Received Text has "Son" where modern editions have "God".
    let differing = c.verse("Jhn.1.18").unwrap();
    assert!(differing.words.iter().any(|w| {
        w.text == "υἱός"
            && w.modern
                .as_ref()
                .is_some_and(|m| m.gloss.as_deref() == Some("God"))
    }));
    // A verse that modern editions leave out, and the end of a letter without its later note.
    assert!(c.verse("Act.8.37").unwrap().words.len() > 15);
    // Words stand in the verse where the Van Dyck has them, not where Greek editions number them.
    let moved = c.verse("2Co.13.13").unwrap();
    assert!(moved.text().starts_with("Ἀσπάζονται") && moved.english.starts_with("All the saints"));
    assert!(moved.coptic.starts_with("ⲥⲉϣⲓⲛⲓ") && moved.arabic.starts_with("يُسَ"));
    assert!(c.verse("1Co.16.24").unwrap().text().ends_with("ἀμήν"));
}

#[test]
fn new_words_shrink_as_words_are_met() {
    let (_dir, s) = store();
    let ids = |v| {
        s.new_words(v)
            .unwrap()
            .iter()
            .map(|l| l.id.as_str())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        ids("Gen.1.1"),
        ["H7225", "H1254A", "H0430", "H0853", "H8064", "H0776"]
    );
    s.set_status("H0430", Status::Learning, 0).unwrap();
    s.set_status("H0776", Status::Known, 0).unwrap();
    assert_eq!(ids("Gen.1.1"), ["H7225", "H1254A", "H0853", "H8064"]);
    assert!(!ids("Gen.1.2").contains(&"H0430"));
    s.set_status("H0430", Status::New, 0).unwrap();
    assert!(ids("Gen.1.1").contains(&"H0430"));
}

#[test]
fn a_word_becomes_known_through_reviews() {
    let (_dir, s) = store();
    s.set_status("H0216", Status::Learning, 0).unwrap();
    assert!(s.due(599).unwrap().is_empty());
    let mut now = 600;
    for _ in 0..7 {
        assert_eq!(s.due(now).unwrap().len(), 1);
        now = s.grade("H0216", Grade::Good, now).unwrap().due_at;
    }
    assert_eq!(s.statuses().unwrap()["H0216"], Status::Known);
    s.grade("H0216", Grade::Again, now).unwrap();
    assert_eq!(s.statuses().unwrap()["H0216"], Status::Learning);
}

#[test]
fn a_new_word_can_be_answered_on_its_card() {
    let (_dir, s) = store();
    let waits = s.waits("G3056", 0).unwrap();
    assert_eq!(waits[..3], [600; 3]);
    assert!(waits[3] > DAY);
    assert!(!s.statuses().unwrap().contains_key("G3056"));
    let card = s.grade("G3056", Grade::Good, 0).unwrap();
    assert_eq!(card.due_at, 600);
    assert_eq!(s.statuses().unwrap()["G3056"], Status::Learning);
    assert_eq!(s.due(600).unwrap()[0].card, card);
}

#[test]
fn stats_count_every_word_once() {
    let (_dir, s) = store();
    s.set_status("H0216", Status::Learning, 0).unwrap();
    s.set_status("H0430", Status::Known, 0).unwrap();
    let stats = s.stats(DAY).unwrap();
    assert_eq!(
        stats.new + stats.learning + stats.known,
        content()
            .lemmas
            .values()
            .filter(|l| l.is_vocabulary())
            .count()
    );
    assert_eq!((stats.learning, stats.known, stats.due), (1, 1, 1));
    assert_eq!(stats.next_due_at, Some(30 * DAY));
}

#[test]
fn feedback_stays_with_the_attempt_it_was_given_for() {
    let (_dir, s) = store();
    let first = s.save_attempt("Gen.1.1", " In the beginning ", 1).unwrap();
    assert_eq!(first.text, "In the beginning");
    s.add_feedback(first.id, "Good start.", 2).unwrap();
    assert_eq!(
        s.save_attempt("Gen.1.1", "In the beginning", 3)
            .unwrap()
            .feedback
            .len(),
        1
    );
    assert!(
        s.save_attempt("Gen.1.1", "In the beginning God created", 4)
            .unwrap()
            .feedback
            .is_empty()
    );
    assert!(s.latest_attempt("Gen.1.2").unwrap().is_none());
}

#[test]
fn bad_input_is_refused() {
    let (_dir, mut s) = store();
    assert!(s.set_status("H9999", Status::Known, 0).is_err());
    assert!(s.grade("H9999", Grade::Good, 0).is_err());
    assert!(s.waits("H9999", 0).is_err());
    assert!(s.set_current_verse("Gen.1.32").is_err());
    assert!(s.save_attempt("Gen.1.1", "  ", 0).is_err());
    assert!(s.add_feedback(7, "x", 0).is_err());
    assert!(dispatch(&mut s, json!({"cmd": "nonsense"})).is_err());
}

#[test]
fn progress_survives_reopening_and_is_shared() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("study.db");
    let mut app = Store::open(&path).unwrap();
    let claude = Store::open(&path).unwrap();
    dispatch(&mut app, json!({"cmd": "set_verse", "verse": "Gen.1.3"})).unwrap();
    let attempt = app
        .save_attempt("Gen.1.3", "Let there be light", 1)
        .unwrap();
    assert_eq!(claude.current_verse().unwrap(), "Gen.1.3");
    claude
        .add_feedback(attempt.id, "Yes: a wish, not a statement.", 2)
        .unwrap();
    drop(app);
    assert_eq!(
        Store::open(&path)
            .unwrap()
            .latest_attempt("Gen.1.3")
            .unwrap()
            .unwrap()
            .feedback
            .len(),
        1
    );
}

#[test]
fn a_question_carries_the_verse_the_attempt_and_the_rules() {
    let (_dir, s) = store();
    let bare = study_core::question(&s, "Gen.1.1", " ").unwrap();
    for word in &content().verse("Gen.1.1").unwrap().words {
        assert!(bare.contains(&word.text));
    }
    assert!(bare.contains(&content().verse("Gen.1.1").unwrap().arabic));
    assert!(bare.contains("check my translation"));
    assert!(!bare.contains("The learner's translation"));
    s.save_attempt("Gen.1.1", "God made", 1).unwrap();
    let full = study_core::question(&s, "Gen.1.1", "Why is the verb first?").unwrap();
    assert!(full.contains("God made") && full.ends_with("Why is the verb first?"));
    assert!(full.starts_with(study_core::TUTOR_RULES));
}

#[test]
fn claude_reads_and_updates_the_notes_about_the_learner() {
    let (_dir, s) = store();
    s.set_status("H8064", Status::Learning, 0).unwrap();
    s.grade("H8064", Grade::Again, DAY).unwrap();
    s.memory
        .save(Topic::Grammar, "", "- mixes up wayyiqtol")
        .unwrap();
    let prompt = study_core::question(&s, "Gen.1.2", "").unwrap();
    assert!(prompt.contains("- mixes up wayyiqtol"));
    assert!(prompt.contains(&format!("{} (1×)", content().lemma("H8064").unwrap().lemma)));

    let shown = s.memory.notes().unwrap();
    let reply = "أحسنت!\n\n<memory topic=\"strengths\">\n- يعرف بنية الجملة (1:2)\n</memory>\n<memory topic=\"grammar\">\n- understands wayyiqtol now (1:3)\n</memory>";
    let answer = s.memory.take_updates(&shown, reply);
    assert_eq!(answer.text, "أحسنت!");
    assert_eq!(answer.updated, [Topic::Strengths, Topic::Grammar]);
    assert_eq!(answer.problem, None);
    assert_eq!(
        s.memory.notes().unwrap()[2].text,
        "- understands wayyiqtol now (1:3)"
    );
    let previous = std::fs::read_to_string(s.memory.dir().join("grammar.previous.md")).unwrap();
    assert_eq!(previous, "- mixes up wayyiqtol\n");
}

#[test]
fn memory_updates_never_lose_the_answer_or_the_learners_edits() {
    let (_dir, s) = store();
    let shown = s.memory.notes().unwrap();
    s.memory.save(Topic::Weaknesses, "", "my own note").unwrap();
    let update = |reply: &str| s.memory.take_updates(&shown, reply);

    let edited = update("Good.<memory topic=\"weaknesses\">- x</memory>");
    assert_eq!((edited.text.as_str(), edited.updated.len()), ("Good.", 0));
    assert!(edited.problem.is_some());
    assert_eq!(s.memory.notes().unwrap()[1].text, "my own note");

    for broken in [
        "Good.<memory topic=\"grammar\">- cut off",
        "Good.<memory topic=\"../study\">- x</memory>",
        "Good.<memory topic=\"grammar</memory>",
    ] {
        let answer = update(broken);
        assert_eq!(answer.text, "Good.", "{broken}");
        assert!(
            answer.updated.is_empty() && answer.problem.is_some(),
            "{broken}"
        );
    }
    assert_eq!(update("Just an answer.").problem, None);
    assert!(
        s.memory
            .save(Topic::Grammar, "", &"x".repeat(6001))
            .is_err()
    );
}

#[test]
fn a_pasted_reply_is_saved_with_the_translation_and_the_notes() {
    let (_dir, s) = store();
    let verse = "Jhn.1.1";
    s.memory
        .save(Topic::Weaknesses, "", "- the article")
        .unwrap();
    s.save_attempt(verse, "في البدء كان الكلمة", 1).unwrap();
    let question = s.copy_question(verse, "").unwrap();
    assert!(
        s.take_reply(verse, &question, 2).is_err(),
        "the question itself"
    );
    assert!(s.take_reply(verse, "  ", 2).is_err());
    assert_eq!(s.memory.notes().unwrap()[1].text, "- the article");

    let reply = |note: &str| {
        format!(
            "أحسنت!\n\n```xml\n<memory topic=\"weaknesses\">\n{note}\n</memory>\n<memory topic=\"grammar\">\n- λόγος\n</memory>\n```\n"
        )
    };
    let first = s.take_reply(verse, &reply("- word order"), 2).unwrap();
    assert_eq!((first.text.as_str(), first.problem), ("أحسنت!", None));
    assert_eq!(s.memory.notes().unwrap()[1].text, "- word order");
    // The same reply again adds nothing, and the conversation can go on.
    s.take_reply(verse, &reply("- word order"), 3).unwrap();
    let next = s.take_reply(verse, &reply("- cases"), 4).unwrap();
    assert_eq!(next.updated, [Topic::Weaknesses]);
    let saved = s.latest_attempt(verse).unwrap().unwrap().feedback;
    assert_eq!(saved.len(), 1);

    // What the learner wrote since then is kept.
    s.memory.save(Topic::Weaknesses, "- cases", "mine").unwrap();
    let late = s.take_reply(verse, &reply("- late"), 5).unwrap();
    assert!(late.problem.is_some());
    assert_eq!(s.memory.notes().unwrap()[1].text, "mine");
    // Without a translation, the answer is still shown.
    let alone = s.take_reply("Jhn.1.2", "Use the article.", 6).unwrap();
    assert_eq!(alone.text, "Use the article.");

    // Separate blocks, and code that belongs to the answer.
    let blocks = "```\nλόγος\n```\nGood.\n```\n<memory topic=\"strengths\">- a</memory>\n```\n```\n<memory topic=\"grammar\">- b</memory>\n```";
    let answer = s.take_reply(verse, blocks, 7).unwrap();
    assert_eq!(answer.text, "```\nλόγος\n```\nGood.");
}

#[test]
fn names_are_not_vocabulary() {
    let (_dir, s) = store();
    let names = s.new_words("Gen.5.3").unwrap();
    assert!(names.iter().all(|l| l.kind != Kind::Name));
    let notes = study_core::verse_notes(&s, "Gen.5.6").unwrap();
    assert!(notes.contains("| name"), "{notes}");
}

#[test]
fn progress_from_the_genesis_1_version_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("study.db");
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch(
            "CREATE TABLE words (lemma_id TEXT PRIMARY KEY, ease REAL NOT NULL, interval_days INTEGER NOT NULL, due_at INTEGER NOT NULL);
             CREATE TABLE reviews (id INTEGER PRIMARY KEY, lemma_id TEXT NOT NULL, grade TEXT NOT NULL, reviewed_at INTEGER NOT NULL);
             CREATE TABLE attempts (id INTEGER PRIMARY KEY, verse INTEGER NOT NULL, text TEXT NOT NULL, created_at INTEGER NOT NULL);
             CREATE TABLE feedback (id INTEGER PRIMARY KEY, attempt_id INTEGER NOT NULL REFERENCES attempts(id), text TEXT NOT NULL, created_at INTEGER NOT NULL);
             CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
             INSERT INTO words VALUES ('H6213', 2.5, 1, 100), ('H0430', 2.5, 30, 100), ('H0216', 2.5, 0, 100);
             INSERT INTO attempts VALUES (1, 2, 'my words', 5);
             INSERT INTO feedback VALUES (1, 1, 'good', 6);
             INSERT INTO settings VALUES ('verse', '2');",
        )
        .unwrap();
    for _ in 0..2 {
        let s = Store::open(&path).unwrap();
        assert_eq!(s.current_verse().unwrap(), "Gen.1.2");
        let attempt = s.latest_attempt("Gen.1.2").unwrap().unwrap();
        assert_eq!(
            (attempt.text.as_str(), attempt.feedback.len()),
            ("my words", 1)
        );
        assert_eq!(s.due(100).unwrap().len(), 3);
        assert_eq!(s.statuses().unwrap()["H0430"], Status::Known);
        assert_eq!(s.statuses().unwrap()["H0216"], Status::Learning);
        assert_eq!(s.statuses().unwrap()["H6213A"], Status::Learning);
        assert_eq!(s.translated().unwrap(), ["Gen.1.2"]);
        assert!(s.chapters_met().unwrap()["Gen"][0] > 0.0);
    }
}

#[test]
fn media_requests_cannot_reach_other_files() {
    let dir = tempfile::tempdir().unwrap();
    let media = Media::beside(&dir.path().join("study.db")).unwrap();
    std::fs::write(dir.path().join("study.db"), "secret").unwrap();
    for name in ["../study.db", "/etc/hosts", "", "unknown.mp3"] {
        assert!(media.read(name).is_err(), "{name}");
    }
    let listed = &content().chapter("Gen", 1).unwrap().media()[0];
    std::fs::write(dir.path().join("media").join(listed), "kept").unwrap();
    assert_eq!(media.read(listed).unwrap(), b"kept");
    assert_eq!(media.read_part(listed, 1, 2).unwrap(), b"ep");
    assert_eq!(media.read_part(listed, 2, 90).unwrap(), b"pt");
    assert!(
        media.read_part(listed, 2, 1).is_err() && media.read_part("../study.db", 0, 3).is_err()
    );
}

/// cargo test -p study-core downloads -- --ignored
#[test]
#[ignore = "uses the internet"]
fn media_downloads_are_checked_and_kept() {
    let dir = tempfile::tempdir().unwrap();
    let media = Media::beside(&dir.path().join("study.db")).unwrap();
    let verse = content().verse("Gen.50.26").unwrap();
    for file in [&verse.scene.as_ref().unwrap().file, &verse.readings[0].file] {
        assert!(media.read(file).unwrap().len() > 10_000);
        assert!(dir.path().join("media").join(file).exists());
    }
    // A Greek reading holds a whole chapter. One verse of it doesn't wait for the rest.
    let chapter = &content().verse("Luk.1.7").unwrap().readings[0].file;
    assert_eq!(media.read_part(chapter, 0, 2).unwrap(), b"ID3");
    assert_eq!(
        media
            .read_part(chapter, 1_000_000, 1_099_999)
            .unwrap()
            .len(),
        100_000
    );
    assert!(!dir.path().join("media").join(chapter).exists());
}

#[test]
fn a_word_with_several_meanings_says_which_one_it_has() {
    let spirit = content().lemma("H7307").unwrap();
    assert!(spirit.senses.len() > 2);
    assert!(spirit.senses.windows(2).all(|s| s[0].count >= s[1].count));
    for (i, sense) in spirit.senses.iter().enumerate() {
        let verse = content().verse(&sense.example.verse).unwrap();
        let here = |w: &study_core::Word| w.lemma_id == "H7307" && w.sense == Some(i);
        assert!(verse.words.iter().any(here), "{}", sense.meaning);
    }
    let (_dir, s) = store();
    let notes = study_core::verse_notes(&s, "Gen.8.1").unwrap();
    assert!(notes.contains("(here: breath, wind)"), "{notes}");
}

#[test]
fn progress_moves_to_another_device_in_one_file() {
    let (_dir, old) = store();
    old.set_status("H8064", Status::Learning, 0).unwrap();
    old.set_status("G3056", Status::Known, 5).unwrap();
    old.grade("H8064", Grade::Hard, DAY).unwrap();
    old.grade("G3056", Grade::Again, 2 * DAY).unwrap();
    for (text, at) in [("In the beginning", 1), ("In the beginning God", 2)] {
        let id = old.save_attempt("Gen.1.1", text, at).unwrap().id;
        old.add_feedback(id, "أحسنت", at).unwrap();
    }
    old.set_current_verse("Jhn.1.1").unwrap();
    old.memory
        .save(Topic::Grammar, "", "- mixes up cases")
        .unwrap();
    let file = old.export(9).unwrap();
    let parsed = Progress::parse(&file).unwrap();
    let summary = parsed.summary();
    assert_eq!(
        (summary.learning, summary.known, summary.reviews),
        (2, 0, 2)
    );
    assert_eq!(
        (summary.translations, summary.notes, summary.saved_at),
        (2, 1, 9)
    );

    let (dir, new) = store();
    new.set_status("H6213A", Status::Known, 0).unwrap();
    new.memory
        .save(Topic::Strengths, "", "- reads well")
        .unwrap();
    let before = new.import(&parsed, 10).unwrap();
    assert_eq!(new.export(9).unwrap(), file);
    assert_eq!(new.most_forgotten().unwrap().len(), 1);

    // The progress from before is kept, and can be taken back.
    let backups: Vec<_> = std::fs::read_dir(dir.path().join("nested/backups"))
        .unwrap()
        .map(|f| std::fs::read_to_string(f.unwrap().path()).unwrap())
        .collect();
    assert_eq!(backups, [before.as_str()]);
    new.import(&Progress::parse(&before).unwrap(), 10).unwrap();
    assert_eq!(new.export(10).unwrap(), before);
}

#[test]
fn a_damaged_progress_file_is_refused_and_a_failed_import_changes_nothing() {
    let (_dir, s) = store();
    s.set_status("H8064", Status::Known, 0).unwrap();
    s.memory.save(Topic::Strengths, "", "mine").unwrap();
    let file = s.export(1).unwrap();
    for (from, to) in [
        ("zikra_bible\": 1", "zikra_bible\": 2"),
        ("zikra_bible", "other"),
        ("H8064", "H99999"),
        ("Gen.1.1", "Gen.99.1"),
        ("30.0", "-1"),
        ("\"due_at\": 2592000", "\"due_at\": -5"),
        ("\"topic\": \"weaknesses\"", "\"topic\": \"grammar\""),
        ("{", "["),
    ] {
        assert!(file.contains(from), "{from}");
        assert!(
            Progress::parse(&file.replacen(from, to, 1)).is_err(),
            "{to}"
        );
    }
    // The last note is too long, which only shows after the others are written.
    let mut long: serde_json::Value = serde_json::from_str(&file).unwrap();
    long["words"] = json!([]);
    long["notes"][0]["text"] = json!("theirs");
    long["notes"][2]["text"] = json!("x".repeat(7000));
    assert!(
        s.import(&Progress::parse(&long.to_string()).unwrap(), 2)
            .is_err()
    );
    assert_eq!(s.export(1).unwrap(), file);
}

/// A feedback form on this computer that gives these statuses in turn, and returns what it was sent.
fn form(statuses: Vec<&'static str>) -> (String, std::thread::JoinHandle<Vec<String>>) {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/formResponse", listener.local_addr().unwrap());
    let thread = std::thread::spawn(move || {
        let answer = |status: &str| {
            let (mut stream, _) = listener.accept().unwrap();
            let (mut got, mut buffer) = (String::new(), [0; 4096]);
            loop {
                let n = stream.read(&mut buffer).unwrap();
                got += std::str::from_utf8(&buffer[..n]).unwrap();
                let Some((head, body)) = got.split_once("\r\n\r\n") else {
                    continue;
                };
                let length = head.to_lowercase();
                let length = length.split_once("content-length: ").unwrap().1;
                if body.len() == length.lines().next().unwrap().parse::<usize>().unwrap() {
                    break;
                }
            }
            write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            )
            .unwrap();
            got.split_once("\r\n\r\n").unwrap().1.to_string()
        };
        statuses.into_iter().map(answer).collect()
    });
    (url, thread)
}

#[test]
fn feedback_waits_until_the_form_takes_it() {
    let (_dir, mut s) = store();
    let mut keep = |text: &str| {
        let request = json!({"cmd": "keep_message", "text": text, "name": "", "version": "1", "device": "Mac"});
        dispatch(&mut s, request)
    };
    assert!(keep("  ").is_err());
    keep("أول & رسالة").unwrap();
    keep("second").unwrap();
    let s = std::sync::Mutex::new(s);

    // Nothing answers, as without internet.
    assert_eq!(Outbox::new("http://127.0.0.1:9/").send(&s).unwrap(), 2);

    // The form refuses the first and takes the second, then takes the first.
    let (url, sent) = form(vec!["400 Bad Request", "200 OK", "200 OK"]);
    let outbox = Outbox::new(url);
    assert_eq!(outbox.send(&s).unwrap(), 1);
    assert_eq!(
        s.lock().unwrap().waiting_messages().unwrap()[0].1.text,
        "أول & رسالة"
    );
    assert_eq!(outbox.send(&s).unwrap(), 0);
    assert_eq!(outbox.send(&s).unwrap(), 0);
    let sent = sent.join().unwrap();
    assert!(sent[1].contains("entry.2066948191=second"));
    assert!(sent[2].contains("%26") && sent[2].contains("entry.657288317=Mac"));
}
