//! The learner's progress as one file, to keep safe or move to another device.

use std::{collections::BTreeSet, fs};

use fsrs::MemoryState;
use rusqlite::params;
use serde::{Deserialize, Serialize};

use crate::{
    Card, Grade, Note, Result, Status, Store, content,
    store::{card, status},
};

/// Raised when an older app could no longer read the file correctly.
const FORMAT: u32 = 1;
/// The year 9999. Later times come from a damaged file.
const LAST_TIME: i64 = 253_402_300_799;

#[derive(Serialize, Deserialize)]
pub struct Progress {
    /// The format's version. Also shows that the file is ours.
    zikra_bible: u32,
    saved_at: i64,
    verse: String,
    words: Vec<Word>,
    reviews: Vec<Review>,
    translations: Vec<Translation>,
    notes: Vec<Note>,
}

#[derive(Serialize, Deserialize)]
struct Word {
    id: String,
    /// Stability, fast stability and difficulty, as FSRS-7 names them. None before the first answer.
    memory: Option<(f32, f32, f32)>,
    recalls_left: u8,
    due_at: i64,
    reviewed_at: Option<i64>,
}

impl Word {
    fn new(id: String, card: Card) -> Self {
        Self {
            id,
            memory: card
                .memory
                .map(|m| (m.stability, m.stability_fast, m.difficulty)),
            recalls_left: card.recalls_left,
            due_at: card.due_at,
            reviewed_at: card.reviewed_at,
        }
    }

