//! Pictures and recordings. Each is downloaded from Hinneh or the Internet Archive once, checked, and kept beside the progress file.

use std::{
    collections::{HashMap, HashSet},
    fs,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::{
        Condvar, LazyLock, Mutex,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
    thread,
    time::Duration,
};

use flate2::read::ZlibDecoder;
use sha1::Sha1;
use sha2::{Digest, Sha256};

use crate::{Chapter, Result};

const SITE: &str = "https://hinneh.us";
const MAX_BYTES: u64 = 20_000_000;
const DOWNLOADS_AT_ONCE: usize = 4;
/// The Internet Archive picks a server for each request, and sometimes one of them doesn't answer.
const TRIES: usize = 3;

/// File name here: (path at Hinneh or a whole address, SHA-256 or for the Internet Archive SHA-1).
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
    /// Files being downloaded now, so that none is downloaded twice at once.
    active: Mutex<HashSet<String>>,
    finished: Condvar,
}

impl Media {
    /// Keeps the files in a `media` folder beside the progress file.
    pub fn beside(db_path: &Path) -> Result<Self> {
        let dir = db_path.parent().unwrap_or(Path::new(".")).join("media");
        fs::create_dir_all(&dir)?;
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(900)))
            .timeout_connect(Some(Duration::from_secs(5)))
            .user_agent("bible-languages-study")
            .build()
            .into();
        Ok(Self {
            dir,
            agent,
            request: AtomicU64::new(0),
            active: Mutex::default(),
            finished: Condvar::new(),
        })
    }

    pub fn read(&self, file: &str) -> Result<Vec<u8>> {
        // Only listed names are accepted, so a request can't reach other files.
        let (site_path, sha) = FILES.get(file).ok_or("unknown picture or recording")?;
        let path = self.dir.join(file);
        if let Ok(bytes) = fs::read(&path) {
            return Ok(bytes);
        }
        let mut active = self.active.lock().unwrap();
        while !active.insert(file.to_string()) {
            active = self.finished.wait(active).unwrap();
        }
        drop(active);
        // It may have arrived while this request waited for another one.
        let result = fs::read(&path).or_else(|_| self.download(site_path, sha, file));
        self.active.lock().unwrap().remove(file);
        self.finished.notify_all();
        result
    }

    /// The bytes `from` to `to` of a file, without waiting for the rest. They can't be checked against its
    /// checksum, so they are only answered, never kept. `keep` downloads the whole file.
    pub fn read_part(&self, file: &str, from: u64, to: u64) -> Result<Vec<u8>> {
        let (site_path, _) = FILES.get(file).ok_or("unknown picture or recording")?;
        if to < from || to - from > MAX_BYTES {
            return Err("unusable range".into());
        }
        let length = to - from + 1;
        if let Ok(mut whole) = fs::File::open(self.dir.join(file)) {
            let mut bytes = Vec::new();
            whole.seek(SeekFrom::Start(from))?;
            whole.take(length).read_to_end(&mut bytes)?;
            return Ok(bytes);
        }
        self.fetch(site_path, Some((from, to)))
    }

    /// Downloads a file if it isn't here yet.
    pub fn keep(&self, file: &str) -> Result<()> {
        if !self.dir.join(file).exists() {
            self.read(file)?;
        }
        Ok(())
    }

    fn fetch(&self, site_path: &str, part: Option<(u64, u64)>) -> Result<Vec<u8>> {
        let address = if site_path.starts_with("https://") {
            site_path.to_string()
        } else {
            format!("{SITE}{site_path}")
        };
        let once = || -> std::result::Result<Vec<u8>, ureq::Error> {
            let mut request = self.agent.get(&address);
            if let Some((from, to)) = part {
                request = request.header("Range", format!("bytes={from}-{to}"));
            }
            let mut response = request.call()?;
            // A server may answer a request for a part with the whole file.
            let whole = part.filter(|_| response.status() != 206);
            let mut bytes = response
                .body_mut()
                .with_config()
                .limit(MAX_BYTES)
                .read_to_vec()?;
            if let Some((from, to)) = whole {
                bytes.truncate(to as usize + 1);
                bytes.drain(..bytes.len().min(from as usize));
            }
            Ok(bytes)
        };
        let mut result = once();
        for _ in 1..TRIES {
            match result {
                Ok(_) | Err(ureq::Error::StatusCode(..500) | ureq::Error::HostNotFound) => break,
                Err(_) => result = once(),
            }
        }
        Ok(result?)
    }

    fn download(&self, site_path: &str, sha: &str, file: &str) -> Result<Vec<u8>> {
        let bytes = self.fetch(site_path, None)?;
        let found = if sha.len() == 40 {
            hex(&Sha1::digest(&bytes))
        } else {
            hex(&Sha256::digest(&bytes))
        };
        if found != sha {
            return Err(format!("{file} didn't match its published checksum").into());
        }
        // Moved into place whole. Two downloads of one file use separate drafts.
        static DRAFT: AtomicU64 = AtomicU64::new(0);
        let draft = self.dir.join(format!(
            "{file}.{}.part",
            DRAFT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::write(&draft, &bytes)?;
        fs::rename(draft, self.dir.join(file))?;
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

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The range in a request such as `bytes=100-200`.
pub fn part(query: &str) -> Option<(u64, u64)> {
    let (from, to) = query.strip_prefix("bytes=")?.split_once('-')?;
    Some((from.parse().ok()?, to.parse().ok()?))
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
