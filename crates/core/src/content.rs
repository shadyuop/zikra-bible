//! The fixed text. `tools/build_bible.py` describes how it is packed.

use std::{collections::BTreeMap, io::Read, sync::LazyLock};

use flate2::read::ZlibDecoder;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

static PACK: &[u8] = include_bytes!("../../../data/bible.pack");

/// Whole-verse translations beside the Van Dyck and the World English Bible, by the name used in `Verse::others`.
/// `tools/build_translations.py` describes how they are packed.
static OTHERS: LazyLock<Vec<(&str, Translation)>> = LazyLock::new(|| {
    macro_rules! packs {
        ($($name:literal)*) => {
            vec![$(($name, Translation::new(include_bytes!(concat!("../../../data/", $name, ".pack"))))),*]
        };
    }
    packs!("mushtaraka" "hayat" "bsb" "kjv" "lsv" "fbv")
});

struct Translation {
    /// Where each chapter of each book starts, and its length.
    index: BTreeMap<String, Vec<(usize, usize)>>,
    chapters: &'static [u8],
}

impl Translation {
    fn new(pack: &'static [u8]) -> Self {
        let (index, chapters) = opened(pack);
        Self {
            index: unpack(index).expect("the translation has an index"),
            chapters,
        }
    }

    fn chapter(&self, book: &str, number: u32) -> crate::Result<Vec<String>> {
        let (at, length) = self.index[book][number as usize - 1];
        unpack(&self.chapters[at..at + length])
    }
}

/// A packed file's index, and what comes after it.
fn opened(pack: &'static [u8]) -> (&'static [u8], &'static [u8]) {
    let (length, rest) = pack.split_at(4);
    rest.split_at(u32::from_le_bytes(length.try_into().expect("four bytes")) as usize)
}

static CONTENT: LazyLock<Content> = LazyLock::new(|| {
    let (index, chapters) = opened(PACK);
    let Index { books, lemmas } = unpack(index).expect("data/bible.pack matches the content types");
    Content {
        books,
        lemmas,
        chapters,
    }
});

pub fn content() -> &'static Content {
    &CONTENT
}

fn unpack<T: DeserializeOwned>(packed: &[u8]) -> crate::Result<T> {
    let mut json = Vec::new();
    ZlibDecoder::new(packed).read_to_end(&mut json)?;
    Ok(serde_json::from_slice(&json)?)
}

#[derive(Deserialize)]
struct Index {
    books: Vec<Book>,
    lemmas: BTreeMap<String, Lemma>,
}

/// The books and the dictionary. Chapters are unpacked when asked for.
pub struct Content {
    pub books: Vec<Book>,
    pub lemmas: BTreeMap<String, Lemma>,
    chapters: &'static [u8],
}

impl Content {
    /// Finds a book by its code ("1Sa"), or its English or Arabic name.
    pub fn book(&self, name: &str) -> crate::Result<&Book> {
        let name = name.trim();
        self.books
            .iter()
            .find(|b| {
                b.id.eq_ignore_ascii_case(name)
                    || b.name.eq_ignore_ascii_case(name)
                    || b.arabic == name
            })
            .ok_or_else(|| format!("no book called {name}").into())
    }

    fn outline(&self, book: &str, number: u32) -> crate::Result<(&Book, &Outline)> {
        let book = self.book(book)?;
        let outline = (number as usize)
            .checked_sub(1)
            .and_then(|i| book.chapters.get(i))
            .ok_or_else(|| format!("{} has no chapter {number}", book.name))?;
        Ok((book, outline))
    }

    pub fn chapter(&self, book: &str, number: u32) -> crate::Result<Chapter> {
        let (book, o) = self.outline(book, number)?;
        let mut chapter: Chapter = unpack(&self.chapters[o.at..o.at + o.length])?;
        for (name, translation) in OTHERS.iter() {
            let texts = translation.chapter(&book.id, number)?;
            for (verse, text) in chapter.verses.iter_mut().zip(texts) {
                verse.others.insert(name.to_string(), text);
            }
        }
        Ok(chapter)
    }

    /// `id` is a reference such as "Gen.1.2".
    pub fn verse(&self, id: &str) -> crate::Result<Verse> {
        self.title(id)?;
        let (book, chapter, number) = place(id)?;
        self.chapter(book, chapter)?
            .verses
            .into_iter()
            .nth(number as usize - 1)
            .ok_or_else(|| format!("no verse {id}").into())
    }

    /// "Gen.1.2" as "Genesis 1:2". Fails if there is no such verse.
    pub fn title(&self, id: &str) -> crate::Result<String> {
        let (code, chapter, number) = place(id)?;
        let (book, outline) = self.outline(code, chapter)?;
        if book.id != code || !(1..=outline.verses).contains(&number) {
            return Err(format!("no verse {id}").into());
        }
        Ok(format!("{} {chapter}:{number}", book.name))
    }

    pub fn lemma(&self, id: &str) -> crate::Result<&Lemma> {
        self.lemmas
            .get(id)
            .ok_or_else(|| format!("unknown word {id}").into())
    }
}

