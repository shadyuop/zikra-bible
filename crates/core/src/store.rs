use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::Duration,
};

use fsrs::MemoryState;
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};

use crate::{
    Answer, Lemma, Memory, Note, Result, TUTOR_RULES, content,
    schedule::{Card, Grade},
};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS words (
    lemma_id       TEXT PRIMARY KEY,
    due_at         INTEGER NOT NULL,
    stability      REAL,
    stability_fast REAL,
    difficulty     REAL,
    recalls_left   INTEGER NOT NULL,
    reviewed_at    INTEGER
);
CREATE TABLE IF NOT EXISTS reviews (
    id          INTEGER PRIMARY KEY,
    lemma_id    TEXT NOT NULL,
    grade       TEXT NOT NULL,
    reviewed_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS attempts (
    id         INTEGER PRIMARY KEY,
    verse_id   TEXT NOT NULL,
    text       TEXT NOT NULL,
    created_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS feedback (
    id         INTEGER PRIMARY KEY,
    attempt_id INTEGER NOT NULL REFERENCES attempts(id),
    text       TEXT NOT NULL,
    created_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS messages (
    id         INTEGER PRIMARY KEY,
    text       TEXT NOT NULL,
    name       TEXT NOT NULL,
    version    TEXT NOT NULL,
    device     TEXT NOT NULL,
    created_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);";

/// Version 1: verses are references such as "Gen.1.2". Before, they were numbers in Genesis 1,
/// and two words had other ids.
const TO_VERSION_1: &str = "
ALTER TABLE attempts ADD COLUMN verse_id TEXT NOT NULL DEFAULT '';
UPDATE attempts SET verse_id = 'Gen.1.' || verse;
ALTER TABLE attempts DROP COLUMN verse;
UPDATE settings SET value = 'Gen.1.' || value WHERE key = 'verse';
UPDATE OR REPLACE words SET lemma_id = 'H6213A' WHERE lemma_id = 'H6213';
UPDATE OR REPLACE words SET lemma_id = 'H8577B' WHERE lemma_id = 'H8577';
UPDATE reviews SET lemma_id = 'H6213A' WHERE lemma_id = 'H6213';
UPDATE reviews SET lemma_id = 'H8577B' WHERE lemma_id = 'H8577';";

/// Version 2: FSRS schedules the words instead of SM-2. A word keeps the wait it had.
const TO_VERSION_2: &str = "
ALTER TABLE words ADD COLUMN stability REAL;
ALTER TABLE words ADD COLUMN stability_fast REAL;
ALTER TABLE words ADD COLUMN difficulty REAL;
ALTER TABLE words ADD COLUMN recalls_left INTEGER NOT NULL DEFAULT 0;
ALTER TABLE words ADD COLUMN reviewed_at INTEGER;
UPDATE words SET stability = interval_days, stability_fast = interval_days, difficulty = 5,
    reviewed_at = due_at - interval_days * 86400 WHERE interval_days > 0;
UPDATE words SET recalls_left = iif(lemma_id IN (SELECT lemma_id FROM reviews), 1, 3) WHERE interval_days = 0;
ALTER TABLE words DROP COLUMN ease;
ALTER TABLE words DROP COLUMN interval_days;";

/// A card's columns, as `card` reads them.
const CARD: &str = "due_at, stability, stability_fast, difficulty, recalls_left, reviewed_at";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    New,
    Learning,
    Known,
}

#[derive(Debug, Serialize)]
pub struct Attempt {
    pub id: i64,
    pub verse: String,
    pub text: String,
    pub created_at: i64,
    pub feedback: Vec<Feedback>,
}

#[derive(Debug, Serialize)]
pub struct Feedback {
    pub text: String,
    pub created_at: i64,
}

#[derive(Debug, Serialize)]
pub struct DueWord {
    pub lemma: &'static Lemma,
    pub card: Card,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Stats {
    pub new: usize,
    pub learning: usize,
    pub known: usize,
    pub due: usize,
    pub next_due_at: Option<i64>,
}

/// The learner's progress, in one SQLite file used by both the app and Claude.
pub struct Store {
    pub(crate) db: Connection,
    pub memory: Memory,
}

/// `STUDY_DB` overrides the location, for testing.
pub fn default_db_path() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("STUDY_DB") {
        return Ok(path.into());
    }
    let dir = dirs::data_dir().ok_or("no application data folder on this computer")?;
    Ok(dir.join("BibleLanguagesStudy").join("study.db"))
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        let dir = path.parent().unwrap_or(Path::new("."));
        let memory = Memory::open(dir.join("memory"))?;
        let mut db = Connection::open(path)?;
        db.busy_timeout(Duration::from_secs(5))?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "foreign_keys", true)?;
        keep_copy(&db, dir)?;
        prepare_tables(&mut db)?;
        Ok(Self { db, memory })
    }

    fn card(&self, lemma_id: &str) -> Result<Option<Card>> {
        Ok(self
            .db
            .query_row(
                &format!("SELECT {CARD} FROM words WHERE lemma_id = ?1"),
                [lemma_id],
                card,
            )
            .optional()?)
    }

    pub(crate) fn save_card(&self, lemma_id: &str, card: Card) -> Result<()> {
        self.db.execute(
            &format!("INSERT OR REPLACE INTO words ({CARD}, lemma_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)"),
            params![
                card.due_at,
                card.memory.map(|m| m.stability),
                card.memory.map(|m| m.stability_fast),
                card.memory.map(|m| m.difficulty),
                card.recalls_left,
                card.reviewed_at,
                lemma_id
            ],
        )?;
        Ok(())
    }

    /// The words being learned or known. Any other word is new.
    pub fn statuses(&self) -> Result<BTreeMap<String, Status>> {
        let mut query = self
            .db
            .prepare(&format!("SELECT {CARD}, lemma_id FROM words"))?;
        let rows = query.query_map([], |r| Ok((r.get("lemma_id")?, status(card(r)?))))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Moves a word to a status by hand. `New` forgets its schedule.
    pub fn set_status(&self, lemma_id: &str, status: Status, now: i64) -> Result<()> {
        content().lemma(lemma_id)?;
        match status {
            Status::New => {
                self.db
                    .execute("DELETE FROM words WHERE lemma_id = ?1", [lemma_id])?;
                Ok(())
            }
            Status::Learning => self.save_card(lemma_id, Card::learning(now)),
            Status::Known => self.save_card(lemma_id, Card::already_known(now)),
        }
    }

    /// Words in a verse the learner hasn't met, in reading order, without names.
    pub fn new_words(&self, verse: &str) -> Result<Vec<&'static Lemma>> {
        let mut new = Vec::new();
        for id in content().verse(verse)?.lemma_ids() {
            let lemma = content().lemma(id)?;
            if lemma.is_vocabulary() && self.card(id)?.is_none() {
                new.push(lemma);
            }
        }
        Ok(new)
    }

    pub fn due(&self, now: i64) -> Result<Vec<DueWord>> {
        let mut query = self.db.prepare(&format!(
            "SELECT {CARD}, lemma_id FROM words WHERE due_at <= ?1 ORDER BY due_at, lemma_id"
        ))?;
        let rows = query.query_map([now], |r| Ok((card(r)?, r.get::<_, String>("lemma_id")?)))?;
        rows.map(|row| {
            let (card, id) = row?;
            Ok(DueWord {
                lemma: content().lemma(&id)?,
                card,
            })
        })
        .collect()
    }

    /// The word's card. A new word gets one.
    fn card_or_new(&self, lemma_id: &str, now: i64) -> Result<Card> {
        content().lemma(lemma_id)?;
        Ok(self.card(lemma_id)?.unwrap_or_else(|| Card::learning(now)))
    }

    /// The seconds until the word returns, for each grade from forgotten to easy.
    pub fn waits(&self, lemma_id: &str, now: i64) -> Result<Vec<i64>> {
        self.card_or_new(lemma_id, now)?.waits(now)
    }

    /// Records an answer. A new word starts being learned with it.
    pub fn grade(&self, lemma_id: &str, grade: Grade, now: i64) -> Result<Card> {
        let next = self.card_or_new(lemma_id, now)?.review(grade, now)?;
        let tx = self.db.unchecked_transaction()?;
        self.save_card(lemma_id, next)?;
        self.add_review(lemma_id, grade, now)?;
        tx.commit()?;
        Ok(next)
    }

    pub(crate) fn add_review(&self, lemma_id: &str, grade: Grade, at: i64) -> Result<()> {
        self.db.execute(
            "INSERT INTO reviews (lemma_id, grade, reviewed_at) VALUES (?1, ?2, ?3)",
            params![lemma_id, format!("{grade:?}").to_lowercase(), at],
        )?;
        Ok(())
    }

    /// The words forgotten most often in review, with how many times.
    pub fn most_forgotten(&self) -> Result<Vec<(&'static Lemma, u32)>> {
        let mut query = self.db.prepare(
            "SELECT lemma_id, count(*) AS times FROM reviews WHERE grade = 'again'
             GROUP BY lemma_id ORDER BY times DESC, max(id) DESC LIMIT 10",
        )?;
        let rows = query.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get(1)?)))?;
        rows.map(|row| {
            let (id, times) = row?;
            Ok((content().lemma(&id)?, times))
        })
        .collect()
    }

    pub fn stats(&self, now: i64) -> Result<Stats> {
        let statuses = self.statuses()?;
        let count = |wanted| statuses.values().filter(|s| **s == wanted).count();
        let vocabulary = content()
            .lemmas
            .values()
            .filter(|l| l.is_vocabulary() && !statuses.contains_key(&l.id));
        Ok(Stats {
            new: vocabulary.count(),
            learning: count(Status::Learning),
            known: count(Status::Known),
            due: self.due(now)?.len(),
            next_due_at: self.db.query_row(
                "SELECT min(due_at) FROM words WHERE due_at > ?1",
                [now],
                |r| r.get(0),
            )?,
        })
    }

    /// For each book, the share of each chapter's words already met, from 0 to 1. Names don't count.
    pub fn chapters_met(&self) -> Result<BTreeMap<&'static str, Vec<f64>>> {
        let statuses = self.statuses()?;
        // By position in the dictionary, as chapters count their words: None for a name.
        let met: Vec<Option<bool>> = content()
            .lemmas
            .values()
            .map(|l| l.is_vocabulary().then(|| statuses.contains_key(&l.id)))
            .collect();
        let share = |uses: &[(usize, u32)]| {
            let (mut known, mut all) = (0, 0);
            for &(word, times) in uses {
                if let Some(met) = met[word] {
                    all += times;
                    known += if met { times } else { 0 };
                }
            }
            f64::from(known) / f64::from(all.max(1))
        };
        Ok(content()
            .books
            .iter()
            .map(|b| {
                let shares = b.chapters.iter().map(|c| share(&c.uses)).collect();
                (b.id.as_str(), shares)
            })
            .collect())
    }

    /// The verses the learner has translated.
    pub fn translated(&self) -> Result<Vec<String>> {
        let mut query = self.db.prepare("SELECT DISTINCT verse_id FROM attempts")?;
        let rows = query.query_map([], |r| r.get(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    fn setting(&self, key: &str) -> Result<Option<String>> {
        Ok(self
            .db
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| {
                r.get(0)
            })
            .optional()?)
    }

    fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.db.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
            [key, value],
        )?;
        Ok(())
    }

    pub fn current_verse(&self) -> Result<String> {
        Ok(self.setting("verse")?.unwrap_or_else(|| "Gen.1.1".into()))
    }

    pub fn set_current_verse(&self, verse: &str) -> Result<()> {
        content().title(verse)?;
        self.set_setting("verse", verse)
    }

    pub fn save_attempt(&self, verse: &str, text: &str, now: i64) -> Result<Attempt> {
        content().title(verse)?;
        let text = text.trim();
        if text.is_empty() {
            return Err("write a translation first".into());
        }
        // Saving unchanged text keeps the feedback already attached to it.
        if let Some(latest) = self.latest_attempt(verse)?.filter(|a| a.text == text) {
            return Ok(latest);
        }
        self.db.execute(
            "INSERT INTO attempts (verse_id, text, created_at) VALUES (?1, ?2, ?3)",
            params![verse, text, now],
        )?;
        self.latest_attempt(verse)?
            .ok_or_else(|| "the translation wasn't saved".into())
    }

    pub fn latest_attempt(&self, verse: &str) -> Result<Option<Attempt>> {
        let attempt = self.db
            .query_row(
                "SELECT id, verse_id, text, created_at FROM attempts WHERE verse_id = ?1 ORDER BY id DESC LIMIT 1",
                [verse],
                |r| Ok(Attempt { id: r.get(0)?, verse: r.get(1)?, text: r.get(2)?, created_at: r.get(3)?, feedback: vec![] }),
            )
            .optional()?;
        let Some(mut attempt) = attempt else {
            return Ok(None);
        };
        let mut query = self
            .db
            .prepare("SELECT text, created_at FROM feedback WHERE attempt_id = ?1 ORDER BY id")?;
        attempt.feedback = query
            .query_map([attempt.id], |r| {
                Ok(Feedback {
                    text: r.get(0)?,
                    created_at: r.get(1)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(Some(attempt))
    }

    /// A question to copy into an assistant. Remembers the notes in it, because the reply may come much later.
    pub fn copy_question(&self, verse: &str, question: &str) -> Result<String> {
        let text = crate::question(self, verse, question)?;
        self.set_setting(
            "shown_notes",
            &serde_json::to_string(&self.memory.notes()?)?,
        )?;
        Ok(text)
    }

    /// Saves a reply the learner pasted: changed notes to memory, and the rest under their translation, if there is one.
    pub fn take_reply(&self, verse: &str, reply: &str, now: i64) -> Result<Answer> {
        if reply.trim().is_empty() {
            return Err("Paste the reply first.".into());
        }
        if reply.contains(TUTOR_RULES.lines().next().unwrap_or_default()) {
            return Err("This is the question, not the reply. Copy the assistant’s answer, then paste it here.".into());
        }
        let mut shown: Vec<Note> = match self.setting("shown_notes")? {
            Some(notes) => serde_json::from_str(&notes)?,
            None => self.memory.notes()?,
        };
        let answer = self.memory.take_updates(&shown, reply);
        // The conversation may go on, and its next reply builds on what this one changed.
        for note in self.memory.notes()? {
            if answer.updated.contains(&note.topic)
                && let Some(old) = shown.iter_mut().find(|n| n.topic == note.topic)
            {
                *old = note;
            }
        }
        self.set_setting("shown_notes", &serde_json::to_string(&shown)?)?;
        if let Some(attempt) = self.latest_attempt(verse)?
            && !answer.text.is_empty()
            && !attempt.feedback.iter().any(|f| f.text == answer.text)
        {
            self.add_feedback(attempt.id, &answer.text, now)?;
        }
        Ok(answer)
    }

    pub fn add_feedback(&self, attempt_id: i64, text: &str, now: i64) -> Result<()> {
        let text = text.trim();
        if text.is_empty() {
            return Err("feedback is empty".into());
        }
        let exists: bool = self.db.query_row(
            "SELECT EXISTS (SELECT 1 FROM attempts WHERE id = ?1)",
            [attempt_id],
            |r| r.get(0),
        )?;
        if !exists {
            return Err(format!("no translation attempt {attempt_id}").into());
        }
        self.db.execute(
            "INSERT INTO feedback (attempt_id, text, created_at) VALUES (?1, ?2, ?3)",
            params![attempt_id, text, now],
        )?;
        Ok(())
    }
}

/// Before the first change to how words are scheduled, the progress is kept as it was.
fn keep_copy(db: &Connection, dir: &Path) -> Result<()> {
    let version: i64 = db.pragma_query_value(None, "user_version", |r| r.get(0))?;
    let copy = dir.join("study-before-fsrs.db");
    if version == 1 && !copy.exists() {
        db.execute("VACUUM INTO ?1", [copy.to_string_lossy()])?;
    }
    Ok(())
}

fn prepare_tables(db: &mut Connection) -> Result<()> {
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let version: i64 = tx.pragma_query_value(None, "user_version", |r| r.get(0))?;
    let has_progress: bool = tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_schema WHERE name = 'attempts')",
        [],
        |r| r.get(0),
    )?;
    match version {
        0 if has_progress => {
            tx.execute_batch(TO_VERSION_1)?;
            tx.execute_batch(TO_VERSION_2)?;
        }
        1 => tx.execute_batch(TO_VERSION_2)?,
        0 | 2 => {}
        _ => return Err("this progress file was made by a newer version of the app".into()),
    }
    tx.execute_batch(SCHEMA)?;
    tx.pragma_update(None, "user_version", 2)?;
    Ok(tx.commit()?)
}

pub(crate) fn card(row: &Row) -> rusqlite::Result<Card> {
    let stability: Option<f32> = row.get("stability")?;
    Ok(Card {
        memory: match stability {
            Some(stability) => Some(MemoryState {
                stability,
                stability_fast: row.get("stability_fast")?,
                difficulty: row.get("difficulty")?,
            }),
            None => None,
        },
        recalls_left: row.get("recalls_left")?,
        due_at: row.get("due_at")?,
        reviewed_at: row.get("reviewed_at")?,
    })
}

pub(crate) fn status(card: Card) -> Status {
    if card.is_known() {
        Status::Known
    } else {
        Status::Learning
    }
}
