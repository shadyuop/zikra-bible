//! Newer versions of the app, from a list that the website makes from the newest GitHub release.

use std::time::Duration;

use serde::Deserialize;
use tauri::AppHandle;

/// An Android file may only come from this project's releases.
#[cfg(mobile)]
const FILES: &str = "https://github.com/shadyuop/zikra-bible/releases/download/";

/// The part of the list read here. The updater plugin reads the rest.
#[derive(Deserialize)]
struct Newest {
    version: semver::Version,
    #[cfg(mobile)]
    android: Option<String>,
}

fn newest(app: &AppHandle) -> study_core::Result<Newest> {
    let list = app
        .config()
        .plugins
        .0
        .get("updater")
        .and_then(|u| u["endpoints"][0].as_str())
        .ok_or("the app doesn’t know where to look")?;
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .into();
    let text = agent.get(list).call()?.body_mut().read_to_string()?;
    Ok(serde_json::from_str(&text)?)
}

/// The number of a newer version, if there is one.
#[tauri::command(async)]
pub fn find_update(app: AppHandle) -> Result<Option<String>, String> {
    let newest =
        newest(&app).map_err(|e| format!("The app couldn’t check for a new version: {e}"))?;
    Ok((newest.version > app.package_info().version).then(|| newest.version.to_string()))
}

/// Replaces the app with the newest version and opens it again. The file's signature is checked first.
#[cfg(desktop)]
#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    use tauri_plugin_updater::UpdaterExt;
    let install = async {
        if let Some(update) = app.updater()?.check().await? {
            update.download_and_install(|_, _| {}, || {}).await?;
            open_again(&app);
        }
        Ok::<_, tauri_plugin_updater::Error>(())
    };
    install
        .await
        .map_err(|e| format!("The new version couldn’t be installed: {e}"))
}

/// On a Mac, `restart` opens the app behind the other windows, so this opens it in front.
#[cfg(desktop)]
fn open_again(app: &AppHandle) -> ! {
    #[cfg(target_os = "macos")]
    if let Ok(program) = std::env::current_exe()
        && let Some(bundle) = program
            .ancestors()
            .find(|p| p.extension().is_some_and(|e| e == "app"))
        && std::process::Command::new("/usr/bin/open")
            .arg("-n")
            .arg(bundle)
            .status()
            .is_ok_and(|s| s.success())
    {
        app.cleanup_before_exit();
        std::process::exit(0);
    }
    app.restart()
}

/// Android installs apps itself, so this downloads the file in the browser.
#[cfg(mobile)]
#[tauri::command(async)]
pub fn install_update(app: AppHandle) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let file = newest(&app)
        .map_err(|e| e.to_string())?
        .android
        .filter(|url| url.starts_with(FILES))
        .ok_or("The new version has no Android file yet.")?;
    app.opener()
        .open_url(file, None::<&str>)
        .map_err(|e| e.to_string())
}
