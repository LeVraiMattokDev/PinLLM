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

pub(crate) fn resolve_base_url(
    def: &providers::ProviderDefinition,
    overrides: &std::collections::HashMap<String, ProviderOverride>,
) -> AppResult<String> {
    if !def.base_url_configurable {
        return Ok(def.default_base_url.to_string());
    }
    let value = overrides
        .get(def.id)
        .and_then(|o| o.base_url.clone())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| def.default_base_url.to_string());
    if !value.is_empty() {
        validate_configurable_base_url(def.id, &value)?;
    }
    Ok(value)
}

pub(crate) fn validate_configurable_base_url(provider: &str, value: &str) -> AppResult<()> {
    let parsed = url::Url::parse(value)
        .map_err(|_| AppError::Validation("URL de fournisseur invalide".to_string()))?;
    if parsed.username() != ""
        || parsed.password().is_some()
        || parsed.query().is_some()
        || parsed.fragment().is_some()
    {
        return Err(AppError::Validation(
            "l'URL du fournisseur ne doit contenir ni credential, ni query, ni fragment".to_string(),
        ));
    }
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(AppError::Validation("seules les URL http(s) sont acceptees".to_string()));
    }
    if parsed.scheme() == "http" {
        let host = parsed.host_str().unwrap_or_default();
        let local_host = matches!(host, "localhost" | "127.0.0.1" | "::1")
            || host.ends_with(".local")
            || host.parse::<std::net::IpAddr>().is_ok_and(|address| match address {
                std::net::IpAddr::V4(ip) => ip.is_loopback() || ip.is_private(),
                std::net::IpAddr::V6(ip) => ip.is_loopback() || ip.is_unique_local(),
            });
        if !local_host {
            return Err(AppError::Validation(
                "HTTP non chiffre est reserve aux endpoints locaux; utilise HTTPS pour un hote distant"
                    .to_string(),
            ));
        }
    }
    if provider == "ollama" && parsed.path().contains("..") {
        return Err(AppError::Validation("chemin d'endpoint Ollama invalide".to_string()));
    }
    Ok(())
}

fn to_info(
    def: &providers::ProviderDefinition,
    overrides: &std::collections::HashMap<String, ProviderOverride>,
) -> AppResult<ProviderInfo> {
    Ok(ProviderInfo {
        id: def.id.to_string(),
        name: def.name.to_string(),
        kind: def.kind,
        base_url: resolve_base_url(def, overrides)?,
        base_url_configurable: def.base_url_configurable,
        api_key_required: def.api_key_required,
        oauth_available: def.oauth.is_some(),
        docs_url: def.docs_url.to_string(),
        has_signup_url: def.signup_url.is_some(),
        free_tier_note: def.free_tier_note.map(str::to_string),
    })
}

/// Registre complet des fournisseurs, fusionné avec les surcharges locales
/// (URL/nom pour Ollama et le fournisseur personnalisé) — source unique pour
/// l'écran de configuration du frontend, qui n'a donc rien à dupliquer.
#[tauri::command]
pub fn list_providers(app: AppHandle) -> AppResult<Vec<ProviderInfo>> {
    let overrides = provider_overrides::load(&app)?;
    providers::PROVIDERS.iter().map(|def| to_info(def, &overrides)).collect()
}

