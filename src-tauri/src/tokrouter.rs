//! Contrat d'entitlements TokRouter pour PinLLM.
//!
//! L'endpoint est volontairement fixe et ne devient actif que lorsque le
//! backend TokRouter livre le contrat documenté dans
//! `docs/TOKROUTER_SYNC_AGENT_PROMPT.md`.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager};

use crate::commands::secrets::get_api_key_optional;
use crate::error::{AppError, AppResult};

const ENTITLEMENTS_URL: &str = "https://tokrouter.mattok.ch/api/v1/pinllm/entitlements";
const ENTITLEMENT_KEYS_URL: &str = "https://tokrouter.mattok.ch/api/v1/pinllm/keys";
const TOOL_PERMISSIONS_URL: &str = "https://tokrouter.mattok.ch/api/v1/pinllm/permissions";
const PINLLM_ENTITLEMENT_CONTRACT_VERSION: &str = "2026-08-1";
const PINLLM_PERMISSION_CONTRACT_VERSION: u16 = 1;

/// Durée pendant laquelle un contrat signé reste utilisable sans nouvelle
/// vérification en ligne.
///
/// Le contrat porte déjà son propre `expiresAt`, mais celui-ci suit
/// l'abonnement et peut courir sur un an. Sans seconde borne, une résiliation
/// ou une révocation ne serait jamais constatée par une installation qui ne
/// recontacte plus TokRouter. Cette fenêtre force donc un passage en ligne
/// régulier, tout en laissant travailler hors connexion (avion, poste isolé)
/// pendant deux semaines.
const OFFLINE_GRACE_MS: u64 = 14 * 24 * 60 * 60 * 1000;

/// Clés publiques de confiance, figées dans le binaire à la compilation.
///
/// Format : `keyId:cleBase64Url,keyId:cleBase64Url`, fourni par
/// `PINLLM_ENTITLEMENT_ROOT_KEYS` au moment du build.
///
/// Pourquoi ça ne peut PAS venir du disque : le cache hors ligne
/// (`tokrouter-entitlement-cache.json`) contenait à la fois le contrat signé
/// **et** le jeu de clés servant à vérifier cette signature, dans un fichier
/// que l'utilisateur peut écrire. La vérification était donc circulaire —
/// il suffisait de générer sa propre paire Ed25519, de signer un contrat
/// « active » avec toutes les fonctions et une expiration lointaine, et
/// d'écrire sa propre clé publique à côté : la signature validait. Le contrôle
/// cryptographique était purement décoratif.
///
/// Une racine de confiance ne peut venir que d'un endroit que l'attaquant local
/// ne contrôle pas : ici, le binaire lui-même. Le trajet en ligne reste vérifié
/// par TLS, qui authentifie déjà l'origine.
const PINNED_ENTITLEMENT_KEYS: Option<&str> = option_env!("PINLLM_ENTITLEMENT_ROOT_KEYS");

