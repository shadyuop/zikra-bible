//! Notes about the learner, kept as Markdown files they can open and edit themselves.

use std::{fs, io::ErrorKind, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::Result;

/// Notes travel with every question, so they have to stay short.
const MAX_CHARS: usize = 6000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Topic {
    Strengths,
    Weaknesses,
    Grammar,
}

impl Topic {
    pub const ALL: [Self; 3] = [Self::Strengths, Self::Weaknesses, Self::Grammar];

    pub fn name(self) -> &'static str {
        match self {
            Self::Strengths => "strengths",
            Self::Weaknesses => "weaknesses",
            Self::Grammar => "grammar",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub topic: Topic,
    pub text: String,
}

/// An assistant's reply once its memory updates are taken out and saved.
#[derive(Debug, PartialEq, Serialize)]
pub struct Answer {
    pub text: String,
    pub updated: Vec<Topic>,
    /// Why an update wasn't saved. The answer itself is still good.
    pub problem: Option<String>,
}

pub struct Memory {
    dir: PathBuf,
}

impl Memory {
    pub(crate) fn open(dir: PathBuf) -> Result<Self> {
        fs::create_dir_all(&dir)?;
        Ok(Self { dir })
    }

    pub fn dir(&self) -> &std::path::Path {
        &self.dir
    }

    fn read(&self, topic: Topic) -> Result<String> {
        match fs::read_to_string(self.dir.join(format!("{}.md", topic.name()))) {
            Ok(text) => Ok(text.trim().to_string()),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(String::new()),
            Err(e) => Err(e.into()),
        }
    }

    pub fn notes(&self) -> Result<Vec<Note>> {
        Topic::ALL
            .into_iter()
            .map(|topic| {
                Ok(Note {
                    topic,
                    text: self.read(topic)?,
                })
            })
            .collect()
    }

    /// Replaces a note, unless it no longer says `original`. The version before is kept beside it.
    pub fn save(&self, topic: Topic, original: &str, text: &str) -> Result<()> {
        let (now, text, name) = (self.read(topic)?, text.trim(), topic.name());
        if now == text {
            return Ok(());
        }
        if now != original.trim() {
            return Err(
                format!("The {name} note changed in the meantime, so it wasn't replaced. Check it under Memory.").into(),
            );
        }
        if text.chars().count() > MAX_CHARS {
            return Err(format!(
                "The {name} note is too long. Keep it under {MAX_CHARS} characters."
            )
            .into());
        }
        fs::write(
            self.dir.join(format!("{name}.previous.md")),
            format!("{now}\n"),
        )?;
        // Written beside the note and then moved, so a crash can't leave half a note.
        let draft = self.dir.join(format!("{name}.draft"));
        fs::write(&draft, format!("{text}\n"))?;
        fs::rename(draft, self.dir.join(format!("{name}.md")))?;
        Ok(())
    }

    /// Takes `<memory topic="...">` blocks out of a reply and saves them.
    /// `before` is what the assistant was shown, so edits made since then are kept.
    pub fn take_updates(&self, before: &[Note], reply: &str) -> Answer {
        let mut answer = Answer {
            text: String::new(),
            updated: vec![],
            problem: None,
        };
        let mut rest = reply;
        while let Some((text, block)) = rest.split_once("<memory topic=\"") {
            answer.text.push_str(without_open_fence(text));
            let parsed = block.split_once("</memory>").and_then(|(block, after)| {
                rest = without_close_fence(after);
                block.split_once("\">")
            });
            let Some((name, text)) = parsed else {
                answer.problem =
                    Some("The update to your notes was incomplete, so it wasn't saved.".into());
                if !block.contains("</memory>") {
                    rest = "";
                }
                continue;
            };
            let Some(note) = before.iter().find(|n| n.topic.name() == name) else {
                answer.problem = Some(format!(
                    "The reply tried to update an unknown note: {name}."
                ));
                continue;
            };
            if note.text == text.trim() {
                continue;
            }
            match self.save(note.topic, &note.text, text) {
                Ok(()) => answer.updated.push(note.topic),
                Err(e) => answer.problem = Some(e.to_string()),
            }
        }
        answer.text.push_str(rest);
        answer.text = answer.text.trim().to_string();
        answer
    }
}

/// The update comes in a code block, whose "```" lines aren't part of the answer.
fn without_open_fence(text: &str) -> &str {
    match text.trim_end().rsplit_once('\n') {
        Some((before, last)) if last.trim_start().starts_with("```") => before,
        None if text.trim_start().starts_with("```") => "",
        _ => text,
    }
}

fn without_close_fence(text: &str) -> &str {
    text.trim_start().strip_prefix("```").unwrap_or(text)
}
