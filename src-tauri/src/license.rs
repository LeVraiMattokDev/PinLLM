//! Intégration avec le service de licences LicenseGate (licensegate.io) —
//! voir README, section Licence. PinLLM appelle l'API de vérification
//! HTTPS de LicenseGate depuis le backend Rust, jamais depuis le frontend
//! — même principe que les appels aux fournisseurs LLM, voir `llm/`.
//!
//! Endpoint : `GET {LICENSEGATE_BASE_URL}/license/{user_id}/{clé}/verify?challenge=<ms>`.
//! Réponse : `{ "valid": bool, "result": "VALID"|"NOT_FOUND"|"NOT_ACTIVE"|
//! "EXPIRED"|"LICENSE_SCOPE_FAILED"|"IP_LIMIT_EXCEEDED"|"RATE_LIMIT_EXCEEDED",
//! "signedChallenge": "<base64>" }`. `signedChallenge` est la signature
//! (RSA PKCS#1 v1.5 / SHA-256) du `challenge` envoyé, par la clé privée de
//! LicenseGate — on la vérifie avec `LICENSEGATE_PUBLIC_KEY_PEM` avant de
//! faire confiance à `valid: true` : un `valid: true` dont la signature ne
//! vérifie pas (ou est absente) est traité comme non fiable, jamais comme
//! valide "par optimisme" — protection anti-rejeu/anti-falsification en
//! plus de HTTPS, documentée par le SDK non officiel `licensegate-rs`
//! (reproduite ici en Rust pur avec le crate `rsa` plutôt que d'ajouter une
//! dépendance à `openssl`, plus lourde à faire builder sous Windows).

use std::time::Duration;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use rsa::pkcs8::DecodePublicKey;
use rsa::{Pkcs1v15Sign, RsaPublicKey};
use sha2::{Digest, Sha256};

use crate::error::{AppError, AppResult};

/// Identifiant de compte LicenseGate — pas un secret, il apparaît en clair
/// dans l'URL publique de vérification. Fixe pour cette build de l'appli.
const LICENSEGATE_USER_ID: &str = "a2636";

const LICENSEGATE_BASE_URL: &str = "https://api.licensegate.io";

/// Clé publique du compte LicenseGate, utilisée UNIQUEMENT pour vérifier la
/// signature du "challenge" renvoyé par leur API — jamais pour signer quoi
/// que ce soit localement (aucune clé privée n'existe dans cette appli).
const LICENSEGATE_PUBLIC_KEY_PEM: &str = "-----BEGIN PUBLIC KEY-----
MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAtF9cSkIB6QR7Su+D8ded
xrFiRODS3Jst7QWqXZ/zu/9Lsi0Aw4sdJyQ3r2FLNVrL1e/9lo9j5VpOeOR1d1OT
9lZohbuUUjTicU1yKOcSWXH2C/1EcgdsEedQe2ar8EQyUV9LCBL7KTvUdtkMxjs5
Xzirg/NtMeBVYs3/bPLbVd+lsi7kW1e/SnmzqbPXrHS4gX2kawLbV28aKY7ESIjF
yxD9ZQuoAXQz9NJONptT1Er0xGJUYrGvfdTsApA34DTQ7L0UEz/1LD3kJprETear
Tm13CQGvSoEok1+Ft4JfVHuYsOSBqsl6ucg/Fdu79uOAHUrvqHG/fDTOHHpjIlNz
0wIDAQAB
-----END PUBLIC KEY-----
";

const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LicenseCheckResult {
    Valid,
    NotFound,
    NotActive,
    Expired,
    ScopeFailed,
    IpLimitExceeded,
    RateLimitExceeded,
    /// `valid: true` renvoyé par le serveur, mais la signature du challenge
    /// ne vérifie pas (ou est absente) — réponse non fiable.
    Unauthenticated,
    Other,
}