    fn card(&self) -> Card {
        Card {
            memory: self
                .memory
                .map(|(stability, stability_fast, difficulty)| MemoryState {
                    stability,
                    stability_fast,
                    difficulty,
                }),
            recalls_left: self.recalls_left,
            due_at: self.due_at,
            reviewed_at: self.reviewed_at,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Review {
    word: String,
    grade: Grade,
    at: i64,
}

#[derive(Serialize, Deserialize)]
struct Translation {
    verse: String,
    text: String,
    at: i64,
    feedback: Vec<Comment>,
}

#[derive(Serialize, Deserialize)]
struct Comment {
    text: String,
    at: i64,
}

/// What a file holds, to show before it replaces anything.
#[derive(Debug, PartialEq, Serialize)]
pub struct Summary {
    pub saved_at: i64,
    pub learning: usize,
    pub known: usize,
    pub reviews: usize,
    pub translations: usize,
    pub notes: usize,
}

impl Progress {
    /// Reads a file made by `Store::export`, and refuses one that is damaged or not ours.
    pub fn parse(text: &str) -> Result<Self> {
        let value: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .map_err(|_| "This isn’t a Sirag Bible progress file, or it is damaged.")?;
        match value["zikra_bible"].as_u64() {
            None => return Err("This isn’t a Sirag Bible progress file.".into()),
            Some(n) if n > FORMAT.into() => {
                return Err("This file was made by a newer version of the app. Update the app, then import it.".into());
            }
            Some(_) => {}
        }
        let progress: Self = serde_json::from_value(value)
            .map_err(|e| format!("This progress file is damaged: {e}"))?;
        progress
            .check()
            .map_err(|e| format!("This progress file is damaged: {e}"))?;
        Ok(progress)
    }

    fn check(&self) -> Result<()> {
        content().title(&self.verse)?;
        let mut seen = BTreeSet::new();
        for word in &self.words {
            content().lemma(&word.id)?;
            let sound = word.memory.is_none_or(|(stability, fast, difficulty)| {
                stability > 0.0 && fast > 0.0 && (1.0..=10.0).contains(&difficulty)
            });
            if !sound || !seen.insert(&word.id) {
                return Err(format!("the word {} is wrong", word.id).into());
            }
            check_time(word.due_at)?;
            check_time(word.reviewed_at.unwrap_or(0))?;
        }
        for review in &self.reviews {
            content().lemma(&review.word)?;
            check_time(review.at)?;
        }
        for translation in &self.translations {
            content().title(&translation.verse)?;
            check_time(translation.at)?;
            for comment in &translation.feedback {
                check_time(comment.at)?;
            }
        }
        let topics: BTreeSet<_> = self.notes.iter().map(|n| n.topic.name()).collect();
        if topics.len() != self.notes.len() {
            return Err("a note appears twice".into());
        }
        Ok(())
    }

    pub fn summary(&self) -> Summary {
        let count = |wanted| {
            self.words
                .iter()
                .filter(|w| status(w.card()) == wanted)
                .count()
        };
        Summary {
            saved_at: self.saved_at,
            learning: count(Status::Learning),
            known: count(Status::Known),
            reviews: self.reviews.len(),
            translations: self.translations.len(),
            notes: self.notes.iter().filter(|n| !n.text.is_empty()).count(),
        }
    }
}

impl Store {
    /// Everything the learner has done, as text for one file.
    pub fn export(&self, now: i64) -> Result<String> {
        let words = self
            .db
            .prepare("SELECT * FROM words ORDER BY lemma_id")?
            .query_map([], |r| Ok(Word::new(r.get("lemma_id")?, card(r)?)))?
            .collect::<rusqlite::Result<_>>()?;
        let reviews = self
            .db
            .prepare("SELECT lemma_id, grade, reviewed_at FROM reviews ORDER BY id")?
            .query_map([], |r| Ok((r.get(0)?, r.get::<_, String>(1)?, r.get(2)?)))?
            .map(|row| {
                let (word, grade, at) = row?;
                let grade = serde_json::from_value(grade.into())?;
                Ok(Review { word, grade, at })
            })
            .collect::<Result<_>>()?;
        let mut comments = self
            .db
            .prepare("SELECT text, created_at FROM feedback WHERE attempt_id = ?1 ORDER BY id")?;
        let translations = self
            .db
            .prepare("SELECT id, verse_id, text, created_at FROM attempts ORDER BY id")?
            .query_map([], |r| {
                Ok(Translation {
                    verse: r.get(1)?,
                    text: r.get(2)?,
                    at: r.get(3)?,
                    feedback: comments
                        .query_map([r.get::<_, i64>(0)?], |r| {
                            Ok(Comment {
                                text: r.get(0)?,
                                at: r.get(1)?,
                            })
                        })?
                        .collect::<rusqlite::Result<_>>()?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(serde_json::to_string_pretty(&Progress {
            zikra_bible: FORMAT,
            saved_at: now,
            verse: self.current_verse()?,
            words,
            reviews,
            translations,
            notes: self.memory.notes()?,
        })?)
    }

    /// Replaces everything with what a file holds, or changes nothing if that fails.
    /// The progress from before is kept in `backups`, and returned so the learner can take it back.
    pub fn import(&self, file: &Progress, now: i64) -> Result<String> {
        let before = self.export(now)?;
        let dir = self
            .memory
            .dir()
            .parent()
            .ok_or("no progress folder")?
            .join("backups");
        fs::create_dir_all(&dir)?;
        let name = (0..)
            .map(|n| dir.join(format!("before-import-{now}-{n}.json")))
            .find(|f| !f.exists());
        fs::write(name.ok_or("no name for the backup")?, &before)?;

        let old_notes = self.memory.notes()?;
        let result = self.replace(file, &old_notes);
        if result.is_err() {
            // The database has undone its own changes. Put back the notes that were already written.
            for (now, old) in self.memory.notes()?.iter().zip(&old_notes) {
                self.memory.save(old.topic, &now.text, &old.text)?;
            }
        }
        result.map(|()| before)
    }

    fn replace(&self, file: &Progress, old_notes: &[Note]) -> Result<()> {
        let tx = self.db.unchecked_transaction()?;
        tx.execute_batch(
            "DELETE FROM feedback; DELETE FROM attempts; DELETE FROM reviews; DELETE FROM words;",
        )?;
        for word in &file.words {
            self.save_card(&word.id, word.card())?;
        }
        for review in &file.reviews {
            self.add_review(&review.word, review.grade, review.at)?;
        }
        for t in &file.translations {
            tx.execute(
                "INSERT INTO attempts (verse_id, text, created_at) VALUES (?1, ?2, ?3)",
                params![t.verse, t.text, t.at],
            )?;
            let id = tx.last_insert_rowid();
            for comment in &t.feedback {
                tx.execute(
                    "INSERT INTO feedback (attempt_id, text, created_at) VALUES (?1, ?2, ?3)",
                    params![id, comment.text, comment.at],
                )?;
            }
        }
        self.set_current_verse(&file.verse)?;
        for old in old_notes {
            let new = file.notes.iter().find(|n| n.topic == old.topic);
            self.memory
                .save(old.topic, &old.text, new.map_or("", |n| &n.text))?;
        }
        Ok(tx.commit()?)
    }
}

fn check_time(at: i64) -> Result<()> {
    if (0..=LAST_TIME).contains(&at) {
        Ok(())
    } else {
        Err("a date is wrong".into())
    }
}
