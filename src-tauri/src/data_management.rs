use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::error::{AppError, AppResult};

const ROOT_FILES: &[&str] = &[
    "settings.json",
    "usage.json",
    "soul.md",
    "memory.md",
    "tasks.json",
    "provider_overrides.json",
    "last_workspace.txt",
    "product-data.json",
];

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Backup {
    format_version: u32,
    files: BTreeMap<String, String>,
}

fn app_data(app: &AppHandle) -> AppResult<PathBuf> {
    app.path().app_data_dir().map_err(|error| AppError::InvalidPath(error.to_string()))
}

fn collect_dir(base: &Path, current: &Path, files: &mut BTreeMap<String, String>) -> AppResult<()> {
    if !current.exists() {
        return Ok(());
    }
    for entry in std::fs::read_dir(current)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_dir(base, &path, files)?;
        } else if let Ok(content) = std::fs::read_to_string(&path) {
            let relative = path.strip_prefix(base).unwrap_or(&path).to_string_lossy().replace('\\', "/");
            files.insert(relative, content);
        }
    }
    Ok(())
}

pub fn export(app: &AppHandle) -> AppResult<String> {
    let base = app_data(app)?;
    let mut files = BTreeMap::new();
    for name in ROOT_FILES {
        let path = base.join(name);
        if path.exists() {
            files.insert((*name).to_string(), std::fs::read_to_string(path)?);
        }
    }
    collect_dir(&base, &base.join("conversations"), &mut files)?;
    Ok(serde_json::to_string_pretty(&Backup { format_version: 1, files })?)
}

fn allowed(relative: &str) -> bool {
    ROOT_FILES.contains(&relative) || relative.starts_with("conversations/")
}

pub fn import(app: &AppHandle, payload: &str) -> AppResult<()> {
    let backup: Backup = serde_json::from_str(payload)?;
    if backup.format_version != 1 {
        return Err(AppError::Validation("version de sauvegarde non prise en charge".to_string()));
    }
    let mut validated = BTreeMap::new();
    for (relative, mut content) in backup.files {
        if !allowed(&relative) || relative.contains("..") || relative.contains('\\') {
            return Err(AppError::Validation(format!("fichier de sauvegarde interdit : {relative}")));
        }
        match relative.as_str() {
            "settings.json" => {
                let mut settings: crate::settings::AppSettings = serde_json::from_str(&content)?;
                // Un import ne vaut jamais consentement pour supprimer les
                // confirmations de securite montrees par l'UI normale.
                settings.auto_approve_work = false;
                settings.auto_approve_shell = false;
                content = serde_json::to_string_pretty(&settings)?;
            }
            "provider_overrides.json" => {
                let overrides: std::collections::HashMap<
                    String,
                    crate::provider_overrides::ProviderOverride,
                > = serde_json::from_str(&content)?;
                for (provider, value) in &overrides {
                    let definition = crate::llm::providers::find(provider)?;
                    if value.base_url.as_deref().is_some_and(|url| !url.trim().is_empty()) {
                        if !definition.base_url_configurable {
                            return Err(AppError::Validation(format!(
                                "une sauvegarde ne peut pas surcharger l'endpoint fixe de '{}'",
                                definition.name
                            )));
                        }
                        crate::commands::providers::validate_configurable_base_url(
                            provider,
                            value.base_url.as_deref().unwrap_or_default(),
                        )?;
                    }
                }
            }
            "product-data.json" => {
                let data: crate::product_data::ProductData = serde_json::from_str(&content)?;
                crate::product_data::validate(&data)?;
            }
            "tasks.json" => {
                let mut tasks: Vec<crate::tasks::ScheduledTask> = serde_json::from_str(&content)?;
                // Les taches importees restent visibles, mais un fichier de
                // sauvegarde ne peut pas lancer silencieusement des appels.
                for task in &mut tasks {
                    task.enabled = false;
                }
                content = serde_json::to_string_pretty(&tasks)?;
            }
            _ => {}
        }
        validated.insert(relative, content);
    }

    // Toutes les validations doivent reussir avant la premiere ecriture pour
    // eviter une restauration partielle de controles sensibles.
    let base = app_data(app)?;
    std::fs::create_dir_all(&base)?;
    for (relative, content) in validated {
        let destination = base.join(&relative);
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let temporary = destination.with_extension("import.tmp");
        std::fs::write(&temporary, content)?;
        std::fs::rename(temporary, destination)?;
    }
    Ok(())
}

/// Transcriptions laissées à côté du magasin courant par des chemins de
/// reprise, et qu'un effacement doit emporter aussi.
///
/// `conversations.json` est l'ancien magasin d'un seul tenant.
/// `migrate_legacy_if_needed` ne le supprime pas après reprise : il le
/// *renomme* en `.json.migrated`, ce qui est le bon réflexe pour ne pas perdre
/// de données sur une migration ratée, mais laisse une copie intégrale des
/// échanges sur le disque. `conversations.rs` écarte de même un index illisible
/// en `.json.bak` plutôt que de le jeter.
///
/// Aucun de ces fichiers n'était couvert par l'effacement : après avoir cliqué
/// « Effacer les données locales », la totalité des conversations d'avant la
/// migration restait lisible dans le dossier de l'application. Un effacement
/// qui n'efface pas est pire qu'une absence d'effacement, parce qu'on cesse de
/// s'en méfier.
const LEGACY_TRANSCRIPTS: &[&str] = &[
    "conversations.json",
    "conversations.json.migrated",
    "conversations.json.bak",
];

pub fn clear(app: &AppHandle) -> AppResult<()> {
    let base = app_data(app)?;
    for name in ROOT_FILES {
        let path = base.join(name);
        if path.exists() {
            std::fs::remove_file(path)?;
        }
    }
    for name in LEGACY_TRANSCRIPTS {
        let path = base.join(name);
        if path.exists() {
            std::fs::remove_file(path)?;
        }
    }
    let conversations = base.join("conversations");
    if conversations.exists() {
        std::fs::remove_dir_all(conversations)?;
    }
    // La licence et le cache de droits sont délibérément conservés : effacer
    // ses données n'est pas se désactiver. `license.json` est d'ailleurs déjà
    // exclu de la sauvegarde pour la même raison.
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backup_paths_are_strictly_allowlisted() {
        assert!(allowed("settings.json"));
        assert!(allowed("conversations/index.json"));
        assert!(!allowed("license.json"));
        assert!(!allowed("../settings.json"));
    }

    /// L'effacement doit couvrir les transcriptions laissées par les chemins de
    /// reprise, pas seulement le magasin courant. `migrate_legacy_if_needed`
    /// renomme l'ancien magasin en `.json.migrated` au lieu de le supprimer :
    /// sans cette liste, une copie intégrale des conversations survivait à
    /// « Effacer les données locales ».
    #[test]
    fn legacy_transcripts_are_covered_by_the_erase_path() {
        assert!(LEGACY_TRANSCRIPTS.contains(&"conversations.json"));
        assert!(LEGACY_TRANSCRIPTS.contains(&"conversations.json.migrated"));
        assert!(LEGACY_TRANSCRIPTS.contains(&"conversations.json.bak"));
        // La licence n'est pas une donnée de conversation : effacer ses données
        // ne doit pas désactiver l'application.
        assert!(!LEGACY_TRANSCRIPTS.contains(&"license.json"));
        assert!(!ROOT_FILES.contains(&"license.json"));
    }
}
