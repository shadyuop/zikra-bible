//! What learners write to the makers of the app. It waits here until the internet takes it to the feedback form.

use std::{
    sync::{Mutex, PoisonError},
    time::Duration,
};

use rusqlite::params;
use serde::Deserialize;

use crate::{Result, Store};

/// The Google Form that feeds the feedback sheet.
pub const FEEDBACK_FORM: &str = "https://docs.google.com/forms/d/e/1FAIpQLSeYuNbbH8yssMFnk1kLQgaVAGiODFKbALLUmZeGsLKvVX-W6Q/formResponse";

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Message {
    pub text: String,
    /// The sender's, if they want to give it.
    pub name: String,
    pub version: String,
    pub device: String,
}

impl Store {
    /// Keeps a message until it is sent.
    pub fn keep_message(&self, message: &Message, now: i64) -> Result<()> {
        let text = message.text.trim();
        if text.is_empty() {
            return Err("write something first".into());
        }
        self.db.execute(
            "INSERT INTO messages (text, name, version, device, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![text, message.name.trim(), message.version, message.device, now],
        )?;
        Ok(())
    }

    /// The messages that haven't been sent, oldest first, with their numbers.
    pub fn waiting_messages(&self) -> Result<Vec<(i64, Message)>> {
        let mut query = self
            .db
            .prepare("SELECT id, text, name, version, device FROM messages ORDER BY id")?;
        let rows = query.query_map([], |r| {
            let message = Message {
                text: r.get(1)?,
                name: r.get(2)?,
                version: r.get(3)?,
                device: r.get(4)?,
            };
            Ok((r.get(0)?, message))
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    fn forget_message(&self, id: i64) -> Result<()> {
        self.db
            .execute("DELETE FROM messages WHERE id = ?1", [id])?;
        Ok(())
    }
}

pub struct Outbox {
    form: String,
    agent: ureq::Agent,
    /// Held while sending, so that no message is sent twice at once.
    sending: Mutex<()>,
}

impl Outbox {
    pub fn new(form: impl Into<String>) -> Self {
        Self {
            form: form.into(),
            agent: ureq::Agent::config_builder()
                .timeout_global(Some(Duration::from_secs(20)))
                .build()
                .into(),
            sending: Mutex::default(),
        }
    }

    /// Sends what is waiting and returns how many messages still wait. The store stays free meanwhile.
    pub fn send(&self, store: &Mutex<Store>) -> Result<usize> {
        let _sending = self.sending.lock().unwrap_or_else(PoisonError::into_inner);
        let store = || store.lock().unwrap_or_else(PoisonError::into_inner);
        let waiting = store().waiting_messages()?;
        for (id, message) in waiting {
            match self.post(&message) {
                Ok(true) => store().forget_message(id)?,
                // Refused. The others may still pass.
                Ok(false) | Err(ureq::Error::StatusCode(_)) => {}
                // No internet, so the others can't pass either.
                Err(_) => break,
            }
        }
        Ok(store().waiting_messages()?.len())
    }

    /// True if the form took the message. Its `entry` numbers are the form's questions.
    fn post(&self, message: &Message) -> std::result::Result<bool, ureq::Error> {
        let response = self.agent.post(&self.form).send_form([
            ("entry.2066948191", message.text.as_str()),
            ("entry.1386348013", &message.name),
            ("entry.1859917860", &message.version),
            ("entry.657288317", &message.device),
        ])?;
        // A form that is closed or asks for a sign-in leads to another page.
        use ureq::ResponseExt;
        Ok(response.status() == 200 && response.get_uri().path().ends_with("/formResponse"))
    }
}