impl LicenseCheckResult {
    pub fn reason(self) -> Option<&'static str> {
        match self {
            LicenseCheckResult::Valid => None,
            LicenseCheckResult::NotFound => Some("Clé de licence introuvable"),
            LicenseCheckResult::NotActive => Some("Licence inactive"),
            LicenseCheckResult::Expired => Some("Licence expirée"),
            LicenseCheckResult::ScopeFailed => Some("Portée de licence non autorisée"),
            LicenseCheckResult::IpLimitExceeded => Some("Nombre d'activations dépassé"),
            LicenseCheckResult::RateLimitExceeded => Some("Trop de tentatives — réessaie plus tard"),
            LicenseCheckResult::Unauthenticated => Some("Réponse du serveur de licence non authentifiée"),
            LicenseCheckResult::Other => Some("Erreur du serveur de licence"),
        }
    }
}

/// Encodage RFC 3986 minimal (caractères "unreserved" = ALPHA/DIGIT/`-._~`
/// laissés tels quels, tout le reste en `%XX`) — suffisant pour un segment de
/// chemin d'URL, pas de dépendance ajoutée pour un besoin aussi ciblé.
fn percent_encode_path_segment(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn public_key() -> AppResult<RsaPublicKey> {
    RsaPublicKey::from_public_key_pem(LICENSEGATE_PUBLIC_KEY_PEM)
        .map_err(|e| AppError::LicenseInvalid(format!("clé publique LicenseGate invalide : {e}")))
}

fn verify_challenge_signature(challenge: &str, signed_base64: &str, pub_key: &RsaPublicKey) -> bool {
    let Ok(sig_bytes) = STANDARD.decode(signed_base64) else { return false };
    let digest = Sha256::digest(challenge.as_bytes());
    pub_key.verify(Pkcs1v15Sign::new::<Sha256>(), &digest, &sig_bytes).is_ok()
}

/// Interroge l'API de vérification de LicenseGate pour `license_key`.
/// Erreur réseau (`AppError::Network`) si le serveur est injoignable —
/// c'est à l'appelant (`commands::license_cmds`) de décider s'il tolère ça
/// (période de grâce hors-ligne) ou non (première activation).
pub async fn verify_online(client: &reqwest::Client, license_key: &str) -> AppResult<LicenseCheckResult> {
    let challenge = (time::OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000).to_string();
    // Sans encodage, une clé contenant '/', '?' ou '#' change silencieusement
    // le chemin de la requête (pas un SSRF — l'hôte ne peut pas changer —
    // mais un échec confus). Encode aussi le segment de chemin lui-même dans
    // les messages d'erreur réseau (`reqwest::Error::Display` inclut l'URL) :
    // plus la clé brute en clair si jamais une erreur réseau remonte jusqu'à l'UI.
    let encoded_key = percent_encode_path_segment(license_key);
    let url = format!(
        "{LICENSEGATE_BASE_URL}/license/{LICENSEGATE_USER_ID}/{encoded_key}/verify?challenge={challenge}"
    );

    let resp = client
        .get(url)
        .timeout(REQUEST_TIMEOUT)
        .send()
        .await
        .map_err(|_| AppError::ProviderResponse("service de licence inaccessible".to_string()))?;
    let (body, _) = crate::llm::read_json_body(resp)
        .await
        .map_err(|_| AppError::ProviderResponse("reponse du service de licence invalide".to_string()))?;

    // `valid` par défaut à `false` si absent/mal formé — on refuse plutôt
    // qu'on ne fait confiance en cas de réponse inattendue du serveur.
    let valid = body.get("valid").and_then(|v| v.as_bool()).unwrap_or(false);
    let result_str = body.get("result").and_then(|r| r.as_str()).unwrap_or("");

    let result = match result_str {
        "VALID" if valid => LicenseCheckResult::Valid,
        "NOT_FOUND" => LicenseCheckResult::NotFound,
        "NOT_ACTIVE" => LicenseCheckResult::NotActive,
        "EXPIRED" => LicenseCheckResult::Expired,
        "LICENSE_SCOPE_FAILED" => LicenseCheckResult::ScopeFailed,
        "IP_LIMIT_EXCEEDED" => LicenseCheckResult::IpLimitExceeded,
        "RATE_LIMIT_EXCEEDED" => LicenseCheckResult::RateLimitExceeded,
        _ => LicenseCheckResult::Other,
    };

    if result != LicenseCheckResult::Valid {
        return Ok(result);
    }

    let pub_key = public_key()?;
    match body.get("signedChallenge").and_then(|s| s.as_str()) {
        Some(signed) if verify_challenge_signature(&challenge, signed, &pub_key) => {
            Ok(LicenseCheckResult::Valid)
        }
        _ => Ok(LicenseCheckResult::Unauthenticated),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rsa::RsaPrivateKey;

    #[test]
    fn percent_encodes_unsafe_path_characters() {
        assert_eq!(percent_encode_path_segment("abc-123_XYZ.~"), "abc-123_XYZ.~");
        assert_eq!(percent_encode_path_segment("a/b?c#d"), "a%2Fb%3Fc%23d");
        assert_eq!(percent_encode_path_segment("a b"), "a%20b");
    }

    #[test]
    fn verifies_a_correctly_signed_challenge() {
        let priv_key = RsaPrivateKey::new(&mut rand::thread_rng(), 2048).expect("clé de test");
        let pub_key = RsaPublicKey::from(&priv_key);
        let challenge = "1234567890";
        let digest = Sha256::digest(challenge.as_bytes());
        let sig = priv_key.sign(Pkcs1v15Sign::new::<Sha256>(), &digest).expect("signature de test");
        let signed_base64 = STANDARD.encode(sig);

        assert!(verify_challenge_signature(challenge, &signed_base64, &pub_key));
    }

    #[test]
    fn rejects_a_signature_for_a_different_challenge() {
        let priv_key = RsaPrivateKey::new(&mut rand::thread_rng(), 2048).expect("clé de test");
        let pub_key = RsaPublicKey::from(&priv_key);
        let digest = Sha256::digest(b"1234567890");
        let sig = priv_key.sign(Pkcs1v15Sign::new::<Sha256>(), &digest).expect("signature de test");
        let signed_base64 = STANDARD.encode(sig);

        assert!(!verify_challenge_signature("9999999999", &signed_base64, &pub_key));
    }

    #[test]
    fn rejects_a_signature_from_a_different_key() {
        let priv_key = RsaPrivateKey::new(&mut rand::thread_rng(), 2048).expect("clé de test 1");
        let other_priv_key = RsaPrivateKey::new(&mut rand::thread_rng(), 2048).expect("clé de test 2");
        let pub_key = RsaPublicKey::from(&priv_key);
        let challenge = "1234567890";
        let digest = Sha256::digest(challenge.as_bytes());
        let sig = other_priv_key.sign(Pkcs1v15Sign::new::<Sha256>(), &digest).expect("signature de test");
        let signed_base64 = STANDARD.encode(sig);

        assert!(!verify_challenge_signature(challenge, &signed_base64, &pub_key));
    }

    #[test]
    fn rejects_a_malformed_base64_signature() {
        let priv_key = RsaPrivateKey::new(&mut rand::thread_rng(), 2048).expect("clé de test");
        let pub_key = RsaPublicKey::from(&priv_key);
        assert!(!verify_challenge_signature("1234567890", "not-valid-base64!!", &pub_key));
    }

    #[test]
    fn the_embedded_public_key_constant_parses() {
        // Ne vérifie pas qu'elle correspond à la vraie clé privée de
        // LicenseGate (impossible sans elle) — juste que le PEM collé est
        // syntaxiquement valide, ce qui serait sinon détecté trop tard.
        public_key().unwrap();
    }
}
