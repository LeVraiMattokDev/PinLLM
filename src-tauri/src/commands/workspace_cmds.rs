use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::error::{AppError, AppResult};
use crate::state::AppState;
use crate::workspace::{canonical_root, ensure_pinllm_dir};

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceInfo {
    pub root: String,
    pub name: String,
}

fn to_info(root: &Path) -> WorkspaceInfo {
    WorkspaceInfo {
        root: root.to_string_lossy().to_string(),
        name: root
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| root.to_string_lossy().to_string()),
    }
}

fn last_workspace_file(app: &AppHandle) -> AppResult<PathBuf> {
    let dir = app.path().app_data_dir().map_err(|e| AppError::InvalidPath(e.to_string()))?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join("last_workspace.txt"))
}

/// Sélectionne (et sandboxe) un nouveau dossier de travail. C'est la seule
/// commande qui écrit dans `state.workspace_root` : tant qu'elle n'a pas été
/// appelée avec succès, aucune commande fs/shell ne peut rien faire.
#[tauri::command]
pub fn set_workspace(app: AppHandle, state: State<'_, AppState>, path: String) -> AppResult<WorkspaceInfo> {
    let candidate = PathBuf::from(&path);
    if !candidate.is_dir() {
        return Err(AppError::InvalidPath(format!("'{}' n'est pas un dossier existant", path)));
    }
    let root = canonical_root(&candidate)?;
    ensure_pinllm_dir(&root)?;

    *state.workspace_root.lock().unwrap_or_else(|e| e.into_inner()) = Some(root.clone());

    if let Ok(file) = last_workspace_file(&app) {
        let _ = std::fs::write(file, root.to_string_lossy().as_bytes());
    }

    Ok(to_info(&root))
}

#[tauri::command]
pub fn get_workspace(state: State<'_, AppState>) -> Option<WorkspaceInfo> {
    state.workspace_root.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|root| to_info(root))
}

/// Dernier workspace utilisé (persisté hors du trousseau, c'est juste un
/// chemin, pas un secret). Le frontend décide s'il le ré-active au démarrage.
#[tauri::command]
pub fn get_last_workspace_path(app: AppHandle) -> Option<String> {
    let file = last_workspace_file(&app).ok()?;
    std::fs::read_to_string(file).ok().filter(|s| !s.trim().is_empty())
}