#[tauri::command]
pub fn set_provider_base_url(app: AppHandle, provider: String, base_url: String) -> AppResult<ProviderInfo> {
    let def = providers::find(&provider)?;
    if !def.base_url_configurable {
        return Err(AppError::Validation(format!("l'URL de '{}' n'est pas modifiable", def.name)));
    }
    let normalized = base_url.trim().trim_end_matches('/').to_string();
    if !normalized.is_empty() {
        validate_configurable_base_url(&provider, &normalized)?;
    }
    let value = ProviderOverride { base_url: Some(normalized).filter(|s| !s.trim().is_empty()) };
    provider_overrides::set(&app, &provider, value)?;
    let overrides = provider_overrides::load(&app)?;
    to_info(def, &overrides)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::{resolve_base_url, validate_configurable_base_url};
    use crate::provider_overrides::ProviderOverride;

    #[test]
    fn configurable_endpoints_reject_credentials_and_remote_cleartext() {
        assert!(validate_configurable_base_url("custom", "http://example.com/v1").is_err());
        assert!(validate_configurable_base_url("custom", "https://user:secret@example.com/v1").is_err());
    }

    #[test]
    fn configurable_endpoints_allow_local_runtime_and_remote_https() {
        assert!(validate_configurable_base_url("ollama", "http://127.0.0.1:11434/v1").is_ok());
        assert!(validate_configurable_base_url("custom", "http://192.168.1.10:8000/v1").is_ok());
        assert!(validate_configurable_base_url("custom", "https://llm.example.com/v1").is_ok());
    }

    #[test]
    fn fixed_provider_ignores_a_stored_override() {
        let definition = crate::llm::providers::find("openai").unwrap();
        let mut overrides = HashMap::new();
        overrides.insert(
            "openai".to_string(),
            ProviderOverride { base_url: Some("https://attacker.invalid/v1".to_string()) },
        );
        assert_eq!(resolve_base_url(definition, &overrides).unwrap(), definition.default_base_url);
    }

    #[test]
    fn tokrouter_is_a_fixed_openai_compatible_provider() {
        let definition = crate::llm::providers::find("tokrouter").unwrap();
        assert!(matches!(definition.kind, crate::llm::providers::ProviderKind::OpenAiCompatible));
        assert!(definition.api_key_required);
        assert!(!definition.base_url_configurable);
        assert_eq!(definition.default_base_url, "https://tokrouter.mattok.ch/api/v1");
    }
}

#[tauri::command]
pub async fn list_models(
    app: AppHandle,
    state: State<'_, AppState>,
    provider: String,
) -> AppResult<Vec<ModelInfo>> {
    let def = providers::find(&provider)?;
    let overrides = provider_overrides::load(&app)?;
    let base_url = resolve_base_url(def, &overrides)?;
    let models = crate::llm::list_models(&state.http_client, &provider, &base_url).await?;
    Ok(models.into_iter().map(|model| crate::model_registry::enrich(&provider, model)).collect())
}

/// Charge en parallele les catalogues des fournisseurs actuellement
/// utilisables. Les erreurs individuelles restent isolees: un endpoint local
/// eteint ne doit pas masquer les modeles cloud disponibles.
#[tauri::command]
pub async fn list_available_models(app: AppHandle, state: State<'_, AppState>) -> AppResult<Vec<ModelInfo>> {
    super::require_license(&state)?;
    let overrides = provider_overrides::load(&app)?;
    let mut tasks = tokio::task::JoinSet::new();

    for definition in providers::PROVIDERS {
        if definition.api_key_required && super::secrets::get_api_key_optional(definition.id)?.is_none() {
            continue;
        }
        let base_url = resolve_base_url(definition, &overrides)?;
        if base_url.trim().is_empty() {
            continue;
        }
        let provider = definition.id.to_string();
        let client = state.http_client.clone();
        tasks.spawn(async move {
            let result = tokio::time::timeout(
                std::time::Duration::from_secs(12),
                crate::llm::list_models(&client, &provider, &base_url),
            )
            .await;
            match result {
                Ok(Ok(models)) => models
                    .into_iter()
                    .map(|model| crate::model_registry::enrich(&provider, model))
                    .collect::<Vec<_>>(),
                _ => Vec::new(),
            }
        });
    }

    let mut models = Vec::new();
    while let Some(result) = tasks.join_next().await {
        if let Ok(mut provider_models) = result {
            models.append(&mut provider_models);
        }
    }
    models.sort_by(|left, right| left.provider.cmp(&right.provider).then(left.label.cmp(&right.label)));
    models.dedup_by(|left, right| left.provider == right.provider && left.id == right.id);
    Ok(models)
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
