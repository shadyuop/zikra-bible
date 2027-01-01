//! Serves the app's requests on this computer, so the screens can be tested in a browser.
//! Uses a temporary file, never the learner's real progress, unless STUDY_DB is set.
//! Feedback goes to FEEDBACK_FORM, and without that it waits as if there were no internet.

use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    sync::{Arc, Mutex},
    thread,
};

use study_core::{Media, Outbox, Result, Store, dispatch, media_type, part};

fn main() -> Result<()> {
    let path = std::env::var_os("STUDY_DB").map_or_else(
        || std::env::temp_dir().join("bible-study-dev/study.db"),
        Into::into,
    );
    let form = std::env::var("FEEDBACK_FORM").unwrap_or_else(|_| "http://127.0.0.1:9/".into());
    let shared = Arc::new((
        Mutex::new(Store::open(&path)?),
        Media::beside(&path)?,
        Outbox::new(form),
    ));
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
                .and_then(|s| answer(s, &shared.0, &shared.1, &shared.2))
            {
                eprintln!("{e}");
            }
        });
    }
    Ok(())
}

fn answer(
    mut stream: TcpStream,
    store: &Mutex<Store>,
    media: &Media,
    outbox: &Outbox,
) -> Result<()> {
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
        let (file, query) = file.split_once('?').unwrap_or((file, ""));
        let result = part(query).map_or_else(
            || media.read(file),
            |(from, to)| media.read_part(file, from, to),
        );
        (media_type(file), result)
    } else {
        let mut body = vec![0; length];
        reader.read_exact(&mut body)?;
        let request: serde_json::Value = serde_json::from_slice(&body)?;
        let result = if request["cmd"] == "send_messages" {
            outbox.send(store).map(Into::into)
        } else {
            dispatch(&mut *store.lock().map_err(|e| e.to_string())?, request)
        };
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
