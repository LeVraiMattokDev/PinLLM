//! Préférences utilisateur persistées, hors workspace — même schéma de
//! stockage que `provider_overrides.rs` : un JSON en clair dans le dossier
//! de données de l'appli (rien ici n'est un secret). Un seul objet,
//! remplacé intégralement à chaque sauvegarde (voir `commands::settings_cmds`),
//! pas de fusion partielle côté backend.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::error::{AppError, AppResult};

fn default_true() -> bool {
    true
}

fn default_max_tool_iterations() -> u32 {
    25
}

fn default_context_budget_tokens() -> u32 {
    32_000
}

fn default_max_tool_output_chars() -> u32 {
    20_000
}

fn default_agent_profile() -> String {
    "balanced".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelTarget {
    pub provider: String,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoutingRule {
    pub provider: String,
    pub model: String,
    #[serde(default)]
    pub keywords: Vec<String>,
}

/// Chaque champ a un `#[serde(default = "...")]` pour qu'un `settings.json`
/// ancien ou partiel (après ajout d'un futur champ) se désérialise toujours
/// sans erreur. Ne PAS dériver `Default` : `bool::default()` vaut `false`,
/// ce qui inverserait silencieusement le comportement historique de
/// `reopen_last_workspace` (l'appli a toujours rouvert le dernier workspace
/// avant l'existence de ce fichier — ce doit rester le défaut). L'impl
/// manuelle ci-dessous réutilise les mêmes fonctions que les attributs
/// `serde(default = ...)`, pour n'avoir qu'une seule source de vérité sur
/// les deux valeurs par défaut non triviales.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    #[serde(default = "default_true")]
    pub reopen_last_workspace: bool,
    /// "chat" | "work" ; `None` = comportement historique (toujours "work").
    #[serde(default)]
    pub default_mode: Option<String>,
    #[serde(default)]
    pub last_provider: Option<String>,
    #[serde(default)]
    pub last_model: Option<String>,
    #[serde(default = "default_max_tool_iterations")]
    pub max_tool_iterations: u32,
    #[serde(default)]
    pub temperature: Option<f32>,
    /// Étend (jamais ne réduit) la confirmation obligatoire : demande
    /// aussi confirmation avant `read_file`/`list_dir`. Les trois actions
    /// destructives (`create_file`/`edit_file`/`execute_command`)
    /// réclament une confirmation dans tous les cas — sauf si
    /// `auto_approve_work` est actif, seul réglage qui peut la désactiver
    /// (voir son propre commentaire ci-dessous et `CONFIRMATION_REQUIRED`
    /// côté frontend).
    #[serde(default)]
    pub confirm_reads: bool,
    /// Mode automatique du mode Work : quand actif, **aucune** action
    /// (lecture, écriture, commande shell) ne demande confirmation —
    /// `needsConfirmation` (agentLoop.ts) court-circuite tout, y compris
    /// `CONFIRMATION_REQUIRED`. Défaut `false` (comportement historique,
    /// confirmation obligatoire) : ce champ n'existant pas dans un
    /// `settings.json` antérieur à son introduction, `#[serde(default)]`
    /// désérialise en `false` — jamais activé silencieusement pour un
    /// utilisateur existant. Le sandboxing (`workspace::resolve_in_workspace`)
    /// reste actif dans tous les cas : ce réglage lève la confirmation UX
    /// côté frontend, jamais la limite au dossier de travail côté backend.
    #[serde(default)]
    pub auto_approve_work: bool,
    /// Autorisation separee pour le shell. Elle n'est jamais activee par une
    /// migration ou par le mode automatique des outils fichier.
    #[serde(default)]
    pub auto_approve_shell: bool,
    /// Réessaie les appels LLM transitoirement échoués. Désactivé par défaut
    /// pour préserver le comportement historique et éviter toute dépense
    /// supplémentaire sans choix explicite de l'utilisateur.
    #[serde(default)]
    pub auto_retry_on_failure: bool,
    #[serde(default = "default_context_budget_tokens")]
    pub context_budget_tokens: u32,
    #[serde(default = "default_max_tool_output_chars")]
    pub max_tool_output_chars: u32,
    #[serde(default = "default_agent_profile")]
    pub agent_profile: String,
    #[serde(default)]
    pub comparison_targets: Vec<ModelTarget>,
    #[serde(default)]
    pub routing_rules: Vec<RoutingRule>,
    #[serde(default)]
    pub favorite_models: Vec<String>,
    #[serde(default)]
    pub monthly_budget_usd: Option<f64>,
    /// Présentation/tutoriel de premier lancement (OnboardingTour.tsx) déjà
    /// vue. `#[serde(default)]` vaut `false` pour un `settings.json`
    /// antérieur à ce champ : un utilisateur déjà installé la reverrait donc
    /// une fois après mise à jour — acceptable, contrairement à
    /// `reopen_last_workspace`/`auto_approve_work` qui avaient un vrai
    /// comportement historique à préserver.
    #[serde(default)]
    pub onboarding_seen: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            reopen_last_workspace: default_true(),
            default_mode: None,
            last_provider: None,
            last_model: None,
            max_tool_iterations: default_max_tool_iterations(),
            temperature: None,
            confirm_reads: false,
            auto_approve_work: false,
            auto_approve_shell: false,
            auto_retry_on_failure: false,
            context_budget_tokens: default_context_budget_tokens(),
            max_tool_output_chars: default_max_tool_output_chars(),
            agent_profile: default_agent_profile(),
            comparison_targets: Vec::new(),
            routing_rules: Vec::new(),
            favorite_models: Vec::new(),
            monthly_budget_usd: None,
            onboarding_seen: false,
        }
    }
}

fn settings_path(app: &AppHandle) -> AppResult<PathBuf> {
    let dir = app.path().app_data_dir().map_err(|e| AppError::InvalidPath(e.to_string()))?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join("settings.json"))
}

/// Un `settings.json` corrompu (écriture interrompue, édition manuelle
/// invalide) ne doit jamais empêcher l'appli de démarrer : `get_settings`
/// est appelé sans filet au montage du frontend (voir App.tsx), donc une
/// erreur ici bloquerait l'appli sur un écran vide. On retombe sur les
/// valeurs par défaut plutôt que de propager l'erreur de parsing — le
/// fichier corrompu est renommé en `.bak` (best-effort) pour ne pas perdre
/// la trace de ce qui s'est passé.
pub fn load(app: &AppHandle) -> AppResult<AppSettings> {
    let path = settings_path(app)?;
    if !path.exists() {
        return Ok(AppSettings::default());
    }
    let raw = std::fs::read_to_string(&path)?;
    if raw.trim().is_empty() {
        return Ok(AppSettings::default());
    }
    Ok(serde_json::from_str(&raw).unwrap_or_else(|_| {
        let _ = std::fs::rename(&path, path.with_extension("json.bak"));
        AppSettings::default()
    }))
}

/// Écriture atomique (fichier temporaire puis renommage) : une interruption
/// en cours d'écriture (crash, coupure de courant, fermeture forcée — le
/// profil release tourne avec `panic = "abort"`) ne doit jamais laisser un
/// `settings.json` tronqué sur le disque.
pub fn save(app: &AppHandle, settings: &AppSettings) -> AppResult<()> {
    let path = settings_path(app)?;
    let tmp_path = path.with_extension("json.tmp");
    std::fs::write(&tmp_path, serde_json::to_string_pretty(settings)?)?;
    std::fs::rename(&tmp_path, &path)?;
    Ok(())
}
