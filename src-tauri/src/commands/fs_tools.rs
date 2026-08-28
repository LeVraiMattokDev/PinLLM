use serde::Serialize;
use tauri::State;

use crate::error::{AppError, AppResult};
use crate::history::{self, HistoryAction, HistoryEntry};
use crate::state::AppState;
use crate::workspace::resolve_in_workspace;

use super::{require_license, require_workspace};

const MAX_READ_BYTES: usize = 2 * 1024 * 1024; // 2 Mo, au-delà on tronque plutôt que de saturer le contexte du LLM

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileContent {
    pub path: String,
    pub content: String,
    pub truncated: bool,
}

/// Outil "lecture seule" : pas de confirmation utilisateur requise côté UI,
/// seulement journalisé. Reste soumis au sandboxing du workspace.
#[tauri::command]
pub fn read_file(state: State<'_, AppState>, path: String) -> AppResult<FileContent> {
    let root = require_workspace(&state)?;
    let safe = resolve_in_workspace(&root, &path)?;

    let bytes = std::fs::read(&safe.absolute)?;
    let truncated = bytes.len() > MAX_READ_BYTES;
    let slice = if truncated { &bytes[..MAX_READ_BYTES] } else { &bytes[..] };
    let content = String::from_utf8_lossy(slice).to_string();

    Ok(FileContent { path: safe.display, content, truncated })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirEntryInfo {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
}

/// Outil "lecture seule". `path` vide ou absent = racine du workspace.
#[tauri::command]
pub fn list_dir(state: State<'_, AppState>, path: Option<String>) -> AppResult<Vec<DirEntryInfo>> {
    let root = require_workspace(&state)?;
    let safe = resolve_in_workspace(&root, path.as_deref().unwrap_or("."))?;

    if !safe.absolute.is_dir() {
        return Err(AppError::InvalidPath(format!("'{}' n'est pas un dossier", safe.display)));
    }

    let mut entries = Vec::new();
    for entry in std::fs::read_dir(&safe.absolute)? {
        let entry = entry?;
        let metadata = entry.metadata()?;
        let name = entry.file_name().to_string_lossy().to_string();
        // On ne traverse jamais .pinllm/ dans les listings destinés au LLM :
        // c'est la config/l'historique de l'appli elle-même, pas le projet.
        if name == ".pinllm" {
            continue;
        }
        let entry_path =
            if safe.display == "." { name.clone() } else { format!("{}/{}", safe.display, name) };
        entries.push(DirEntryInfo {
            name,
            path: entry_path,
            is_dir: metadata.is_dir(),
            size: if metadata.is_dir() { None } else { Some(metadata.len()) },
        });
    }
    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    Ok(entries)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteResult {
    pub path: String,
    pub created: bool,
    /// `None` si l'écriture du journal d'annulation a échoué — le fichier a
    /// bien été écrit sur le disque (voir `record_write`), mais aucune
    /// entrée d'historique n'existe pour permettre de l'annuler.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub history_id: Option<String>,
}

/// Ne fait jamais échouer l'écriture de fichier elle-même : celle-ci a déjà
/// eu lieu sur le disque (voir les appelants) au moment où `record_write` est
/// appelé. Avant ce correctif, une erreur ici (ex. `history.json` corrompu)
/// remontait via `?` et faisait échouer toute la commande — l'agent se
/// voyait donc dire que l'écriture avait échoué alors qu'elle avait réussi,
/// et réessayait indéfiniment. L'échec du journal est donc dégradé, pas
/// propagé : le fichier réel prime sur son journal d'annulation.
fn record_write(
    root: &std::path::Path,
    state: &State<'_, AppState>,
    display_path: &str,
    previous_content: Option<String>,
    new_content: String,
) -> Option<HistoryEntry> {
    let action = HistoryAction::WriteFile { path: display_path.to_string(), previous_content, new_content };
    match history::append(root, action, state.next_id()) {
        Ok(entry) => Some(entry),
        Err(e) => {
            eprintln!("PinLLM: échec de l'écriture dans l'historique d'annulation (non bloquant) : {e}");
            None
        }
    }
}

/// Crée un fichier, ou écrase intégralement un fichier existant. La
/// confirmation utilisateur ("cette action va écraser X") est portée par le
/// frontend AVANT cet appel ; ici on applique juste le sandboxing + on
/// archive l'ancien contenu pour permettre l'undo. Point de contrôle de
/// licence : même garde que `chat_completion`, pour que cette commande ne
/// soit pas atteignable sans licence via un appel `invoke()` direct
/// (devtools ou autre) qui contournerait la boucle agentique normale.
#[tauri::command]
pub fn create_file(state: State<'_, AppState>, path: String, content: String) -> AppResult<WriteResult> {
    require_license(&state)?;
    let root = require_workspace(&state)?;
    let safe = resolve_in_workspace(&root, &path)?;

    let previous_content = if safe.absolute.exists() {
        // `String::from_utf8` strict, pas `from_utf8_lossy` : un fichier
        // binaire existant écrasé silencieusement produirait un
        // enregistrement d'undo tronqué/corrompu (remplacement lossy des
        // octets invalides) qu'`undo_action` réécrirait plus tard tel quel,
        // corrompant définitivement le fichier original. On refuse plutôt
        // l'écrasement — même choix de sécurité qu'`edit_file`, qui échoue
        // déjà proprement sur un fichier non-UTF-8 via `read_to_string`.
        let bytes = std::fs::read(&safe.absolute)?;
        match String::from_utf8(bytes) {
            Ok(text) => Some(text),
            Err(_) => {
                return Err(AppError::InvalidPath(format!(
                    "'{}' n'est pas un fichier texte (UTF-8) — create_file ne peut pas l'écraser sans corrompre l'historique d'annulation",
                    safe.display
                )))
            }
        }
    } else {
        None
    };
    let created = previous_content.is_none();

    if let Some(parent) = safe.absolute.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&safe.absolute, &content)?;

    let entry = record_write(&root, &state, &safe.display, previous_content, content);
    Ok(WriteResult { path: safe.display, created, history_id: entry.map(|e| e.id) })
}

/// Remplace une sous-chaîne unique dans un fichier existant (recherche exacte,
/// pas de regex — même logique que l'outil "Edit" de Claude Code). Échoue si
/// la chaîne est absente ou ambiguë, sauf si `replace_all` est demandé, pour
/// éviter qu'un LLM modifie silencieusement le mauvais passage. Même point
/// de contrôle de licence que `create_file` — voir son commentaire.
#[tauri::command]
pub fn edit_file(
    state: State<'_, AppState>,
    path: String,
    search: String,
    replace: String,
    replace_all: Option<bool>,
) -> AppResult<WriteResult> {
    require_license(&state)?;
    let root = require_workspace(&state)?;
    let safe = resolve_in_workspace(&root, &path)?;

    if !safe.absolute.is_file() {
        return Err(AppError::InvalidPath(format!(
            "'{}' n'existe pas encore — utiliser create_file",
            safe.display
        )));
    }
    // Une recherche vide correspond à chaque frontière de caractère
    // (sémantique documentée de `str::matches`/`str::replace`) : avec
    // `replace_all`, ça intercalerait `replace` entre chaque caractère du
    // fichier au lieu de faire quoi que ce soit de sensé. On la rejette
    // explicitement plutôt que de laisser ce cas produire une corruption
    // silencieuse ou un message d'erreur "N occurrences" trompeur.
    if search.is_empty() {
        return Err(AppError::InvalidPath("le texte recherché ne peut pas être vide".to_string()));
    }
    let original = std::fs::read_to_string(&safe.absolute)?;
    let occurrences = original.matches(search.as_str()).count();
    if occurrences == 0 {
        return Err(AppError::InvalidPath(format!("chaîne recherchée introuvable dans '{}'", safe.display)));
    }
    if occurrences > 1 && !replace_all.unwrap_or(false) {
        return Err(AppError::InvalidPath(format!(
            "{} occurrences trouvées dans '{}' — élargis le contexte de recherche ou passe replace_all",
            occurrences, safe.display
        )));
    }

    let new_content = if replace_all.unwrap_or(false) {
        original.replace(search.as_str(), &replace)
    } else {
        original.replacen(search.as_str(), &replace, 1)
    };

    std::fs::write(&safe.absolute, &new_content)?;

    let entry = record_write(&root, &state, &safe.display, Some(original), new_content);
    Ok(WriteResult { path: safe.display, created: false, history_id: entry.map(|e| e.id) })
}

#[tauri::command]
pub fn get_history(state: State<'_, AppState>) -> AppResult<Vec<HistoryEntry>> {
    let root = require_workspace(&state)?;
    history::load(&root)
}

/// Annule une écriture : restaure l'ancien contenu, ou supprime le fichier
/// s'il avait été créé par cette action. Les commandes shell ne sont jamais
/// annulables (voir `shell_tools`) et ne passent pas par cette fonction.
#[tauri::command]
pub fn undo_action(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let root = require_workspace(&state)?;
    let mut entries = history::load(&root)?;

    let entry =
        entries.iter_mut().find(|e| e.id == id).ok_or_else(|| AppError::HistoryEntryNotFound(id.clone()))?;

    if entry.undone {
        return Err(AppError::AlreadyUndone);
    }

    match &entry.action {
        HistoryAction::WriteFile { path, previous_content, .. } => {
            let safe = resolve_in_workspace(&root, path)?;
            match previous_content {
                Some(prev) => std::fs::write(&safe.absolute, prev)?,
                None => {
                    if safe.absolute.exists() {
                        std::fs::remove_file(&safe.absolute)?;
                    }
                }
            }
        }
        HistoryAction::ExecuteCommand { .. } => {
            return Err(AppError::InvalidPath(
                "les commandes shell ne peuvent pas être annulées".to_string(),
            ));
        }
    }

    entry.undone = true;
    history::save(&root, &entries)?;
    Ok(())
}
