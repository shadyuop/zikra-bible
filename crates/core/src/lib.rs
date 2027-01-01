//! Learning logic shared by the desktop app and the Claude (MCP) connection.

mod content;
mod dispatch;
mod media;
mod memory;
mod schedule;
mod store;
mod transfer;
mod tutor;

pub use content::{Book, Chapter, Content, Kind, Lemma, Testament, Verse, Word, content};
pub use dispatch::{dispatch, now};
pub use media::{Media, media_type};
pub use memory::{Answer, Memory, Note, Topic};
pub use schedule::{Card, Grade};
pub use store::{Attempt, DueWord, Feedback, Stats, Status, Store, default_db_path};
pub use transfer::{Progress, Summary};
pub use tutor::{
    MEMORY_RULES, TUTOR_RULES, learner_notes, question, question_with_memory, verse_notes,
};

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Result<T> = std::result::Result<T, Error>;
