//! Flux OAuth PKCE générique pour les fournisseurs qui en proposent un (voir
//! `llm::providers::OAuthPkceConfig`) — aujourd'hui uniquement OpenRouter,
//! qui renvoie directement une clé API en échange d'une autorisation
//! navigateur (pas de refresh token à gérer : la clé est permanente et se
//! stocke exactement comme une clé saisie à la main, voir `commands::secrets`).
//!
//! Étapes : générer verifier/challenge PKCE -> ouvrir un serveur local
//! éphémère sur 127.0.0.1 -> ouvrir le navigateur système sur l'URL
//! d'autorisation -> attendre la redirection avec le code -> échanger le
//! code contre une clé. Rien ne transite ailleurs que vers l'endpoint du
//! fournisseur et `127.0.0.1` (jamais de tiers).

use std::time::{Duration, Instant};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use rand::RngCore;
use sha2::{Digest, Sha256};

use crate::error::{AppError, AppResult};
use crate::llm::providers::OAuthPkceConfig;

const CALLBACK_TIMEOUT: Duration = Duration::from_secs(300);

fn random_url_safe(byte_len: usize) -> String {
    let mut bytes = vec![0u8; byte_len];
    rand::thread_rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

fn pkce_challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

/// Lance le flux complet ; bloque (sur un thread dédié, pas le thread async
/// principal) jusqu'à autorisation ou expiration du délai. Retourne la clé
/// API obtenue, prête à être stockée par l'appelant.
pub async fn run_pkce_flow(client: &reqwest::Client, config: &OAuthPkceConfig) -> AppResult<String> {
    let verifier = random_url_safe(64);
    let challenge = pkce_challenge(&verifier);

    let server = tiny_http::Server::http("127.0.0.1:0").map_err(|e| {
        AppError::ProviderResponse(format!("impossible d'ouvrir un port local pour l'OAuth : {e}"))
    })?;
    // `server_addr()` d'un `Server::http(...)` est toujours une adresse IP (jamais une
    // socket Unix) : cette destructuration est irréfutable, pas besoin de la gérer en erreur.
    let tiny_http::ListenAddr::IP(addr) = server.server_addr();
    let port = addr.port();
    let redirect_uri = format!("http://127.0.0.1:{port}/callback");

    let mut authorize_url = url::Url::parse(config.authorize_url)
        .map_err(|e| AppError::ProviderResponse(format!("URL d'autorisation invalide : {e}")))?;
    authorize_url
        .query_pairs_mut()
        .append_pair(config.callback_param, &redirect_uri)
        .append_pair("code_challenge", &challenge)
        .append_pair("code_challenge_method", "S256");

    open::that(authorize_url.as_str())
        .map_err(|e| AppError::ProviderResponse(format!("impossible d'ouvrir le navigateur : {e}")))?;

    let code = tauri::async_runtime::spawn_blocking(move || wait_for_callback(server))
        .await
        .map_err(|e| AppError::ProviderResponse(format!("échec du serveur local d'OAuth : {e}")))??;

    exchange_code(client, config, &code, &verifier).await
}

fn wait_for_callback(server: tiny_http::Server) -> AppResult<String> {
    let deadline = Instant::now() + CALLBACK_TIMEOUT;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(AppError::ProviderResponse("délai dépassé en attendant l'autorisation".to_string()));
        }
        let request = match server.recv_timeout(remaining) {
            Ok(Some(r)) => r,
            Ok(None) => continue,
            Err(e) => {
                return Err(AppError::ProviderResponse(format!("erreur du serveur local d'OAuth : {e}")))
            }
        };

        let Some(url) = parse_request_url(request.url()) else {
            // URL illisible (ne devrait pas arriver depuis un vrai
            // navigateur) — bruit, on ignore et on continue d'attendre.
            let _ = request.respond(tiny_http::Response::empty(400));
            continue;
        };

        // Seul `/callback` (l'unique chemin annoncé au fournisseur comme
        // `redirect_uri`) peut porter une vraie réponse OAuth. Tout le
        // reste (favicon, préchargement du navigateur…) est du bruit
        // ignorable, à ne surtout pas confondre avec un refus explicite de
        // l'utilisateur sur l'écran de consentement.
        if url.path() != "/callback" {
            let _ = request.respond(tiny_http::Response::empty(404));
            continue;
        }

        let code = extract_query_param(&url, "code");
        let (status, body) = if code.is_some() {
            (200, "<html><body>Connexion réussie — tu peux fermer cet onglet.</body></html>")
        } else {
            (400, "<html><body>Autorisation refusée ou incomplète — tu peux fermer cet onglet.</body></html>")
        };
        let header = tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..])
            .expect("en-tête statique valide");
        let response = tiny_http::Response::from_string(body).with_status_code(status).with_header(header);
        let _ = request.respond(response);

        if let Some(code) = code {
            return Ok(code);
        }

        // Une requête sur /callback sans `code` est une vraie réponse du
        // fournisseur (pas du bruit, déjà filtré ci-dessus) — le plus
        // souvent un refus explicite de l'utilisateur. On retourne tout de
        // suite une erreur précise plutôt que de reboucler jusqu'au timeout
        // de 5 minutes pour ce qui n'était pas une absence de réponse.
        let reason =
            match (extract_query_param(&url, "error"), extract_query_param(&url, "error_description")) {
                (Some(e), Some(d)) => format!("autorisation refusée par le fournisseur : {e} — {d}"),
                (Some(e), None) => format!("autorisation refusée par le fournisseur : {e}"),
                (None, _) => "autorisation refusée ou réponse incomplète du fournisseur".to_string(),
            };
        return Err(AppError::ProviderResponse(reason));
    }
}

fn parse_request_url(path_and_query: &str) -> Option<url::Url> {
    let base = url::Url::parse("http://127.0.0.1").ok()?;
    base.join(path_and_query).ok()
}

fn extract_query_param(url: &url::Url, key: &str) -> Option<String> {
    url.query_pairs().find(|(k, _)| k == key).map(|(_, v)| v.to_string())
}

async fn exchange_code(
    client: &reqwest::Client,
    config: &OAuthPkceConfig,
    code: &str,
    verifier: &str,
) -> AppResult<String> {
    let body = serde_json::json!({
        "code": code,
        "code_verifier": verifier,
        "code_challenge_method": "S256",
    });
    let resp = client.post(config.token_url).json(&body).send().await?;

    let status = resp.status();
    let (payload, raw_text) = crate::llm::read_json_body(resp).await?;
    if !status.is_success() {
        let msg = payload["error"]
            .as_str()
            .or_else(|| payload["message"].as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| crate::llm::truncate_body_for_error(&raw_text));
        return Err(AppError::ProviderResponse(format!("{status} : {msg}")));
    }

    payload[config.response_key_field]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| AppError::ProviderResponse("réponse OAuth sans clé API".to_string()))
}
