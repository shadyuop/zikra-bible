use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::Duration,
};

use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};

use crate::{
    Lemma, Memory, Result, content,
    schedule::{Card, Grade},
};

/// Reviews spaced this far apart count as knowing the word.
const KNOWN_AFTER_DAYS: i64 = 21;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS words (
    lemma_id      TEXT PRIMARY KEY,
    ease          REAL NOT NULL,
    interval_days INTEGER NOT NULL,
    due_at        INTEGER NOT NULL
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
    db: Connection,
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
        prepare_tables(&mut db)?;
        Ok(Self { db, memory })
    }

    fn card(&self, lemma_id: &str) -> Result<Option<Card>> {
        Ok(self
            .db
            .query_row(
                "SELECT ease, interval_days, due_at FROM words WHERE lemma_id = ?1",
                [lemma_id],
                |r| card(r, 0),
            )
            .optional()?)
    }

    fn save_card(&self, lemma_id: &str, card: Card) -> Result<()> {
        self.db.execute(
            "INSERT OR REPLACE INTO words (lemma_id, ease, interval_days, due_at) VALUES (?1, ?2, ?3, ?4)",
            params![lemma_id, card.ease, card.interval_days, card.due_at],
        )?;
        Ok(())
    }

    /// The words being learned or known. Any other word is new.
    pub fn statuses(&self) -> Result<BTreeMap<String, Status>> {
        let mut query = self
            .db
            .prepare("SELECT ease, interval_days, due_at, lemma_id FROM words")?;
        let rows = query.query_map([], |r| Ok((r.get(3)?, status(card(r, 0)?))))?;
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
        let mut query = self.db.prepare(
            "SELECT ease, interval_days, due_at, lemma_id FROM words WHERE due_at <= ?1 ORDER BY due_at, lemma_id",
        )?;
        let rows = query.query_map([now], |r| Ok((card(r, 0)?, r.get::<_, String>(3)?)))?;
        rows.map(|row| {
            let (card, id) = row?;
            Ok(DueWord {
                lemma: content().lemma(&id)?,
                card,
            })
        })
        .collect()
    }

    pub fn grade(&mut self, lemma_id: &str, grade: Grade, now: i64) -> Result<Card> {
        let card = self
            .card(lemma_id)?
            .ok_or_else(|| format!("{lemma_id} isn't being studied yet"))?;
        let next = card.review(grade, now);
        let tx = self.db.transaction()?;
        tx.execute(
            "UPDATE words SET ease = ?2, interval_days = ?3, due_at = ?4 WHERE lemma_id = ?1",
            params![lemma_id, next.ease, next.interval_days, next.due_at],
        )?;
        tx.execute(
            "INSERT INTO reviews (lemma_id, grade, reviewed_at) VALUES (?1, ?2, ?3)",
            params![lemma_id, format!("{grade:?}").to_lowercase(), now],
        )?;
        tx.commit()?;
        Ok(next)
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

    pub fn current_verse(&self) -> Result<String> {
        let saved: Option<String> = self
            .db
            .query_row("SELECT value FROM settings WHERE key = 'verse'", [], |r| {
                r.get(0)
            })
            .optional()?;
        Ok(saved.unwrap_or_else(|| "Gen.1.1".into()))
    }

    pub fn set_current_verse(&self, verse: &str) -> Result<()> {
        content().title(verse)?;
        self.db.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES ('verse', ?1)",
            [verse],
        )?;
        Ok(())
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

fn prepare_tables(db: &mut Connection) -> Result<()> {
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let version: i64 = tx.pragma_query_value(None, "user_version", |r| r.get(0))?;
    let has_progress: bool = tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_schema WHERE name = 'attempts')",
        [],
        |r| r.get(0),
    )?;
    match version {
        0 if has_progress => tx.execute_batch(TO_VERSION_1)?,
        0 | 1 => tx.execute_batch(SCHEMA)?,
        _ => return Err("this progress file was made by a newer version of the app".into()),
    }
    tx.pragma_update(None, "user_version", 1)?;
    Ok(tx.commit()?)
}

fn card(row: &Row, first: usize) -> rusqlite::Result<Card> {
    Ok(Card {
        ease: row.get(first)?,
        interval_days: row.get(first + 1)?,
        due_at: row.get(first + 2)?,
    })
}

fn status(card: Card) -> Status {
    if card.interval_days >= KNOWN_AFTER_DAYS {
        Status::Known
    } else {
        Status::Learning
    }
}
