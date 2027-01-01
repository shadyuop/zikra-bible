//! Pictures and recordings. Each is downloaded from Hinneh once, checked, and kept beside the progress file.

use std::{
    collections::HashMap,
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::{
        LazyLock,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
    thread,
    time::Duration,
};

use flate2::read::ZlibDecoder;
use sha2::{Digest, Sha256};

use crate::{Chapter, Result};

const SITE: &str = "https://hinneh.us";
const MAX_BYTES: u64 = 20_000_000;
const DOWNLOADS_AT_ONCE: usize = 4;

/// File name here: (path on the site, SHA-256).
static FILES: LazyLock<HashMap<String, (String, String)>> = LazyLock::new(|| {
    let mut list = String::new();
    ZlibDecoder::new(&include_bytes!("../../../data/media.pack")[..])
        .read_to_string(&mut list)
        .expect("data/media.pack lists every file");
    list.lines()
        .map(|line| {
            // A recording's path follows from its checksum, so it isn't listed.
            let (sha, path) = match line.split_once(' ') {
                Some((sha, path)) => (sha, path.to_string()),
                None => (
                    line,
                    format!("/audio-chirho/sha256-chirho/{line}-chirho.mp3"),
                ),
            };
            let extension = path.rsplit('.').next().unwrap_or_default();
            let name = format!("{}.{extension}", &sha[..16]);
            (name, (path, sha.to_string()))
        })
        .collect()
});

pub struct Media {
    dir: PathBuf,
    agent: ureq::Agent,
    /// Counts chapter requests, so that opening another chapter stops the one before.
    request: AtomicU64,
}

impl Media {
    /// Keeps the files in a `media` folder beside the progress file.
    pub fn beside(db_path: &Path) -> Result<Self> {
        let dir = db_path.parent().unwrap_or(Path::new(".")).join("media");
        fs::create_dir_all(&dir)?;
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(30)))
            .user_agent("bible-languages-study")
            .build()
            .into();
        Ok(Self {
            dir,
            agent,
            request: AtomicU64::new(0),
        })
    }

    pub fn read(&self, file: &str) -> Result<Vec<u8>> {
        // Only listed names are accepted, so a request can't reach other files.
        let (site_path, sha) = FILES.get(file).ok_or("unknown picture or recording")?;
        let path = self.dir.join(file);
        if let Ok(bytes) = fs::read(&path) {
            return Ok(bytes);
        }
        let bytes = self
            .agent
            .get(format!("{SITE}{site_path}"))
            .call()?
            .body_mut()
            .with_config()
            .limit(MAX_BYTES)
            .read_to_vec()?;
        let found: String = Sha256::digest(&bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        if found != *sha {
            return Err(format!("{file} didn't match its published checksum").into());
        }
        // Moved into place whole. Two downloads of one file use separate drafts.
        static DRAFT: AtomicU64 = AtomicU64::new(0);
        let draft = self.dir.join(format!(
            "{file}.{}.part",
            DRAFT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::write(&draft, &bytes)?;
        fs::rename(draft, path)?;
        Ok(bytes)
    }

    /// Downloads what a chapter still needs, so that it also works offline. Returns how many files failed.
    pub fn prepare(&self, chapter: &Chapter) -> usize {
        let mine = self.request.fetch_add(1, Ordering::SeqCst) + 1;
        let mut files = chapter.media();
        files.sort_unstable();
        files.dedup();
        files.retain(|f| !self.dir.join(f).exists());
        let (next, failed) = (AtomicUsize::new(0), AtomicUsize::new(0));
        thread::scope(|s| {
            for _ in 0..DOWNLOADS_AT_ONCE {
                s.spawn(|| {
                    while let Some(file) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
                        // Offline, or another chapter was opened.
                        if failed.load(Ordering::Relaxed) >= DOWNLOADS_AT_ONCE
                            || self.request.load(Ordering::SeqCst) != mine
                        {
                            break;
                        }
                        if self.read(file).is_err() {
                            failed.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                });
            }
        });
        failed.into_inner()
    }
}

/// The content type for a file's extension.
pub fn media_type(file: &str) -> &'static str {
    match file.rsplit('.').next() {
        Some("webp") => "image/webp",
        Some("mp3") => "audio/mpeg",
        Some("png") => "image/png",
        _ => "application/octet-stream",
    }
}
