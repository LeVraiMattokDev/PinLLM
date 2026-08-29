//! Contrat d'entitlements TokRouter pour PinLLM.
//!
//! L'endpoint est volontairement fixe et ne devient actif que lorsque le
//! backend TokRouter livre le contrat documenté dans
//! `docs/TOKROUTER_SYNC_AGENT_PROMPT.md`.

use serde::{Deserialize, Serialize};

use crate::commands::secrets::get_api_key_optional;
use crate::error::{AppError, AppResult};

const ENTITLEMENTS_URL: &str = "https://tokrouter.mattok.ch/api/v1/pinllm/entitlements";
const TOOL_PERMISSIONS_URL: &str = "https://tokrouter.mattok.ch/api/v1/pinllm/permissions";
const PINLLM_CONTRACT_VERSION: u16 = 1;

const SENSITIVE_TOOL_ACTIONS: &[&str] = &[
    "create_file",
    "edit_file",
    "apply_patch",
    "move_path",
    "delete_path",
    "execute_command",
    "git_commit",
    "plugin_tool",
];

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
    contract_version: u16,
    status: String,
    edition: Option<String>,
    #[serde(default)]
    feature_codes: Vec<String>,
    expires_at: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokRouterToolPermission {
    pub allowed: bool,
    pub checked_at: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<u64>,
    pub reason_code: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RemoteToolPermission {
    contract_version: u16,
    allowed: bool,
    expires_at: Option<u64>,
    reason_code: String,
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

fn local_tool_permission(allowed: bool, reason_code: &str) -> TokRouterToolPermission {
    TokRouterToolPermission {
        allowed,
        checked_at: now_ms(),
        expires_at: None,
        reason_code: reason_code.to_string(),
    }
}

pub(crate) fn is_sensitive_tool_action(action: &str) -> bool {
    SENSITIVE_TOOL_ACTIONS.contains(&action)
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
    if remote.contract_version != PINLLM_CONTRACT_VERSION {
        return Ok(local(
            "unavailable",
            Some("Version du contrat TokRouter non prise en charge. Mets PinLLM à jour.".to_string()),
        ));
    }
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

/// Vérifie les droits commerciaux pour une action locale sensible. L'URL est
/// compilée dans le binaire: aucune URL fournie par le serveur ou le frontend
/// n'est suivie, ce qui évite de transformer ce contrôle en primitive SSRF.
/// Une panne ou une réponse invalide donne une décision refusée. Le frontend
/// n'utilise cette commande que lorsqu'un entitlement TokRouter est actif.
pub async fn fetch_tool_permission(
    client: &reqwest::Client,
    action: &str,
) -> AppResult<TokRouterToolPermission> {
    if !is_sensitive_tool_action(action) {
        return Err(AppError::Validation(
            "action PinLLM non autorisée pour la vérification TokRouter".to_string(),
        ));
    }
    let Some(key) = get_api_key_optional("tokrouter")? else {
        return Ok(local_tool_permission(false, "missing_key"));
    };

    let response = match client
        .get(TOOL_PERMISSIONS_URL)
        .bearer_auth(key)
        .query(&[("capability", "local_tools"), ("action", action)])
        .send()
        .await
    {
        Ok(response) => response,
        Err(_) => return Ok(local_tool_permission(false, "unavailable")),
    };

    if response.status() == reqwest::StatusCode::UNAUTHORIZED {
        return Ok(local_tool_permission(false, "invalid_key"));
    }
    if response.status() == reqwest::StatusCode::FORBIDDEN {
        return Ok(local_tool_permission(false, "not_entitled"));
    }
    if !response.status().is_success() {
        return Ok(local_tool_permission(false, "unavailable"));
    }

    let remote: RemoteToolPermission = response
        .json()
        .await
        .map_err(|_| AppError::ProviderResponse("réponse de permission TokRouter invalide".to_string()))?;
    if remote.contract_version != PINLLM_CONTRACT_VERSION {
        return Ok(local_tool_permission(false, "incompatible_contract"));
    }
    if remote.reason_code.trim().is_empty() {
        return Err(AppError::ProviderResponse("code de permission TokRouter manquant".to_string()));
    }
    if remote.allowed && remote.expires_at.is_some_and(|expires_at| expires_at <= now_ms()) {
        return Ok(local_tool_permission(false, "permission_expired"));
    }
    Ok(TokRouterToolPermission {
        allowed: remote.allowed,
        checked_at: now_ms(),
        expires_at: remote.expires_at,
        reason_code: remote.reason_code,
    })
}

#[cfg(test)]
mod tests {
    use super::is_sensitive_tool_action;

    #[test]
    fn sensitive_tool_allowlist_rejects_read_only_and_unknown_actions() {
        assert!(is_sensitive_tool_action("edit_file"));
        assert!(is_sensitive_tool_action("plugin_tool"));
        assert!(!is_sensitive_tool_action("read_file"));
        assert!(!is_sensitive_tool_action("arbitrary_shell"));
    }
}
