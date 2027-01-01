//! Lets Claude see what the learner is studying and save feedback back into the app.

use std::sync::{Mutex, MutexGuard, PoisonError};

use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::wrapper::Parameters,
    model::{Implementation, ServerCapabilities, ServerConfig},
    schemars, tool, tool_handler, tool_router,
    transport::stdio,
};
use study_core::{
    MEMORY_RULES, Status, Store, TUTOR_RULES, Topic, content, default_db_path, learner_notes, now,
    verse_notes,
};

struct Tutor {
    store: Mutex<Store>,
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
struct VerseRequest {
    #[schemars(
        description = "Old Testament book in English, such as Genesis, 1 Samuel, Psalms or Song of Songs"
    )]
    book: String,
    #[schemars(description = "Chapter number")]
    chapter: u32,
    #[schemars(
        description = "Verse number, as in English and Van Dyck Bibles. Verse 1 of a psalm includes its title"
    )]
    verse: u32,
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
struct FeedbackRequest {
    #[schemars(description = "The attempt number given by current_study")]
    attempt_id: i64,
    #[schemars(description = "Short plain-text feedback, shown under the learner's translation")]
    feedback: String,
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
struct MemoryRequest {
    #[schemars(description = "strengths, weaknesses or grammar")]
    note: String,
    #[schemars(
        description = "The note's text as current_study or read_memory last gave it; empty if it had nothing yet"
    )]
    original: String,
    #[schemars(description = "The complete new text of the note")]
    text: String,
}

#[tool_router]
impl Tutor {
    #[tool(
        description = "What the learner has open now: the verse word by word, which words they know, and their own translation. Call this first when they mention \"my verse\" or \"my translation\".",
        annotations(read_only_hint = true)
    )]
    fn current_study(&self) -> Result<String, String> {
        reply(self.current())
    }

    #[tool(
        description = "Any verse of the Old Testament word by word, with parsing, Arabic and the learner's word status.",
        annotations(read_only_hint = true)
    )]
    fn read_verse(&self, Parameters(r): Parameters<VerseRequest>) -> Result<String, String> {
        reply(content().book(&r.book).and_then(|book| {
            verse_notes(
                &self.store(),
                &format!("{}.{}.{}", book.id, r.chapter, r.verse),
            )
        }))
    }

    #[tool(
        description = "The words the learner is learning or already knows. Use it to choose examples they can read.",
        annotations(read_only_hint = true)
    )]
    fn vocabulary(&self) -> Result<String, String> {
        reply(self.words())
    }

    #[tool(
        description = "Save your feedback in the app, under the learner's translation. Use it after discussing their attempt.",
        annotations(destructive_hint = false)
    )]
    fn save_feedback(&self, Parameters(r): Parameters<FeedbackRequest>) -> Result<String, String> {
        reply(
            self.store()
                .add_feedback(r.attempt_id, &r.feedback, now())
                .map(|()| "Saved. It now shows in the app.".into()),
        )
    }

    #[tool(
        description = "What is known about the learner: strengths, weaknesses, grammar, and the words they forget most.",
        annotations(read_only_hint = true)
    )]
    fn read_memory(&self) -> Result<String, String> {
        reply(learner_notes(&self.store()))
    }

    #[tool(
        description = "Replace one of the notes about the learner, after they have shown something new.",
        annotations(destructive_hint = false)
    )]
    fn update_memory(&self, Parameters(r): Parameters<MemoryRequest>) -> Result<String, String> {
        let topic = Topic::ALL
            .into_iter()
            .find(|t| t.name() == r.note)
            .ok_or("the note must be strengths, weaknesses or grammar")?;
        reply(
            self.store()
                .memory
                .save(topic, &r.original, &r.text)
                .map(|()| "Saved. It now shows in the app.".into()),
        )
    }
}

impl Tutor {
    fn store(&self) -> MutexGuard<'_, Store> {
        self.store.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn current(&self) -> study_core::Result<String> {
        let store = self.store();
        let verse = store.current_verse()?;
        let notes = format!(
            "{}\n{}",
            learner_notes(&store)?,
            verse_notes(&store, &verse)?
        );
        Ok(match store.latest_attempt(&verse)? {
            Some(a) => format!(
                "{notes}\n\nThe learner's translation (attempt {}):\n{}",
                a.id, a.text
            ),
            None => {
                format!("{notes}\n\nThe learner hasn't written a translation of this verse yet.")
            }
        })
    }

    fn words(&self) -> study_core::Result<String> {
        let statuses = self.store().statuses()?;
        let list = |wanted: Status| -> String {
            let words: Vec<_> = content()
                .lemmas
                .values()
                .filter(|l| statuses.get(&l.id) == Some(&wanted))
                .map(|l| format!("{} ({})", l.lemma, l.glosses.join("; ")))
                .collect();
            if words.is_empty() {
                "none yet".into()
            } else {
                words.join(", ")
            }
        };
        Ok(format!(
            "Known: {}\n\nLearning: {}",
            list(Status::Known),
            list(Status::Learning)
        ))
    }
}

#[tool_handler]
impl ServerHandler for Tutor {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                "bible-languages-study",
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions(format!("{TUTOR_RULES}\n\n{MEMORY_RULES}"))
    }
}

fn reply(result: study_core::Result<String>) -> Result<String, String> {
    result.map_err(|e| e.to_string())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> study_core::Result<()> {
    let store = Mutex::new(Store::open(&default_db_path()?)?);
    Tutor { store }.serve(stdio()).await?.waiting().await?;
    Ok(())
}
