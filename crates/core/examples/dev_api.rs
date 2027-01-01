//! Serves the app's requests on this computer, so the screens can be tested in a browser.
//! Uses a temporary file, never the learner's real progress, unless STUDY_DB is set.

use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    sync::{Arc, Mutex},
    thread,
};

use study_core::{Media, Result, Store, dispatch, media_type};

fn main() -> Result<()> {
    let path = std::env::var_os("STUDY_DB").map_or_else(
        || std::env::temp_dir().join("bible-study-dev/study.db"),
        Into::into,
    );
    let shared = Arc::new((Mutex::new(Store::open(&path)?), Media::beside(&path)?));
    let listener = TcpListener::bind("127.0.0.1:1421")?;
    println!(
        "Development API on 127.0.0.1:1421, using {}",
        path.display()
    );
    for stream in listener.incoming() {
        let shared = shared.clone();
        thread::spawn(move || {
            if let Err(e) = stream
                .map_err(Into::into)
                .and_then(|s| answer(s, &shared.0, &shared.1))
            {
                eprintln!("{e}");
            }
        });
    }
    Ok(())
}

fn answer(mut stream: TcpStream, store: &Mutex<Store>, media: &Media) -> Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut first = String::new();
    reader.read_line(&mut first)?;
    let mut length = 0;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 || line.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse()?;
        }
    }
    let file = first
        .strip_prefix("GET /media/")
        .and_then(|rest| rest.split(' ').next());
    let (kind, result) = if let Some(file) = file {
        (media_type(file), media.read(file))
    } else {
        let mut body = vec![0; length];
        reader.read_exact(&mut body)?;
        let result = serde_json::from_slice(&body)
            .map_err(Into::into)
            .and_then(|r| dispatch(&mut *store.lock().map_err(|e| e.to_string())?, r));
        (
            "application/json",
            result.map(|v| v.to_string().into_bytes()),
        )
    };
    let (status, body) = match result {
        Ok(body) => ("200 OK", body),
        Err(e) => ("400 Bad Request", e.to_string().into_bytes()),
    };
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(&body)?;
    Ok(())
}
