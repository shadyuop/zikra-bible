//! Asks Claude through the Claude Code command on this computer, using its own sign-in.

use std::{
    env,
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};

use tokio::{io::AsyncWriteExt, process::Command, time::timeout};

const WAIT: Duration = Duration::from_secs(120);

/// Apps opened from Finder don't get the terminal's PATH, so the usual places are checked too.
pub fn find() -> Result<PathBuf, String> {
    let home = env::home_dir().unwrap_or_default();
    let path = env::var_os("PATH").unwrap_or_default();
    [home.join(".local/bin"), "/opt/homebrew/bin".into(), "/usr/local/bin".into()]
        .into_iter()
        .chain(env::split_paths(&path))
        .map(|dir| dir.join(format!("claude{}", env::consts::EXE_SUFFIX)))
        .find(|file| file.is_file())
        .ok_or_else(|| "Claude Code isn't installed on this computer. Install it and sign in, or use “Copy and open” instead.".into())
}

pub async fn ask(program: &Path, prompt: &str) -> Result<String, String> {
    let mut command = Command::new(program);
    // Without this, Windows opens a black console window for every question.
    #[cfg(windows)]
    command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    let mut child = command
        // Answers only: no tools, no saved sessions, and none of the user's own Claude Code setup.
        .args([
            "--print",
            "--tools",
            "",
            "--strict-mcp-config",
            "--safe-mode",
            "--no-session-persistence",
        ])
        // With a key set, Claude Code would bill the API instead of using the sign-in.
        .env_remove("ANTHROPIC_API_KEY")
        .current_dir(env::temp_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| format!("Claude Code couldn't start: {e}"))?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or("Claude Code didn't accept the question")?;
    let run = async {
        // If it quits before reading everything, its own message below explains why.
        let _ = stdin.write_all(prompt.as_bytes()).await;
        drop(stdin);
        child.wait_with_output().await
    };
    let output = timeout(WAIT, run)
        .await
        .map_err(|_| "Claude took longer than two minutes. Try again.".to_string())?
        .map_err(|e| e.to_string())?;
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).trim().to_string();
    let answer = text(&output.stdout);
    match (output.status.success(), answer.is_empty()) {
        (true, false) => Ok(answer),
        (true, true) => Err("Claude gave an empty answer. Try again.".into()),
        (false, _) => {
            let problem = text(&output.stderr);
            Err(format!(
                "Claude Code reported a problem: {}",
                if problem.is_empty() { answer } else { problem }
            ))
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::{fs, os::unix::fs::PermissionsExt};

    use super::*;

    /// Runs `ask` against a small script standing in for Claude Code.
    async fn ask_script(body: &str) -> Result<String, String> {
        let dir = tempfile::tempdir().unwrap();
        let script = dir.path().join("claude");
        fs::write(&script, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        ask(&script, "בָּרָא means what?").await
    }

    #[tokio::test]
    async fn returns_the_answer_to_the_question_sent() {
        assert_eq!(
            ask_script("printf 'You asked: '; cat").await.unwrap(),
            "You asked: בָּרָא means what?"
        );
    }

    #[tokio::test]
    async fn explains_failures() {
        assert!(
            ask_script("echo 'Please run /login'; exit 1")
                .await
                .unwrap_err()
                .contains("/login")
        );
        assert!(
            ask_script("cat > /dev/null")
                .await
                .unwrap_err()
                .contains("empty")
        );
    }

    /// Asks the real Claude about a copy of the learner's progress. Needs STUDY_DB and a sign-in:
    /// STUDY_DB=/path/to/copy.db cargo test -p study-app real_claude -- --ignored --nocapture
    #[tokio::test]
    #[ignore = "uses the signed-in Claude account"]
    async fn real_claude_answers_and_updates_the_notes() {
        let path = env::var_os("STUDY_DB").expect("set STUDY_DB to a copy of the progress file");
        let store = study_core::Store::open(Path::new(&path)).unwrap();
        let shown = store.memory.notes().unwrap();
        let verse = store.current_verse().unwrap();
        let prompt = study_core::question_with_memory(&store, &verse, "").unwrap();
        let reply = ask(&find().unwrap(), &prompt).await.unwrap();
        let answer = store.memory.take_updates(&shown, &reply);
        println!("{answer:#?}\n{}", answer.text);
        assert!(!answer.text.is_empty() && !answer.text.contains("<memory"));
        assert_eq!(answer.problem, None);
    }
}
