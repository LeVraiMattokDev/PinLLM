use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::State;

use crate::error::{AppError, AppResult};
use crate::history::{self, HistoryAction, HistoryEntry};
use crate::state::AppState;
use crate::workspace::resolve_in_workspace;

use super::{require_license, require_workspace};

#[derive(serde::Deserialize)]
pub struct TextEdit {
    pub search: String,
    pub replace: String,
}

const MAX_READ_BYTES: usize = 2 * 1024 * 1024; // 2 Mo, au-delà on tronque plutôt que de saturer le contexte du LLM

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileContent {
    pub path: String,
    pub content: String,
    pub truncated: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchMatch {
    pub path: String,
    pub line: usize,
    pub text: String,
}

/// Lit une plage de lignes inclusive. Cette variante evite de charger un
/// fichier entier dans le contexte pour une inspection locale.
#[tauri::command]
pub fn read_file_range(
    state: State<'_, AppState>,
    path: String,
    start_line: usize,
    end_line: usize,
) -> AppResult<FileContent> {
    if start_line == 0 || end_line < start_line || end_line - start_line > 5_000 {
        return Err(AppError::Validation("plage de lignes invalide ou trop grande".to_string()));
    }
    let root = require_workspace(&state)?;
    let safe = resolve_in_workspace(&root, &path)?;
    if std::fs::metadata(&safe.absolute)?.len() > MAX_READ_BYTES as u64 {
        return Err(AppError::Validation(format!(
            "'{}' depasse la limite de lecture partielle de {} octets",
            safe.display, MAX_READ_BYTES
        )));
    }
    let raw = std::fs::read_to_string(&safe.absolute)?;
    let content = raw
        .lines()
        .enumerate()
        .filter(|(index, _)| *index >= start_line.saturating_sub(1) && *index < end_line)
        .map(|(index, line)| format!("{:>6}  {}", index + 1, line))
        .collect::<Vec<_>>()
        .join("\n");
    Ok(FileContent { path: safe.display, content, truncated: false })
}

fn search_dir(
    root: &Path,
    current: &Path,
    query_lower: &str,
    max_results: usize,
    results: &mut Vec<SearchMatch>,
    visited: &mut HashSet<PathBuf>,
) -> AppResult<()> {
    if results.len() >= max_results {
        return Ok(());
    }
    let current = dunce::canonicalize(current)?;
    if !current.starts_with(root) || !visited.insert(current.clone()) {
        return Ok(());
    }
    for entry in std::fs::read_dir(&current)? {
        if results.len() >= max_results {
            break;
        }
        let entry = entry?;
        if entry.file_type()?.is_symlink() {
            continue;
        }
        let path = entry.path();
        let Ok(path) = dunce::canonicalize(&path) else {
            continue;
        };
        if !path.starts_with(root) {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            if matches!(name.as_str(), ".git" | "node_modules" | "target" | "dist" | "build")
                || name.eq_ignore_ascii_case(".pinllm")
            {
                continue;
            }
            search_dir(root, &path, query_lower, max_results, results, visited)?;
            continue;
        }
        let metadata = entry.metadata()?;
        if metadata.len() > MAX_READ_BYTES as u64 {
            continue;
        }
        let Ok(content) = std::fs::read_to_string(&path) else {
            continue;
        };
        for (index, line) in content.lines().enumerate() {
            if line.to_lowercase().contains(query_lower) {
                let relative = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
                results.push(SearchMatch {
                    path: relative,
                    line: index + 1,
                    text: line.chars().take(500).collect(),
                });
                if results.len() >= max_results {
                    break;
                }
            }
        }
    }
    Ok(())
}

/// Recherche textuelle recursive, bornee et insensible a la casse.
#[tauri::command]
pub fn search_text(
    state: State<'_, AppState>,
    query: String,
    path: Option<String>,
    max_results: Option<usize>,
) -> AppResult<Vec<SearchMatch>> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Err(AppError::Validation("la recherche ne peut pas etre vide".to_string()));
    }
    let root = require_workspace(&state)?;
    let safe = resolve_in_workspace(&root, path.as_deref().unwrap_or("."))?;
    if !safe.absolute.is_dir() {
        return Err(AppError::InvalidPath(format!("'{}' n'est pas un dossier", safe.display)));
    }
    let mut results = Vec::new();
    search_dir(
        &root,
        &safe.absolute,
        &query,
        max_results.unwrap_or(100).clamp(1, 500),
        &mut results,
        &mut HashSet::new(),
    )?;
    Ok(results)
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
        // Comparaison insensible à la casse, comme `search_dir` : sur un
        // système de fichiers insensible (NTFS, APFS par défaut), `.PinLLM`
        // désigne le même dossier et échappait au filtre sensible à la casse.
        if name.eq_ignore_ascii_case(".pinllm") {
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

/// Applique plusieurs remplacements uniques en memoire, puis ecrit une seule
/// fois et cree une seule entree d'annulation.
#[tauri::command]
pub fn apply_patch_file(
    state: State<'_, AppState>,
    path: String,
    edits: Vec<TextEdit>,
) -> AppResult<WriteResult> {
    require_license(&state)?;
    if edits.is_empty() || edits.len() > 100 {
        return Err(AppError::Validation("le patch doit contenir entre 1 et 100 modifications".to_string()));
    }
    let root = require_workspace(&state)?;
    let safe = resolve_in_workspace(&root, &path)?;
    let original = std::fs::read_to_string(&safe.absolute)?;
    let mut next = original.clone();
    for edit in edits {
        if edit.search.is_empty() {
            return Err(AppError::Validation("un texte recherche ne peut pas etre vide".to_string()));
        }
        let occurrences = next.matches(&edit.search).count();
        if occurrences != 1 {
            return Err(AppError::Validation(format!(
                "le patch exige une occurrence unique, {} trouvee(s) pour un bloc",
                occurrences
            )));
        }
        next = next.replacen(&edit.search, &edit.replace, 1);
    }
    std::fs::write(&safe.absolute, &next)?;
    let entry = record_write(&root, &state, &safe.display, Some(original), next);
    Ok(WriteResult { path: safe.display, created: false, history_id: entry.map(|item| item.id) })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PathActionResult {
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub history_id: Option<String>,
}

#[tauri::command]
pub fn move_path(state: State<'_, AppState>, from: String, to: String) -> AppResult<PathActionResult> {
    require_license(&state)?;
    let root = require_workspace(&state)?;
    let source = resolve_in_workspace(&root, &from)?;
    let destination = resolve_in_workspace(&root, &to)?;
    if !source.absolute.exists() {
        return Err(AppError::InvalidPath(format!("'{}' n'existe pas", source.display)));
    }
    if destination.absolute.exists() {
        return Err(AppError::InvalidPath(format!("'{}' existe deja", destination.display)));
    }
    if let Some(parent) = destination.absolute.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::rename(&source.absolute, &destination.absolute)?;
    let history_id = history::append(
        &root,
        HistoryAction::MovePath { from: source.display, to: destination.display.clone() },
        state.next_id(),
    )
    .ok()
    .map(|entry| entry.id);
    Ok(PathActionResult { path: destination.display, history_id })
}

#[tauri::command]
pub fn delete_path(state: State<'_, AppState>, path: String) -> AppResult<PathActionResult> {
    require_license(&state)?;
    let root = require_workspace(&state)?;
    let safe = resolve_in_workspace(&root, &path)?;
    if safe.absolute == root || !safe.absolute.exists() {
        return Err(AppError::InvalidPath(
            "la racine ou un chemin absent ne peut pas etre supprime".to_string(),
        ));
    }
    let trash = crate::workspace::ensure_pinllm_dir(&root)?.join("trash");
    std::fs::create_dir_all(&trash)?;
    let trash_name = format!("{}-{}", history::now_ms(), state.next_id());
    std::fs::rename(&safe.absolute, trash.join(&trash_name))?;
    let history_id = history::append(
        &root,
        HistoryAction::DeletePath { path: safe.display.clone(), trash_name },
        state.next_id(),
    )
    .ok()
    .map(|entry| entry.id);
    Ok(PathActionResult { path: safe.display, history_id })
}

/// Résout une entrée de la corbeille `.pinllm/trash/`.
///
/// `trash_name` est écrit par `delete_path` (horodatage + compteur), mais il
/// est relu depuis `history.json` sur le disque : le joindre directement
/// ferait d'un fichier d'historique altéré une primitive d'écriture arbitraire,
/// puisque `undo_action` déplace ensuite ce chemin vers le workspace. On exige
/// donc un composant de nom simple, sans séparateur ni `..`.
fn trash_entry(root: &Path, trash_name: &str) -> AppResult<PathBuf> {
    let valid = !trash_name.is_empty()
        && trash_name.len() <= 120
        && trash_name.chars().all(|c| c.is_ascii_digit() || c == '-');
    if !valid {
        return Err(AppError::InvalidPath("entree de corbeille invalide".to_string()));
    }
    Ok(crate::workspace::ensure_pinllm_dir(root)?.join("trash").join(trash_name))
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
        HistoryAction::MovePath { from, to } => {
            let source = resolve_in_workspace(&root, to)?;
            let destination = resolve_in_workspace(&root, from)?;
            if destination.absolute.exists() {
                return Err(AppError::InvalidPath(format!("impossible d'annuler: '{}' existe deja", from)));
            }
            if let Some(parent) = destination.absolute.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::rename(source.absolute, destination.absolute)?;
        }
        HistoryAction::DeletePath { path, trash_name } => {
            let destination = resolve_in_workspace(&root, path)?;
            if destination.absolute.exists() {
                return Err(AppError::InvalidPath(format!(
                    "impossible de restaurer: '{}' existe deja",
                    path
                )));
            }
            if let Some(parent) = destination.absolute.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let source = trash_entry(&root, trash_name)?;
            std::fs::rename(source, destination.absolute)?;
        }
    }

    entry.undone = true;
    history::save(&root, &entries)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trash_entry_rejects_names_that_are_not_a_plain_component() {
        let sandbox = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(sandbox.path()).unwrap();
        assert!(trash_entry(&root, "1760000000000-7").is_ok());
        assert!(trash_entry(&root, "../../../evil").is_err());
        assert!(trash_entry(&root, "sub/evil").is_err());
        assert!(trash_entry(&root, "").is_err());
    }

    #[test]
    fn recursive_search_does_not_follow_directory_links() {
        let sandbox = tempfile::tempdir().unwrap();
        let root = sandbox.path().join("workspace");
        let outside = sandbox.path().join("outside");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("secret.txt"), "needle-secret").unwrap();

        #[cfg(unix)]
        let linked = std::os::unix::fs::symlink(&outside, root.join("linked")).is_ok();
        #[cfg(windows)]
        let linked = std::os::windows::fs::symlink_dir(&outside, root.join("linked")).is_ok();
        if !linked {
            return;
        }

        let canonical_root = dunce::canonicalize(&root).unwrap();
        let mut matches = Vec::new();
        search_dir(&canonical_root, &canonical_root, "needle-secret", 10, &mut matches, &mut HashSet::new())
            .unwrap();
        assert!(matches.is_empty());
    }
}
