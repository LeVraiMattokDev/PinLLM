pub mod chat;
pub mod conversations_cmds;
pub mod data_cmds;
pub mod fs_tools;
pub mod git_tools;
pub mod license_cmds;
pub mod memory_cmds;
pub mod plugin_cmds;
pub mod product_data_cmds;
pub mod providers;
pub mod routing_cmds;
pub mod secrets;
pub mod settings_cmds;
pub mod shell_tools;
pub mod soul_cmds;
pub mod stats;
pub mod task_cmds;
pub mod tokrouter_cmds;
pub mod workspace_cmds;

use std::path::PathBuf;

use tauri::State;

use crate::error::{AppError, AppResult};
use crate::state::AppState;

/// Garde commune à toutes les commandes fs/shell : refuse tout accès tant
/// qu'aucun workspace n'a été sélectionné par l'utilisateur.
pub(crate) fn require_workspace(state: &State<'_, AppState>) -> AppResult<PathBuf> {
    state.workspace_root.lock().unwrap_or_else(|e| e.into_inner()).clone().ok_or(AppError::NoWorkspace)
}

/// Garde appliquée à `chat_completion` (voir `commands::chat`) et,
/// individuellement, à chacune des trois actions destructrices
/// (`create_file`/`edit_file`/`execute_command`) — pas seulement en amont
/// via `chat_completion`. Dans l'UI livrée, ces trois commandes ne sont
/// atteignables que via un `tool_calls` renvoyé par `chat_completion` (voir
/// `agentLoop.ts`), mais un `invoke()` brut depuis les devtools atteint
/// n'importe quelle commande Tauri enregistrée directement, sans jamais
/// passer par `chat_completion` — s'appuyer sur ce seul point de contrôle
/// laisserait donc les trois actions les plus sensibles utilisables sans
/// licence via ce chemin. `read_file`/`list_dir` restent volontairement
/// accessibles sans licence pour que l'utilisateur puisse au moins
/// atteindre l'écran d'activation.
pub(crate) fn require_license(state: &State<'_, AppState>) -> AppResult<()> {
    if *state.license.lock().unwrap_or_else(|e| e.into_inner()) {
        Ok(())
    } else {
        Err(AppError::NoLicense)
    }
}