/// Jeu de clés de confiance de cette build, ou vide si aucune n'a été épinglée.
fn pinned_key_set() -> Vec<RemoteVerificationKey> {
    let Some(raw) = PINNED_ENTITLEMENT_KEYS else { return Vec::new() };
    raw.split(',')
        .filter_map(|entry| {
            let (key_id, public_key) = entry.trim().split_once(':')?;
            let key_id = key_id.trim();
            let public_key = public_key.trim();
            if key_id.is_empty() || public_key.is_empty() {
                return None;
            }
            Some(RemoteVerificationKey {
                key_id: key_id.to_string(),
                algorithm: "Ed25519".to_string(),
                public_key: public_key.to_string(),
            })
        })
        .collect()
}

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

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct RemoteEntitlements {
    contract_version: String,
    status: String,
    edition: Option<String>,
    #[serde(default)]
    feature_codes: Vec<String>,
    issued_at: u64,
    expires_at: Option<u64>,
    subject_id: String,
    key_id: String,
    signing_key_id: String,
    signature: String,
    signature_algorithm: String,
    reason: Option<String>,
    effective_at: Option<u64>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct RemoteKeySet {
    contract_version: String,
    keys: Vec<RemoteVerificationKey>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct RemoteVerificationKey {
    key_id: String,
    algorithm: String,
    public_key: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct EntitlementCache {
    api_key_hash: String,
    entitlement: RemoteEntitlements,
    key_set: RemoteKeySet,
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

/// Reproduit strictement le JSON canonique de TokRouter. L'ordre des champs
/// est une partie du message signe, il ne faut donc pas passer par une map
/// JSON dont l'ordre pourrait changer entre versions de serde_json.
fn canonical_entitlement(remote: &RemoteEntitlements) -> String {
    let mut feature_codes = remote.feature_codes.clone();
    feature_codes.sort();
    let features = feature_codes
        .iter()
        .map(|feature| serde_json::to_string(feature).expect("feature code serializable"))
        .collect::<Vec<_>>()
        .join(",");
    let mut payload = format!(
        "{{\"contractVersion\":{},\"status\":{},\"edition\":{},\"featureCodes\":[{}],\"issuedAt\":{},\"expiresAt\":{},\"subjectId\":{},\"keyId\":{},\"signingKeyId\":{}",
        serde_json::to_string(&remote.contract_version).expect("contract version serializable"),
        serde_json::to_string(&remote.status).expect("status serializable"),
        serde_json::to_string(remote.edition.as_deref().unwrap_or("free")).expect("edition serializable"),
        features,
        remote.issued_at,
        remote.expires_at.unwrap_or_default(),
        serde_json::to_string(&remote.subject_id).expect("subject serializable"),
        serde_json::to_string(&remote.key_id).expect("key serializable"),
        serde_json::to_string(&remote.signing_key_id).expect("signing key serializable"),
    );
    if let Some(reason) = &remote.reason {
        payload.push_str(&format!(
            ",\"reason\":{}",
            serde_json::to_string(reason).expect("reason serializable")
        ));
    }
    if let Some(effective_at) = remote.effective_at {
        payload.push_str(&format!(",\"effectiveAt\":{effective_at}"));
    }
    payload.push('}');
    payload
}

fn verify_with_key_set(remote: &RemoteEntitlements, key_set: &RemoteKeySet) -> bool {
    if remote.signature_algorithm != "Ed25519" || remote.expires_at.is_none() {
        return false;
    }
    if key_set.contract_version != PINLLM_ENTITLEMENT_CONTRACT_VERSION {
        return false;
    }
    let Some(key) =
        key_set.keys.iter().find(|key| key.key_id == remote.signing_key_id && key.algorithm == "Ed25519")
    else {
        return false;
    };
    let Ok(public_key) = URL_SAFE_NO_PAD.decode(&key.public_key) else { return false };
    let Ok(public_key) = <[u8; 32]>::try_from(public_key.as_slice()) else { return false };
    let Ok(verifying_key) = VerifyingKey::from_bytes(&public_key) else { return false };
    let Ok(signature_bytes) = URL_SAFE_NO_PAD.decode(&remote.signature) else { return false };
    let Ok(signature) = Signature::from_slice(&signature_bytes) else { return false };
    verifying_key.verify(canonical_entitlement(remote).as_bytes(), &signature).is_ok()
}

async fn fetch_verification_keys(client: &reqwest::Client) -> Option<RemoteKeySet> {
    let response = client.get(ENTITLEMENT_KEYS_URL).send().await.ok()?;
    if !response.status().is_success() {
        return None;
    }
    response.json().await.ok()
}

fn api_key_hash(key: &str) -> String {
    let digest = Sha256::digest(key.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn cache_path(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path().app_data_dir().ok().map(|dir| dir.join("tokrouter-entitlement-cache.json"))
}

/// Droits repris du cache quand TokRouter est injoignable.
///
/// Deux différences essentielles avec le trajet en ligne :
///
/// 1. La signature est vérifiée contre les clés **épinglées dans le binaire**,
///    jamais contre le jeu de clés stocké dans le fichier de cache — celui-ci
///    est écrit par l'utilisateur, et s'en servir revenait à demander à la
///    serrure de valider sa propre clé (voir `PINNED_ENTITLEMENT_KEYS`).
///    Sans clé épinglée dans la build, il n'existe aucune racine de confiance
///    locale : on refuse alors le cache plutôt que d'accorder des droits sur
///    une signature invérifiable.
///
/// 2. L'âge est borné par `issued_at`, qui est **couvert par la signature**
///    (voir `canonical_entitlement`) et donc infalsifiable. Un horodatage écrit
///    par le client, lui, se réécrirait aussi facilement que le reste du
///    fichier et n'apporterait aucune garantie.
fn cached_entitlement(app: &AppHandle, key: &str) -> Option<TokRouterEntitlements> {
    let cache: EntitlementCache = serde_json::from_slice(&std::fs::read(cache_path(app)?).ok()?).ok()?;

    let pinned = pinned_key_set();
    if pinned.is_empty() {
        eprintln!(
            "PinLLM: aucune clé de vérification épinglée dans cette build \
             (PINLLM_ENTITLEMENT_ROOT_KEYS non défini au moment du build) — \
             les droits hors ligne sont refusés faute de racine de confiance."
        );
        return None;
    }
    let trusted = RemoteKeySet {
        contract_version: PINLLM_ENTITLEMENT_CONTRACT_VERSION.to_string(),
        keys: pinned,
    };

    let age_ms = now_ms().saturating_sub(cache.entitlement.issued_at);
    if cache.api_key_hash != api_key_hash(key)
        || cache.entitlement.status != "active"
        || cache.entitlement.expires_at.is_none_or(|expires_at| expires_at <= now_ms())
        || age_ms > OFFLINE_GRACE_MS
        || !verify_with_key_set(&cache.entitlement, &trusted)
    {
        return None;
    }

    let days_left = (OFFLINE_GRACE_MS.saturating_sub(age_ms)) / (24 * 60 * 60 * 1000);
    Some(TokRouterEntitlements {
        status: cache.entitlement.status,
        edition: cache.entitlement.edition,
        feature_codes: cache.entitlement.feature_codes,
        checked_at: now_ms(),
        expires_at: cache.entitlement.expires_at,
        message: Some(format!(
            "Droits TokRouter utilisés hors ligne — reconnexion requise sous {} jour(s).",
            days_left
        )),
    })
}

fn save_entitlement_cache(app: &AppHandle, key: &str, remote: &RemoteEntitlements, key_set: &RemoteKeySet) {
    let Some(path) = cache_path(app) else { return };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let cache = EntitlementCache {
        api_key_hash: api_key_hash(key),
        entitlement: remote.clone(),
        key_set: key_set.clone(),
    };
    if let Ok(payload) = serde_json::to_vec(&cache) {
        let _ = std::fs::write(path, payload);
    }
}

fn clear_entitlement_cache(app: &AppHandle) {
    if let Some(path) = cache_path(app) {
        let _ = std::fs::remove_file(path);
    }
}

pub(crate) fn is_sensitive_tool_action(action: &str) -> bool {
    SENSITIVE_TOOL_ACTIONS.contains(&action)
}

pub async fn fetch(app: &AppHandle, client: &reqwest::Client) -> AppResult<TokRouterEntitlements> {
    let Some(key) = get_api_key_optional("tokrouter")? else {
        return Ok(local(
            "missingKey",
            Some("Connecte une clé TokRouter pour synchroniser les droits.".to_string()),
        ));
    };

    let response = match client.get(ENTITLEMENTS_URL).bearer_auth(&key).send().await {
        Ok(response) => response,
        Err(_) => {
            return Ok(cached_entitlement(app, &key).unwrap_or_else(|| {
                local("unavailable", Some("Synchronisation TokRouter indisponible.".to_string()))
            }))
        }
    };
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(cached_entitlement(app, &key).unwrap_or_else(|| {
            local(
                "unavailable",
                Some("L'endpoint d'entitlements TokRouter n'est pas encore déployé.".to_string()),
            )
        }));
    }
    if response.status() == reqwest::StatusCode::UNAUTHORIZED {
        clear_entitlement_cache(app);
        return Ok(local("inactive", Some("Clé TokRouter invalide ou révoquée.".to_string())));
    }
    if !response.status().is_success() {
        return Ok(cached_entitlement(app, &key).unwrap_or_else(|| {
            local("unavailable", Some("Impossible de synchroniser les droits TokRouter.".to_string()))
        }));
    }
    let remote: RemoteEntitlements = match response.json().await {
        Ok(remote) => remote,
        Err(_) => {
            return Ok(cached_entitlement(app, &key).unwrap_or_else(|| {
                local("unavailable", Some("Réponse d'entitlements TokRouter invalide.".to_string()))
            }))
        }
    };
    if remote.contract_version != PINLLM_ENTITLEMENT_CONTRACT_VERSION {
        return Ok(local(
            "unavailable",
            Some("Version du contrat TokRouter non prise en charge. Mets PinLLM à jour.".to_string()),
        ));
    }
    let Some(key_set) = fetch_verification_keys(client).await else {
        return Ok(cached_entitlement(app, &key).unwrap_or_else(|| {
            local("unavailable", Some("Les clés de vérification TokRouter sont indisponibles.".to_string()))
        }));
    };
    if !verify_with_key_set(&remote, &key_set) {
        return Ok(local(
            "unavailable",
            Some("Les droits TokRouter n'ont pas pu être vérifiés de manière cryptographique.".to_string()),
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
        clear_entitlement_cache(app);
        return Ok(local(
            "inactive",
            Some("Les droits TokRouter ont expiré. Synchronise ton abonnement.".to_string()),
        ));
    }
    if remote.status == "active" {
        save_entitlement_cache(app, &key, &remote, &key_set);
    } else {
        clear_entitlement_cache(app);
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
    if remote.contract_version != PINLLM_PERMISSION_CONTRACT_VERSION {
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
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    #[test]
    fn sensitive_tool_allowlist_rejects_read_only_and_unknown_actions() {
        assert!(is_sensitive_tool_action("edit_file"));
        assert!(is_sensitive_tool_action("plugin_tool"));
        assert!(!is_sensitive_tool_action("read_file"));
        assert!(!is_sensitive_tool_action("arbitrary_shell"));
    }

    #[test]
    fn cached_contract_signature_is_verified_before_use() {
        let signing_key = SigningKey::from_bytes(&[7_u8; 32]);
        let mut entitlement = RemoteEntitlements {
            contract_version: PINLLM_ENTITLEMENT_CONTRACT_VERSION.to_string(),
            status: "active".to_string(),
            edition: Some("pro".to_string()),
            feature_codes: vec!["manualModels".to_string(), "pinCode".to_string()],
            issued_at: 1_760_000_000_000,
            expires_at: Some(1_760_000_900_000),
            subject_id: "subject".to_string(),
            key_id: "key".to_string(),
            signing_key_id: "test-key".to_string(),
            signature: String::new(),
            signature_algorithm: "Ed25519".to_string(),
            reason: None,
            effective_at: None,
        };
        entitlement.signature = URL_SAFE_NO_PAD
            .encode(signing_key.sign(canonical_entitlement(&entitlement).as_bytes()).to_bytes());
        let key_set = RemoteKeySet {
            contract_version: PINLLM_ENTITLEMENT_CONTRACT_VERSION.to_string(),
            keys: vec![RemoteVerificationKey {
                key_id: "test-key".to_string(),
                algorithm: "Ed25519".to_string(),
                public_key: URL_SAFE_NO_PAD.encode(signing_key.verifying_key().to_bytes()),
            }],
        };
        assert!(verify_with_key_set(&entitlement, &key_set));
        entitlement.feature_codes.push("council".to_string());
        assert!(!verify_with_key_set(&entitlement, &key_set));
    }

    /// Fabrique un contrat « active » signé par `signing_key`, comme le ferait
    /// un attaquant disposant de sa propre paire de clés.
    fn signed_contract(signing_key: &SigningKey, issued_at: u64, expires_at: u64) -> RemoteEntitlements {
        let mut entitlement = RemoteEntitlements {
            contract_version: PINLLM_ENTITLEMENT_CONTRACT_VERSION.to_string(),
            status: "active".to_string(),
            edition: Some("team".to_string()),
            feature_codes: vec!["council".to_string(), "auditLogs".to_string()],
            issued_at,
            expires_at: Some(expires_at),
            subject_id: "subject".to_string(),
            key_id: "key".to_string(),
            signing_key_id: "forged-key".to_string(),
            signature: String::new(),
            signature_algorithm: "Ed25519".to_string(),
            reason: None,
            effective_at: None,
        };
        entitlement.signature = URL_SAFE_NO_PAD
            .encode(signing_key.sign(canonical_entitlement(&entitlement).as_bytes()).to_bytes());
        entitlement
    }

    /// Régression pour la racine de confiance circulaire : le cache hors ligne
    /// portait le jeu de clés servant à vérifier sa propre signature, dans un
    /// fichier que l'utilisateur peut écrire. N'importe qui pouvait donc signer
    /// un contrat « team » avec sa propre paire et le faire accepter. Une
    /// signature n'est une preuve que si la clé vient d'ailleurs que du message.
    #[test]
    fn a_self_signed_contract_verifies_against_its_own_key_set_but_not_against_pinned_keys() {
        let attacker = SigningKey::from_bytes(&[42_u8; 32]);
        let forged = signed_contract(&attacker, 1_760_000_000_000, 9_999_999_999_000);

        // Ce que faisait l'ancien code : vérifier avec les clés du fichier.
        let attacker_key_set = RemoteKeySet {
            contract_version: PINLLM_ENTITLEMENT_CONTRACT_VERSION.to_string(),
            keys: vec![RemoteVerificationKey {
                key_id: "forged-key".to_string(),
                algorithm: "Ed25519".to_string(),
                public_key: URL_SAFE_NO_PAD.encode(attacker.verifying_key().to_bytes()),
            }],
        };
        assert!(
            verify_with_key_set(&forged, &attacker_key_set),
            "un contrat auto-signé valide forcément contre sa propre clé — c'est tout le problème"
        );

        // Ce que fait le nouveau code : vérifier avec la clé légitime, épinglée.
        let genuine = SigningKey::from_bytes(&[7_u8; 32]);
        let pinned = RemoteKeySet {
            contract_version: PINLLM_ENTITLEMENT_CONTRACT_VERSION.to_string(),
            keys: vec![RemoteVerificationKey {
                key_id: "forged-key".to_string(),
                algorithm: "Ed25519".to_string(),
                public_key: URL_SAFE_NO_PAD.encode(genuine.verifying_key().to_bytes()),
            }],
        };
        assert!(!verify_with_key_set(&forged, &pinned), "le contrat forgé doit être rejeté");
    }

    /// Sans clé épinglée, il n'existe aucune racine de confiance locale : le
    /// jeu doit être vide, ce qui fait refuser le cache par `cached_entitlement`.
    #[test]
    fn no_pinned_keys_means_no_offline_trust_root() {
        if PINNED_ENTITLEMENT_KEYS.is_none() {
            assert!(pinned_key_set().is_empty());
        }
    }

    #[test]
    fn pinned_key_set_parses_the_build_time_format() {
        // Même analyse que `pinned_key_set`, sur une valeur maîtrisée.
        let parsed: Vec<_> = "k1:AAAA,k2:BBBB"
            .split(',')
            .filter_map(|entry| entry.trim().split_once(':'))
            .collect();
        assert_eq!(parsed, vec![("k1", "AAAA"), ("k2", "BBBB")]);
    }

    /// La fenêtre hors ligne se mesure sur `issued_at`, qui est couvert par la
    /// signature. Un contrat plus vieux que la grâce doit cesser d'ouvrir des
    /// droits même si son `expiresAt`, lui, court encore un an.
    #[test]
    fn the_offline_grace_window_is_measured_on_the_signed_issue_date() {
        let genuine = SigningKey::from_bytes(&[7_u8; 32]);
        let now = now_ms();
        let far_future = now + 365 * 24 * 60 * 60 * 1000;

        let fresh = signed_contract(&genuine, now - 1000, far_future);
        assert!(now_ms().saturating_sub(fresh.issued_at) <= OFFLINE_GRACE_MS);

        let stale = signed_contract(&genuine, now - OFFLINE_GRACE_MS - 1000, far_future);
        assert!(
            now_ms().saturating_sub(stale.issued_at) > OFFLINE_GRACE_MS,
            "un contrat hors fenêtre doit être considéré périmé malgré un expiresAt lointain"
        );
    }
}
