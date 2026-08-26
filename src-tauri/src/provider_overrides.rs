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

pub fn load(app: &AppHandle) -> AppResult<HashMap<String, ProviderOverride>> {
    let path = overrides_path(app)?;
    if !path.exists() {
        return Ok(HashMap::new());
    }
    let raw = std::fs::read_to_string(path)?;
    if raw.trim().is_empty() {
        return Ok(HashMap::new());
    }
    Ok(serde_json::from_str(&raw)?)
}

pub fn save(app: &AppHandle, overrides: &HashMap<String, ProviderOverride>) -> AppResult<()> {
    let path = overrides_path(app)?;
    std::fs::write(path, serde_json::to_string_pretty(overrides)?)?;
    Ok(())
}

pub fn set(app: &AppHandle, provider: &str, value: ProviderOverride) -> AppResult<ProviderOverride> {
    let mut overrides = load(app)?;
    overrides.insert(provider.to_string(), value.clone());
    save(app, &overrides)?;
    Ok(value)
}
