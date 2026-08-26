//! Surcharges utilisateur pour les fournisseurs à URL configurable (Ollama
//! local, fournisseur personnalisé). Ce ne sont pas des secrets — juste une
//! URL et un nom éventuel — donc stockées en clair dans un fichier JSON du
//! dossier de données de l'appli, séparément du trousseau OS qui lui ne
//! contient que les clés API.

use std::collections::HashMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderOverride {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

fn overrides_path(app: &AppHandle) -> AppResult<PathBuf> {
    let dir = app.path().app_data_dir().map_err(|e| AppError::InvalidPath(e.to_string()))?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join("provider_overrides.json"))
}

/// `chat_completion` appelle `load()` sans filet à chaque message, pour
/// n'importe quel fournisseur (voir commands/chat.rs) : un fichier corrompu
/// ne doit donc jamais faire échouer le chat entier — on retombe sur "aucune
/// surcharge" plutôt que de propager l'erreur de parsing, même logique et
/// mêmes raisons que `settings::load`. Fichier corrompu renommé en `.bak`
/// (best-effort) pour ne pas perdre la trace de ce qui s'est passé.
pub fn load(app: &AppHandle) -> AppResult<HashMap<String, ProviderOverride>> {
    let path = overrides_path(app)?;
    if !path.exists() {
        return Ok(HashMap::new());
    }
    let raw = std::fs::read_to_string(&path)?;
    if raw.trim().is_empty() {
        return Ok(HashMap::new());
    }
    Ok(serde_json::from_str(&raw).unwrap_or_else(|_| {
        let _ = std::fs::rename(&path, path.with_extension("json.bak"));
        HashMap::new()
    }))
}

/// Écriture atomique — même raison que `settings::save`.
pub fn save(app: &AppHandle, overrides: &HashMap<String, ProviderOverride>) -> AppResult<()> {
    let path = overrides_path(app)?;
    let tmp_path = path.with_extension("json.tmp");
    std::fs::write(&tmp_path, serde_json::to_string_pretty(overrides)?)?;
    std::fs::rename(&tmp_path, &path)?;
    Ok(())
}

pub fn set(app: &AppHandle, provider: &str, value: ProviderOverride) -> AppResult<ProviderOverride> {
    let mut overrides = load(app)?;
    overrides.insert(provider.to_string(), value.clone());
    save(app, &overrides)?;
    Ok(value)
}
