//! The text Claude, or another assistant, works from.

use std::fmt::Write;

use crate::{Lemma, Result, Status, Store, Word, content};

pub const TUTOR_RULES: &str = "\
You are helping an Arabic speaker learn Biblical Hebrew and New Testament Greek by translating the Bible themselves.
- Say what they got right, then give one or two hints about the most important problem. \
Don't write out the full translation unless they ask for it.
- In the Old Testament, a parsing code that starts with A is Aramaic, not Hebrew. Say so when it matters.
- Ground every point in the word data given. If something is uncertain or debated, say so.
- Use related Arabic words when they help, and warn about words that only look alike.
- Use the notes about the learner to choose what to explain, and point out when they get an old weakness right.
- Reply in the language the learner writes in. Keep it short, in plain text: no Markdown, bold, tables or headings.";

pub const MEMORY_RULES: &str = "\
Three notes about the learner are kept between sessions: strengths, weaknesses and grammar (which topics they understand or still mix up).
- Update a note only when this translation or question shows something new about them. Give the verse that showed it.
- Keep what is still true, including anything they wrote themselves. Move a weakness to strengths once they have got it right in different verses.
- Write short bullet points in the learner's language, under 1500 characters a note.";

/// The verse word by word, for the assistant. The reference translation is included for checking.
pub fn verse_notes(store: &Store, verse: &str) -> Result<String> {
    let statuses = store.statuses()?;
    let v = content().verse(verse)?;
    let mut out = format!(
        "{}\n{}\n\nWords (original | dictionary form | literal English | parsing code | Arabic | learner's status):\n",
        content().title(verse)?,
        v.text()
    );
    for w in &v.words {
        let lemma = content().lemma(&w.lemma_id)?;
        let status = match statuses.get(&w.lemma_id) {
            _ if !lemma.is_vocabulary() => "name",
            None | Some(Status::New) => "new",
            Some(Status::Learning) => "learning",
            Some(Status::Known) => "known",
        };
        writeln!(
            out,
            "{}. {} | {} | {} | {} | {} | {status}",
            w.n,
            w.text,
            lemma.lemma,
            meaning(w, lemma),
            w.morph,
            w.arabic.as_deref().unwrap_or("-")
        )?;
    }
    write!(
        out,
        "\nVan Dyck Arabic translation (for checking; don't quote it unless asked):\n{}",
        v.arabic
    )?;
    Ok(out)
}

/// The literal English and, for a word with several meanings, the one it has here.
fn meaning(word: &Word, lemma: &Lemma) -> String {
    match word.sense.and_then(|i| lemma.senses.get(i)) {
        Some(sense) => format!("{} (here: {})", word.gloss, sense.meaning),
        None => word.gloss.clone(),
    }
}

/// What is already known about the learner: their notes, and the words they keep forgetting.
pub fn learner_notes(store: &Store) -> Result<String> {
    let mut out = String::from("Notes about this learner from earlier sessions:\n");
    for note in store.memory.notes()? {
        let text = if note.text.is_empty() {
            "(nothing yet)"
        } else {
            &note.text
        };
        write!(out, "\n[{}]\n{text}\n", note.topic.name())?;
    }
    let forgotten = store.most_forgotten()?;
    if !forgotten.is_empty() {
        let words: Vec<_> = forgotten
            .iter()
            .map(|(lemma, times)| format!("{} ({times}×)", lemma.lemma))
            .collect();
        write!(
            out,
            "\nForgotten most often in review: {}\n",
            words.join(", ")
        )?;
    }
    Ok(out)
}

/// A complete question that can be pasted into any assistant.
pub fn question(store: &Store, verse: &str, question: &str) -> Result<String> {
    build(store, verse, question, "")
}

/// The same question for Claude inside the app, which can also save what it learns about the learner.
pub fn question_with_memory(store: &Store, verse: &str, question: &str) -> Result<String> {
    let how = format!(
        "\n{MEMORY_RULES}\nTo update a note, end your reply with its complete new text, like this. \
Leave this out when nothing changed, and don't mention it in your reply.\n\
<memory topic=\"weaknesses\">\n- ...\n</memory>\n"
    );
    build(store, verse, question, &how)
}

fn build(store: &Store, verse: &str, question: &str, memory_rules: &str) -> Result<String> {
    let mut out = format!(
        "{TUTOR_RULES}\n{memory_rules}\n{}\n{}\n",
        learner_notes(store)?,
        verse_notes(store, verse)?
    );
    if let Some(attempt) = store.latest_attempt(verse)? {
        write!(out, "\nThe learner's translation:\n{}\n", attempt.text)?;
    }
    let question = match question.trim() {
        "" => "Please check my translation and help me improve it.",
        q => q,
    };
    write!(out, "\nThe learner's question:\n{question}")?;
    Ok(out)
}
