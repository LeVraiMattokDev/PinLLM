use serde::Serialize;
use tauri::State;
use tokio::process::Command;

use crate::error::{AppError, AppResult};
use crate::state::AppState;

use super::{require_license, require_workspace};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitResult {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
}

async fn run(root: &std::path::Path, args: &[&str]) -> AppResult<GitResult> {
    let output = Command::new("git").args(args).current_dir(root).kill_on_drop(true).output().await?;
    let result = GitResult {
        stdout: String::from_utf8_lossy(&output.stdout).to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
        exit_code: output.status.code(),
    };
    if !output.status.success() {
        return Err(AppError::ProviderResponse(format!("Git: {}", result.stderr.trim())));
    }
    Ok(result)
}

#[tauri::command]
pub async fn git_status(state: State<'_, AppState>) -> AppResult<GitResult> {
    let root = require_workspace(&state)?;
    run(&root, &["status", "--short", "--branch"]).await
}

#[tauri::command]
pub async fn git_diff(state: State<'_, AppState>, staged: Option<bool>) -> AppResult<GitResult> {
    let root = require_workspace(&state)?;
    if staged.unwrap_or(false) {
        run(&root, &["diff", "--cached", "--no-ext-diff"]).await
    } else {
        run(&root, &["diff", "--no-ext-diff"]).await
    }
}

#[tauri::command]
pub async fn git_commit(state: State<'_, AppState>, message: String) -> AppResult<GitResult> {
    require_license(&state)?;
    let message = message.trim();
    if message.is_empty() || message.len() > 500 {
        return Err(AppError::Validation(
            "le message de commit doit contenir entre 1 et 500 caractères".to_string(),
        ));
    }
    let root = require_workspace(&state)?;
    run(&root, &["commit", "-m", message]).await
}
