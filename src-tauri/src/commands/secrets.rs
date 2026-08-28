//! Stockage des clés API via le trousseau natif de l'OS (Windows Credential
//! Manager / macOS Keychain / Secret Service sur Linux, via le crate
//! `keyring`). Jamais de fichier en clair, jamais de clé qui transite par le
//! frontend : seul le backend Rust lit la clé, pour l'attacher directement à
//! l'appel HTTP vers le provider (voir `llm::dispatch`). Une clé obtenue via
//! le flux OAuth d'un provider (voir `crate::oauth`) est stockée exactement
//! de la même façon qu'une clé saisie manuellement — même entrée, même API.

use keyring::Entry;

use crate::error::{AppError, AppResult};
use crate::llm::providers;

const SERVICE: &str = "ch.mattok.pinllm";

fn entry(provider: &str) -> AppResult<Entry> {
    Ok(Entry::new(SERVICE, provider)?)
}

#[tauri::command]
pub fn save_api_key(provider: String, key: String) -> AppResult<()> {
    // Sans ce contrôle, n'importe quelle chaîne devient un nom d'entrée dans
    // le trousseau — `list_api_key_status` n'itérant que les ids connus
    // (`providers::ids()`), une entrée créée avec un id fautif (faute de
    // frappe côté appelant, ex. un invoke() direct) devenait invisible et
    // impossible à supprimer depuis l'UI.
    providers::find(&provider)?;
    if key.trim().is_empty() {
        return Err(AppError::Validation("clé API vide".to_string()));
    }
    entry(&provider)?.set_password(&key)?;
    Ok(())
}

#[tauri::command]
pub fn delete_api_key(provider: String) -> AppResult<()> {
    match entry(&provider)?.delete_credential() {
        Ok(()) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(e.into()),
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderKeyStatus {
    pub provider: String,
    pub configured: bool,
}

#[tauri::command]
pub fn list_api_key_status() -> Vec<ProviderKeyStatus> {
    providers::ids()
        .map(|id| ProviderKeyStatus {
            provider: id.to_string(),
            configured: get_api_key_optional(id).ok().flatten().is_some(),
        })
        .collect()
}

/// Utilisé uniquement en interne (module `llm`, flux OAuth) — jamais exposé
/// comme commande Tauri. `Ok(None)` si aucune clé n'est enregistrée : ce
/// n'est pas forcément une erreur, certains providers (Ollama, personnalisé)
/// fonctionnent sans clé.
pub(crate) fn get_api_key_optional(provider: &str) -> AppResult<Option<String>> {
    match entry(provider)?.get_password() {
        Ok(key) => Ok(Some(key)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(e.into()),
    }
}
