use serde_json::json;
use study_core::{
    Grade, Kind, Media, Status, Store, Topic, content, dispatch, question_with_memory,
};

const DAY: i64 = 86_400;

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("nested/study.db")).unwrap();
    (dir, store)
}

#[test]
fn the_old_testament_is_complete_and_consistent() {
    let c = content();
    assert_eq!(c.books.len(), 39);
    let (mut verses, mut words) = (0, 0);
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
                !verse.arabic.is_empty() && verse.scene.is_some(),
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
                assert_eq!(word.parts.len(), word.morph.split('/').count());
            }
            used += verse.words.len();
        }
        assert_eq!(
            outline.uses.iter().map(|u| u.1 as usize).sum::<usize>(),
            used
        );
        verses += chapter.verses.len();
        words += used;
    }
    assert_eq!((verses, words), (23_145, 305_482));
    for lemma in c.lemmas.values() {
        assert!(!lemma.glosses.is_empty(), "{}", lemma.id);
        assert!(c.title(&lemma.example.verse).is_ok(), "{}", lemma.id);
        assert!(lemma.family.iter().all(|id| c.lemmas.contains_key(id)));
    }
}

#[test]
fn verses_are_found_by_reference() {
    let c = content();
    assert_eq!(c.title("1Sa.17.4").unwrap(), "1 Samuel 17:4");
    assert_eq!(c.verse("Gen.1.1").unwrap().words.len(), 7);
    // The title of a psalm belongs to verse 1, as in the Van Dyck.
    let psalm = c.verse("Psa.3.1").unwrap();
    assert!(psalm.hebrew().starts_with("מִזְמ֥וֹר") && psalm.arabic.starts_with("مَزْمُورٌ"));
    assert_eq!(c.book(" psalms ").unwrap().id, "Psa");
    assert_eq!(c.book("المزامير").unwrap().id, "Psa");
    for wrong in [
        "Gen.1.32", "Gen.51.1", "Gen.0.1", "Gen.1.0", "Mat.1.1", "gen.1.1", "Gen.1", "", "Gen.1.x",
    ] {
        assert!(c.verse(wrong).is_err(), "{wrong}");
    }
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
    let (_dir, mut s) = store();
    s.set_status("H0216", Status::Learning, 0).unwrap();
    assert!(s.due(599).unwrap().is_empty());
    let mut now = 600;
    for _ in 0..5 {
        assert_eq!(s.due(now).unwrap().len(), 1);
        now = s.grade("H0216", Grade::Good, now).unwrap().due_at;
    }
    assert_eq!(s.statuses().unwrap()["H0216"], Status::Known);
    s.grade("H0216", Grade::Again, now).unwrap();
    assert_eq!(s.statuses().unwrap()["H0216"], Status::Learning);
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
    assert!(s.grade("H0216", Grade::Good, 0).is_err());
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
    let (_dir, mut s) = store();
    s.set_status("H8064", Status::Learning, 0).unwrap();
    s.grade("H8064", Grade::Again, DAY).unwrap();
    s.memory
        .save(Topic::Grammar, "", "- mixes up wayyiqtol")
        .unwrap();
    let prompt = question_with_memory(&s, "Gen.1.2", "").unwrap();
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
             INSERT INTO words VALUES ('H6213', 2.5, 1, 100), ('H0430', 2.5, 30, 100);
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
        assert_eq!(s.due(100).unwrap().len(), 2);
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
