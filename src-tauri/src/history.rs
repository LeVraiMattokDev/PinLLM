//! Historique des actions destructives (écriture fichier, commande shell),
//! persisté dans `<workspace>/.pinllm/history.json`, pour permettre l'undo
//! et l'affichage du journal d'actions même après redémarrage de l'appli.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::AppResult;
use crate::workspace::ensure_pinllm_dir;

/// `tag = "kind"` + `rename_all = "camelCase"` (au niveau enum ET par variante,
/// voir commentaire dans llm/types.rs) pour que le JSON envoyé au frontend
/// soit `{"kind":"writeFile","previousContent":...,"newContent":...}`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum HistoryAction {
    /// Écriture (création ou modification) d'un fichier. `previous_content`
    /// vaut `None` si le fichier n'existait pas (undo = suppression).
    #[serde(rename_all = "camelCase")]
    WriteFile {
        path: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        previous_content: Option<String>,
        new_content: String,
    },
    /// Exécution d'une commande shell — jamais annulable, conservée pour le
    /// journal uniquement.
    #[serde(rename_all = "camelCase")]
    ExecuteCommand {
        command: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        exit_code: Option<i32>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: String,
    pub timestamp_ms: u64,
    pub action: HistoryAction,
    pub undone: bool,
}

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn history_path(root: &Path) -> AppResult<std::path::PathBuf> {
    Ok(ensure_pinllm_dir(root)?.join("history.json"))
}

pub fn load(root: &Path) -> AppResult<Vec<HistoryEntry>> {
    let path = history_path(root)?;
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = std::fs::read_to_string(path)?;
    if raw.trim().is_empty() {
        return Ok(Vec::new());
    }
    Ok(serde_json::from_str(&raw)?)
}

pub fn save(root: &Path, entries: &[HistoryEntry]) -> AppResult<()> {
    let path = history_path(root)?;
    let raw = serde_json::to_string_pretty(entries)?;
    std::fs::write(path, raw)?;
    Ok(())
}

pub fn append(root: &Path, action: HistoryAction, id_seed: u64) -> AppResult<HistoryEntry> {
    let mut entries = load(root)?;
    let entry = HistoryEntry {
        id: format!("{}-{}", now_ms(), id_seed),
        timestamp_ms: now_ms(),
        action,
        undone: false,
    };
    entries.push(entry.clone());
    save(root, &entries)?;
    Ok(entry)
}
