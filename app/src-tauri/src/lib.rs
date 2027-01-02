//! The app around the screens, on computers and phones.

mod claude;
mod update;

use std::{
    io::Write,
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError},
    thread,
};

use serde_json::Value;
use study_core::{
    Answer, FEEDBACK_FORM, Media, Outbox, Store, content, default_db_path, dispatch, media_type,
    now, part, question,
};
use tauri::{AppHandle, Manager, State, http::Response};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_fs::{FsExt, OpenOptions};
use tauri_plugin_opener::OpenerExt;

const ASSISTANTS: [&str; 3] = [
    "https://claude.ai/new",
    "https://chatgpt.com/",
    "https://gemini.google.com/app",
];

type Shared = Mutex<Store>;

fn with_store<T>(
    store: &Shared,
    f: impl FnOnce(&mut Store) -> study_core::Result<T>,
) -> Result<T, String> {
    f(&mut store.lock().unwrap_or_else(PoisonError::into_inner)).map_err(|e| e.to_string())
}

#[tauri::command]
fn call(request: Value, store: State<Shared>) -> Result<Value, String> {
    with_store(&store, |s| dispatch(s, request))
}

#[tauri::command]
async fn ask_claude(
    verse: String,
    text: String,
    store: State<'_, Shared>,
) -> Result<Answer, String> {
    let (shown, prompt) = with_store(&store, |s| {
        Ok((s.memory.notes()?, question(s, &verse, &text)?))
    })?;
    let reply = claude::ask(&claude::find()?, &prompt).await?;
    with_store(&store, |s| Ok(s.memory.take_updates(&shown, &reply)))
}

#[tauri::command]
fn open_memory_folder(app: AppHandle, store: State<Shared>) -> Result<(), String> {
    let dir = with_store(&store, |s| Ok(s.memory.dir().to_path_buf()))?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

/// Asks where to save the progress file. False if the learner cancels.
#[tauri::command]
async fn save_progress(
    name: &str,
    app: AppHandle,
    store: State<'_, Shared>,
) -> Result<bool, String> {
    let file = with_store(&store, |s| s.export(now()))?;
    let dialog = app
        .dialog()
        .file()
        .set_file_name(name)
        .add_filter("Sirag Bible", &["json"]);
    let Some(path) = dialog.blocking_save_file() else {
        return Ok(false);
    };
    // On Android the place chosen isn't an ordinary path, so the plugin opens it.
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    app.fs()
        .open(path, options)
        .and_then(|mut f| f.write_all(file.as_bytes()))
        .map_err(|e| format!("The file couldn’t be saved: {e}"))?;
    Ok(true)
}

/// Downloads a chapter's pictures and recordings in the background.
#[tauri::command]
fn prepare_chapter(book: &str, number: u32, media: State<Arc<Media>>) -> Result<(), String> {
    let chapter = content().chapter(book, number).map_err(|e| e.to_string())?;
    let media = media.inner().clone();
    thread::spawn(move || media.prepare(&chapter));
    Ok(())
}

/// Sends the feedback that is waiting and returns how many messages still wait.
#[tauri::command(async)]
fn send_messages(store: State<Shared>, outbox: State<Outbox>) -> Result<usize, String> {
    outbox.send(&store).map_err(|e| e.to_string())
}

#[tauri::command]
fn open_page(url: &str, app: AppHandle) -> Result<(), String> {
    if !ASSISTANTS.contains(&url) {
        return Err("unknown page".into());
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

/// A phone gives each app its own folder. On a computer, Claude's connection looks in the same place.
fn db_path(app: &AppHandle) -> study_core::Result<PathBuf> {
    if cfg!(mobile) {
        Ok(app.path().app_data_dir()?.join("study.db"))
    } else {
        default_db_path()
    }
}

fn open_progress(app: &AppHandle) -> study_core::Result<()> {
    let path = db_path(app)?;
    app.manage(Mutex::new(Store::open(&path)?));
    app.manage(Arc::new(Media::beside(&path)?));
    app.manage(Outbox::new(FEEDBACK_FORM));
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "macos")]
    update::take_new_name();
    let app = tauri::Builder::default();
    #[cfg(desktop)]
    let app = app.plugin(tauri_plugin_updater::Builder::new().build());
    app.plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| open_progress(app.handle()).map_err(|e| e as _))
        .register_asynchronous_uri_scheme_protocol("media", |context, request, responder| {
            let media = context.app_handle().state::<Arc<Media>>().inner().clone();
            let file = request.uri().path().trim_start_matches('/').to_string();
            let part = request.uri().query().and_then(part);
            thread::spawn(move || {
                let response = Response::builder().header("Access-Control-Allow-Origin", "*");
                let response = match part.map_or_else(
                    || media.read(&file),
                    |(from, to)| media.read_part(&file, from, to),
                ) {
                    Ok(bytes) => response
                        .header("Content-Type", media_type(&file))
                        .body(bytes),
                    Err(e) => response.status(404).body(e.to_string().into_bytes()),
                };
                responder.respond(response.expect("the headers are fixed and valid"));
                if part.is_some() {
                    let _ = media.keep(&file); // For listening offline. Without internet, next time.
                }
            });
        })
        .invoke_handler(tauri::generate_handler![
            call,
            ask_claude,
            open_page,
            open_memory_folder,
            prepare_chapter,
            save_progress,
            send_messages,
            update::find_update,
            update::install_update
        ])
        .run(tauri::generate_context!())
        .expect("the app starts");
}
