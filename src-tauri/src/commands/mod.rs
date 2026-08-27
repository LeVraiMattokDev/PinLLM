pub mod chat;
pub mod conversations_cmds;
pub mod fs_tools;
pub mod license_cmds;
pub mod providers;
pub mod secrets;
pub mod settings_cmds;
pub mod shell_tools;
pub mod soul_cmds;
pub mod stats;
pub mod workspace_cmds;

use std::path::PathBuf;

use tauri::State;

use crate::error::{AppError, AppResult};
use crate::state::AppState;

/// Garde commune à toutes les commandes fs/shell : refuse tout accès tant
/// qu'aucun workspace n'a été sélectionné par l'utilisateur.
pub(crate) fn require_workspace(state: &State<'_, AppState>) -> AppResult<PathBuf> {
    state.workspace_root.lock().unwrap().clone().ok_or(AppError::NoWorkspace)
}

/// Garde appliquée à `chat_completion` (voir `commands::chat`) : aucun appel
/// LLM sans licence active (voir `commands::license_cmds`, qui tient à jour
/// ce booléen en cache). C'est le seul point de contrôle nécessaire —
/// `create_file`/`edit_file`/`execute_command` ne sont atteignables que via
/// un `tool_calls` renvoyé par `chat_completion` (voir `agentLoop.ts`), donc
/// déjà bloqués en amont ; `read_file`/`list_dir` restent accessibles sans
/// licence pour que l'utilisateur puisse au moins atteindre l'écran d'activation.
pub(crate) fn require_license(state: &State<'_, AppState>) -> AppResult<()> {
    if *state.license.lock().unwrap() {
        Ok(())
    } else {
        Err(AppError::NoLicense)
    }
}