/// "Gen.1.2" as its book, chapter and verse.
fn place(id: &str) -> crate::Result<(&str, u32, u32)> {
    let parts: Vec<_> = id.split('.').collect();
    if let [book, chapter, verse] = parts[..]
        && let (Ok(chapter), Ok(verse)) = (chapter.parse(), verse.parse())
    {
        return Ok((book, chapter, verse));
    }
    Err(format!("{id} isn't a verse reference").into())
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Book {
    pub id: String,
    pub name: String,
    pub arabic: String,
    pub testament: Testament,
    pub chapters: Vec<Outline>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Testament {
    /// Hebrew, with a little Aramaic.
    Old,
    /// Greek.
    New,
}

/// What is known about a chapter without unpacking it.
#[derive(Debug, Serialize, Deserialize)]
pub struct Outline {
    pub verses: u32,
    /// Each dictionary word's position in the sorted dictionary, and how often the chapter uses it.
    #[serde(skip_serializing)]
    pub uses: Vec<(usize, u32)>,
    #[serde(skip_serializing)]
    at: usize,
    #[serde(skip_serializing)]
    length: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Chapter {
    pub book: String,
    pub number: u32,
    pub verses: Vec<Verse>,
}

impl Chapter {
    /// Every picture and recording the chapter's screens use.
    pub fn media(&self) -> Vec<String> {
        let mut files = Vec::new();
        for verse in &self.verses {
            files.extend(verse.scene.as_ref().map(|p| p.file.as_str()));
            files.extend(verse.readings.iter().map(|r| r.file.as_str()));
            for word in &verse.words {
                files.extend(word.icon.as_ref().map(|p| p.file.as_str()));
                files.extend(word.audio.as_ref().map(|r| r.file.as_str()));
            }
        }
        files.into_iter().map(String::from).collect()
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Verse {
    pub id: String,
    pub number: u32,
    /// The full Van Dyck translation.
    pub arabic: String,
    /// The other whole-verse translations by name, such as "bsb". Empty where one leaves the verse out.
    /// Verses that one prints together have the same text, marked with their range.
    #[serde(default)]
    pub others: BTreeMap<String, String>,
    /// The World English Bible. Empty if it leaves the verse out.
    pub english: String,
    /// The Bohairic New Testament. Empty in the Old Testament.
    pub coptic: String,
    pub words: Vec<Word>,
    pub scene: Option<Picture>,
    /// Greek words that modern editions have here and this text doesn't.
    #[serde(default)]
    pub left_out: Vec<String>,
    /// The whole verse, read by a person. Empty if there is none.
    pub readings: Vec<Recording>,
}

impl Verse {
    /// Dictionary words in reading order, without repeats.
    pub fn lemma_ids(&self) -> Vec<&str> {
        let mut ids: Vec<&str> = Vec::new();
        for word in &self.words {
            if !ids.contains(&word.lemma_id.as_str()) {
                ids.push(&word.lemma_id);
            }
        }
        ids
    }

    pub fn text(&self) -> String {
        let words: Vec<_> = self.words.iter().map(|w| w.text.as_str()).collect();
        words.join(" ")
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Word {
    pub n: u32,
    pub text: String,
    /// The word split where small words and pronouns are attached, in the order `morph` describes them.
    pub parts: Vec<Part>,
    pub kind: Kind,
    pub translit: String,
    pub gloss: String,
    pub lemma_id: String,
    /// Which of the dictionary word's `senses` it has here.
    #[serde(default)]
    pub sense: Option<usize>,
    pub morph: String,
    /// For Greek: what modern editions have instead, where it changes the meaning.
    #[serde(default)]
    pub modern: Option<Modern>,
    /// The Van Dyck's words for it. Empty if that translation has none.
    pub arabic: Option<String>,
    /// What it says in Arabic, as close to the original as possible: "-" for a mark of the object.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub literal: Option<String>,
    pub audio: Option<Recording>,
    pub icon: Option<Picture>,
}

/// A modern edition's word. Both are empty if it leaves the word out.
#[derive(Debug, Serialize, Deserialize)]
pub struct Modern {
    pub text: Option<String>,
    pub gloss: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Part {
    pub text: String,
    pub kind: Kind,
}

/// The word classes shown in colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Noun,
    Name,
    Verb,
    Adjective,
    Number,
    Preposition,
    Pronoun,
    And,
    Article,
    Particle,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Picture {
    pub file: String,
    pub alt: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Recording {
    pub file: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Lemma {
    pub id: String,
    pub lemma: String,
    pub kind: Kind,
    pub glosses: Vec<String>,
    /// Uses in each book, by the book's code.
    pub counts: BTreeMap<String, u32>,
    pub icon: Option<Picture>,
    pub example: Example,
    /// The most common first. Empty if the word has only one.
    #[serde(default)]
    pub senses: Vec<Sense>,
    /// What the dictionary says a word without `senses` can mean.
    #[serde(default)]
    pub definitions: Vec<Definitions>,
    #[serde(default)]
    pub related: Option<Related>,
    #[serde(default)]
    pub family: Vec<String>,
    #[serde(default)]
    pub root: Option<String>,
    /// For Greek: the Hebrew words that the Greek Old Testament translates with it, the commonest first.
    #[serde(default)]
    pub hebrew: Vec<String>,
}

impl Lemma {
    /// Names are read, not studied: they don't count as vocabulary.
    pub fn is_vocabulary(&self) -> bool {
        self.kind != Kind::Name
    }
}

/// Dictionary meanings, for a verb those of one stem such as "Piel".
#[derive(Debug, Serialize, Deserialize)]
pub struct Definitions {
    pub stem: Option<String>,
    pub meanings: Vec<String>,
}

/// One of a word's meanings.
#[derive(Debug, Serialize, Deserialize)]
pub struct Sense {
    pub meaning: String,
    pub count: u32,
    pub example: Example,
}

/// One place where the word is used.
#[derive(Debug, Serialize, Deserialize)]
pub struct Example {
    pub verse: String,
    pub text: String,
    pub arabic: Option<String>,
    /// As in `Word`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub literal: Option<String>,
    pub audio: Option<Recording>,
}

/// An Arabic word related to, or easily confused with, this one.
#[derive(Debug, Serialize, Deserialize)]
pub struct Related {
    pub kind: RelatedKind,
    pub arabic: String,
    pub meaning: String,
    pub note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RelatedKind {
    Same,
    Shifted,
    Lookalike,
}
