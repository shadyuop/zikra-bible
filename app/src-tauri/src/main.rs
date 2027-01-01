#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod claude;

use std::{
    fs,
    sync::{Arc, Mutex, PoisonError},
    thread,
};

use serde_json::Value;
use study_core::{
    Answer, Media, Store, content, default_db_path, dispatch, media_type, now, question_with_memory,
};
use tauri::{AppHandle, Manager, State, http::Response};
use tauri_plugin_dialog::DialogExt;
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
        Ok((s.memory.notes()?, question_with_memory(s, &verse, &text)?))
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
        .add_filter("Zikra Bible", &["json"]);
    let Some(path) = dialog.blocking_save_file() else {
        return Ok(false);
    };
    let path = path.into_path().map_err(|e| e.to_string())?;
    fs::write(path, file).map_err(|e| format!("The file couldn’t be saved: {e}"))?;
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

#[tauri::command]
fn open_assistant(url: &str, app: AppHandle) -> Result<(), String> {
    if !ASSISTANTS.contains(&url) {
        return Err("unknown assistant".into());
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

fn main() -> study_core::Result<()> {
    let path = default_db_path()?;
    let store = Store::open(&path)?;
    let media = Arc::new(Media::beside(&path)?);
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(Mutex::new(store))
        .manage(media)
        .register_asynchronous_uri_scheme_protocol("media", |context, request, responder| {
            let media = context.app_handle().state::<Arc<Media>>().inner().clone();
            let file = request.uri().path().trim_start_matches('/').to_string();
            thread::spawn(move || {
                let response = Response::builder().header("Access-Control-Allow-Origin", "*");
                let response = match media.read(&file) {
                    Ok(bytes) => response
                        .header("Content-Type", media_type(&file))
                        .body(bytes),
                    Err(e) => response.status(404).body(e.to_string().into_bytes()),
                };
                responder.respond(response.expect("the headers are fixed and valid"));
            });
        })
        .invoke_handler(tauri::generate_handler![
            call,
            ask_claude,
            open_assistant,
            open_memory_folder,
            prepare_chapter,
            save_progress
        ])
        .run(tauri::generate_context!())?;
    Ok(())
}
