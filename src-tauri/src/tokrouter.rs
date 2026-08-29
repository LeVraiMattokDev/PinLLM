//! Contrat d'entitlements TokRouter pour PinLLM.
//!
//! L'endpoint est volontairement fixe et ne devient actif que lorsque le
//! backend TokRouter livre le contrat documenté dans
//! `docs/TOKROUTER_SYNC_AGENT_PROMPT.md`.

use serde::{Deserialize, Serialize};

use crate::commands::secrets::get_api_key_optional;
use crate::error::{AppError, AppResult};

const ENTITLEMENTS_URL: &str = "https://tokrouter.mattok.ch/api/v1/pinllm/entitlements";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokRouterEntitlements {
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edition: Option<String>,
    pub feature_codes: Vec<String>,
    pub checked_at: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RemoteEntitlements {
    status: String,
    edition: Option<String>,
    #[serde(default)]
    feature_codes: Vec<String>,
    expires_at: Option<u64>,
}

fn now_ms() -> u64 {
    time::OffsetDateTime::now_utc().unix_timestamp_nanos().unsigned_abs() as u64 / 1_000_000
}

fn local(status: &str, message: Option<String>) -> TokRouterEntitlements {
    TokRouterEntitlements {
        status: status.to_string(),
        edition: None,
        feature_codes: Vec::new(),
        checked_at: now_ms(),
        expires_at: None,
        message,
    }
}

pub async fn fetch(client: &reqwest::Client) -> AppResult<TokRouterEntitlements> {
    let Some(key) = get_api_key_optional("tokrouter")? else {
        return Ok(local(
            "missingKey",
            Some("Connecte une clé TokRouter pour synchroniser les droits.".to_string()),
        ));
    };

    let response = match client.get(ENTITLEMENTS_URL).bearer_auth(key).send().await {
        Ok(response) => response,
        Err(_) => {
            return Ok(local("unavailable", Some("Synchronisation TokRouter indisponible.".to_string())))
        }
    };
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(local(
            "unavailable",
            Some("L'endpoint d'entitlements TokRouter n'est pas encore déployé.".to_string()),
        ));
    }
    if response.status() == reqwest::StatusCode::UNAUTHORIZED {
        return Ok(local("inactive", Some("Clé TokRouter invalide ou révoquée.".to_string())));
    }
    if !response.status().is_success() {
        return Ok(local(
            "unavailable",
            Some("Impossible de synchroniser les droits TokRouter.".to_string()),
        ));
    }
    let remote: RemoteEntitlements = response
        .json()
        .await
        .map_err(|_| AppError::ProviderResponse("réponse d'entitlements TokRouter invalide".to_string()))?;
    if !matches!(remote.status.as_str(), "active" | "inactive") {
        return Err(AppError::ProviderResponse("statut d'entitlements TokRouter invalide".to_string()));
    }
    if let Some(edition) = remote.edition.as_deref() {
        if !matches!(edition, "free" | "pro" | "team") {
            return Err(AppError::ProviderResponse("édition TokRouter invalide".to_string()));
        }
    }
    if remote.status == "active" && remote.expires_at.is_some_and(|expires_at| expires_at <= now_ms()) {
        return Ok(local(
            "inactive",
            Some("Les droits TokRouter ont expiré. Synchronise ton abonnement.".to_string()),
        ));
    }
    Ok(TokRouterEntitlements {
        status: remote.status,
        edition: remote.edition,
        feature_codes: remote.feature_codes,
        checked_at: now_ms(),
        expires_at: remote.expires_at,
        message: None,
    })
}
