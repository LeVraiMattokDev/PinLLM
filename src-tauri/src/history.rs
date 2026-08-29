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
    #[serde(rename_all = "camelCase")]
    MovePath { from: String, to: String },
    /// La suppression est un deplacement dans .pinllm/trash, donc annulable.
    #[serde(rename_all = "camelCase")]
    DeletePath { path: String, trash_name: String },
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

/// Nombre d'entrées conservées au maximum — au-delà, les plus anciennes sont
/// évincées. Chaque entrée `WriteFile` porte le contenu complet avant/après
/// du fichier concerné ; sans plafond, `history.json` grossit sans limite et
/// son coût de lecture-modification-écriture (voir `append`) avec lui.
const MAX_ENTRIES: usize = 200;

fn history_path(root: &Path) -> AppResult<std::path::PathBuf> {
    Ok(ensure_pinllm_dir(root)?.join("history.json"))
}

/// Un `history.json` corrompu (écriture interrompue, édition manuelle
/// invalide) ne doit jamais empêcher l'agent d'écrire de nouveaux fichiers —
/// avant ce correctif, `load` propageait l'erreur de parsing, et comme
/// `append` est appelé *après* l'écriture réelle du fichier (voir
/// `fs_tools.rs`/`shell_tools.rs`), l'action réussissait sur le disque tout
/// en étant rapportée en échec à l'agent, qui réessayait indéfiniment.
/// Même politique que `settings::load` : on retombe sur un historique vide
/// plutôt que de propager l'erreur, et le fichier corrompu est renommé en
/// `.bak` (best-effort) pour ne pas perdre la trace de ce qui s'est passé.
pub fn load(root: &Path) -> AppResult<Vec<HistoryEntry>> {
    let path = history_path(root)?;
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = std::fs::read_to_string(&path)?;
    if raw.trim().is_empty() {
        return Ok(Vec::new());
    }
    Ok(serde_json::from_str(&raw).unwrap_or_else(|_| {
        let _ = std::fs::rename(&path, path.with_extension("json.bak"));
        Vec::new()
    }))
}

/// Écriture atomique (fichier temporaire puis renommage), comme
/// `settings::save`/`conversations::save` — une interruption en cours
/// d'écriture (crash, fermeture forcée ; le profil release tourne en
/// `panic = "abort"`) ne doit jamais laisser un `history.json` tronqué.
pub fn save(root: &Path, entries: &[HistoryEntry]) -> AppResult<()> {
    let path = history_path(root)?;
    let tmp_path = path.with_extension("json.tmp");
    std::fs::write(&tmp_path, serde_json::to_string_pretty(entries)?)?;
    std::fs::rename(&tmp_path, &path)?;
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
    if entries.len() > MAX_ENTRIES {
        let excess = entries.len() - MAX_ENTRIES;
        entries.drain(0..excess);
    }
    save(root, &entries)?;
    Ok(entry)
}
