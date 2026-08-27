use serde::Serialize;
use tauri::{AppHandle, State};

use crate::error::{AppError, AppResult};
use crate::llm::providers::{self, ProviderKind};
use crate::llm::ModelInfo;
use crate::oauth;
use crate::provider_overrides::{self, ProviderOverride};
use crate::state::AppState;

use super::secrets::save_api_key;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderInfo {
    pub id: String,
    pub name: String,
    pub kind: ProviderKind,
    pub base_url: String,
    pub base_url_configurable: bool,
    pub api_key_required: bool,
    pub oauth_available: bool,
    pub docs_url: String,
    /// La commande `open_provider_link` résout l'URL réelle côté Rust depuis
    /// le registre (jamais transmise en clair au frontend) — ce booléen dit
    /// juste si un bouton "Obtenir une clé" distinct de "Documentation" a un
    /// sens pour ce fournisseur.
    pub has_signup_url: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub free_tier_note: Option<String>,
}

fn resolve_base_url(
    def: &providers::ProviderDefinition,
    overrides: &std::collections::HashMap<String, ProviderOverride>,
) -> String {
    overrides
        .get(def.id)
        .and_then(|o| o.base_url.clone())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| def.default_base_url.to_string())
}

fn to_info(
    def: &providers::ProviderDefinition,
    overrides: &std::collections::HashMap<String, ProviderOverride>,
) -> ProviderInfo {
    ProviderInfo {
        id: def.id.to_string(),
        name: overrides.get(def.id).and_then(|o| o.name.clone()).unwrap_or_else(|| def.name.to_string()),
        kind: def.kind,
        base_url: resolve_base_url(def, overrides),
        base_url_configurable: def.base_url_configurable,
        api_key_required: def.api_key_required,
        oauth_available: def.oauth.is_some(),
        docs_url: def.docs_url.to_string(),
        has_signup_url: def.signup_url.is_some(),
        free_tier_note: def.free_tier_note.map(str::to_string),
    }
}

/// Registre complet des fournisseurs, fusionné avec les surcharges locales
/// (URL/nom pour Ollama et le fournisseur personnalisé) — source unique pour
/// l'écran de configuration du frontend, qui n'a donc rien à dupliquer.
#[tauri::command]
pub fn list_providers(app: AppHandle) -> AppResult<Vec<ProviderInfo>> {
    let overrides = provider_overrides::load(&app)?;
    Ok(providers::PROVIDERS.iter().map(|def| to_info(def, &overrides)).collect())
}

#[tauri::command]
pub fn set_provider_base_url(
    app: AppHandle,
    provider: String,
    base_url: String,
    name: Option<String>,
) -> AppResult<ProviderInfo> {
    let def = providers::find(&provider)?;
    if !def.base_url_configurable {
        return Err(AppError::Validation(format!("l'URL de '{}' n'est pas modifiable", def.name)));
    }
    let value = ProviderOverride {
        base_url: Some(base_url).filter(|s| !s.trim().is_empty()),
        name: name.filter(|s| !s.trim().is_empty()),
    };
    provider_overrides::set(&app, &provider, value)?;
    let overrides = provider_overrides::load(&app)?;
    Ok(to_info(def, &overrides))
}

#[tauri::command]
pub async fn list_models(
    app: AppHandle,
    state: State<'_, AppState>,
    provider: String,
) -> AppResult<Vec<ModelInfo>> {
    let def = providers::find(&provider)?;
    let overrides = provider_overrides::load(&app)?;
    let base_url = resolve_base_url(def, &overrides);
    crate::llm::list_models(&state.http_client, &provider, &base_url).await
}

/// Ouvre le navigateur système sur le flux OAuth du fournisseur et attend
/// l'autorisation ; la clé obtenue est stockée exactement comme une clé
/// saisie manuellement (voir `commands::secrets`). Ne s'applique qu'aux
/// fournisseurs qui déclarent `oauth` dans le registre (aujourd'hui
/// seulement OpenRouter).
#[tauri::command]
pub async fn connect_provider_oauth(state: State<'_, AppState>, provider: String) -> AppResult<()> {
    let def = providers::find(&provider)?;
    let oauth_config = def
        .oauth
        .ok_or_else(|| AppError::Validation(format!("'{}' ne propose pas de connexion OAuth", def.name)))?;
    let key = oauth::run_pkce_flow(&state.http_client, &oauth_config).await?;
    save_api_key(provider, key)
}

/// Distingue la doc générale de la page d'inscription/clé API — `Signup`
/// retombe sur `docs_url` si le fournisseur n'a pas de `signup_url` dédiée.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProviderLinkKind {
    Docs,
    Signup,
}

/// Ouvre le navigateur système sur la documentation ou la page d'inscription
/// d'un fournisseur. L'URL est toujours résolue depuis le registre statique
/// côté Rust à partir du seul `provider` reçu — le frontend ne peut donc
/// jamais faire ouvrir une URL arbitraire via cette commande.
#[tauri::command]
pub fn open_provider_link(provider: String, link: ProviderLinkKind) -> AppResult<()> {
    let def = providers::find(&provider)?;
    let url = match link {
        ProviderLinkKind::Signup => def.signup_url.unwrap_or(def.docs_url),
        ProviderLinkKind::Docs => def.docs_url,
    };
    if url.is_empty() {
        return Err(AppError::Validation(format!("aucun lien disponible pour '{}'", def.name)));
    }
    open::that(url)?;
    Ok(())
}
