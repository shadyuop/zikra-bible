use std::time::{SystemTime, UNIX_EPOCH};

use serde::Deserialize;
use serde_json::{Value, json};

use crate::{Grade, Message, Progress, Result, Status, Store, Topic, content};

/// Everything the screens can ask for. `content` and `chapter` are the fixed text; the rest is progress.
#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum Request {
    Content,
    Chapter {
        book: String,
        number: u32,
    },
    Progress,
    SetVerse {
        verse: String,
    },
    SetStatus {
        lemma_id: String,
        status: Status,
    },
    Due,
    Waits {
        lemma_id: String,
    },
    Grade {
        lemma_id: String,
        grade: Grade,
    },
    SaveAttempt {
        verse: String,
        text: String,
    },
    LatestAttempt {
        verse: String,
    },
    Question {
        verse: String,
        text: String,
    },
    TakeReply {
        verse: String,
        reply: String,
    },
    Memory,
    SaveMemory {
        topic: Topic,
        original: String,
        text: String,
    },
    Export,
    /// What a progress file holds, without changing anything.
    CheckImport {
        file: String,
    },
    Import {
        file: String,
    },
    /// Keeps feedback for the makers of the app until the `Outbox` sends it.
    KeepMessage(Message),
}

pub fn dispatch(store: &mut Store, request: Value) -> Result<Value> {
    let now = now();
    Ok(match serde_json::from_value(request)? {
        Request::Content => json!({
            "books": content().books,
            "lemmas": content().lemmas,
        }),
        Request::Chapter { book, number } => json!(content().chapter(&book, number)?),
        Request::Progress => progress(store, now)?,
        Request::SetVerse { verse } => {
            store.set_current_verse(&verse)?;
            progress(store, now)?
        }
        Request::SetStatus { lemma_id, status } => {
            store.set_status(&lemma_id, status, now)?;
            progress(store, now)?
        }
        Request::Due => json!(store.due(now)?),
        Request::Waits { lemma_id } => json!(store.waits(&lemma_id, now)?),
        Request::Grade { lemma_id, grade } => {
            store.grade(&lemma_id, grade, now)?;
            progress(store, now)?
        }
        Request::SaveAttempt { verse, text } => json!(store.save_attempt(&verse, &text, now)?),
        Request::LatestAttempt { verse } => json!(store.latest_attempt(&verse)?),
        Request::Question { verse, text } => json!(store.copy_question(&verse, &text)?),
        Request::TakeReply { verse, reply } => json!(store.take_reply(&verse, &reply, now)?),
        Request::Memory => json!(store.memory.notes()?),
        Request::SaveMemory {
            topic,
            original,
            text,
        } => {
            store.memory.save(topic, &original, &text)?;
            json!(store.memory.notes()?)
        }
        Request::Export => json!(store.export(now)?),
        Request::CheckImport { file } => json!(Progress::parse(&file)?.summary()),
        Request::KeepMessage(message) => json!(store.keep_message(&message, now)?),
        Request::Import { file } => json!(store.import(&Progress::parse(&file)?, now)?),
    })
}

fn progress(store: &Store, now: i64) -> Result<Value> {
    Ok(json!({
        "verse": store.current_verse()?,
        "statuses": store.statuses()?,
        "stats": store.stats(now)?,
        "chapters_met": store.chapters_met()?,
        "translated": store.translated()?,
    }))
}

pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}
