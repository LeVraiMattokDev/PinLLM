pub mod anthropic;
pub mod codex_app_server;
pub mod gemini;
pub mod openai_compatible;
pub mod providers;
pub mod types;

use crate::commands::secrets::get_api_key_optional;
use crate::error::{AppError, AppResult};
use providers::{find, ProviderKind};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

pub use types::{ChatMessage, ChatResponse, ModelInfo, ToolSpec};
pub type StreamCallback = Arc<dyn Fn(String) + Send + Sync>;
pub(crate) const MAX_PROVIDER_RESPONSE_BYTES: usize = 16 * 1024 * 1024;
static SYNTHETIC_TOOL_CALL_SEQUENCE: AtomicU64 = AtomicU64::new(1);

pub(crate) fn synthetic_tool_call_id(index: usize) -> String {
    let sequence = SYNTHETIC_TOOL_CALL_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    format!("call_synthetic_{sequence}_{index}")
}

#[derive(Default)]
pub(crate) struct SseBuffer {
    pending_utf8: Vec<u8>,
    text: String,
}

impl SseBuffer {
    fn decode_available(&mut self, finishing: bool) -> AppResult<()> {
        match std::str::from_utf8(&self.pending_utf8) {
            Ok(value) => {
                self.text.push_str(value);
                self.pending_utf8.clear();
                Ok(())
            }
            Err(error) if error.error_len().is_none() => {
                let valid = error.valid_up_to();
                if valid > 0 {
                    let prefix = std::str::from_utf8(&self.pending_utf8[..valid])
                        .expect("prefixe UTF-8 validé")
                        .to_string();
                    self.text.push_str(&prefix);
                    self.pending_utf8.drain(..valid);
                }
                if finishing {
                    return Err(AppError::ProviderResponse(
                        "flux provider termine au milieu d'un caractere UTF-8".to_string(),
                    ));
                }
                Ok(())
            }
            Err(_) => Err(AppError::ProviderResponse(
                "flux provider contient un encodage UTF-8 invalide".to_string(),
            )),
        }
    }

    fn drain_events(&mut self, include_tail: bool) -> Vec<String> {
        let mut events = Vec::new();
        loop {
            let lf = self.text.find("\n\n").map(|index| (index, 2));
            let crlf = self.text.find("\r\n\r\n").map(|index| (index, 4));
            let boundary = match (lf, crlf) {
                (Some(left), Some(right)) => Some(if left.0 <= right.0 { left } else { right }),
                (Some(value), None) | (None, Some(value)) => Some(value),
                (None, None) => None,
            };
            let Some((index, separator_len)) = boundary else { break };
            events.push(self.text[..index].to_string());
            self.text.drain(..index + separator_len);
        }
        if include_tail && !self.text.trim().is_empty() {
            events.push(std::mem::take(&mut self.text));
        }
        events
    }

    pub(crate) fn push(&mut self, chunk: &[u8]) -> AppResult<Vec<String>> {
        self.pending_utf8.extend_from_slice(chunk);
        self.decode_available(false)?;
        Ok(self.drain_events(false))
    }

    pub(crate) fn finish(&mut self) -> AppResult<Vec<String>> {
        self.decode_available(true)?;
        Ok(self.drain_events(true))
    }
}

/// Lit le corps de la réponse en texte d'abord, puis tente de le parser en
/// JSON — plutôt que `resp.json()` directement, qui ferait échouer tout
/// l'appel avec une `reqwest::Error` de décodage, elle-même convertie en
/// `AppError::Network` et donc étiquetée "erreur réseau", si le corps n'est
/// pas du JSON valide (page d'erreur HTML d'un proxy, corps vide sur
/// certains chemins d'erreur…) — même quand la requête HTTP a réussi et
/// que le vrai problème est ailleurs. `Value::Null` en cas d'échec de
/// parsing : les appelants retombent alors sur leur gestion existante de
/// "champ manquant" plutôt que sur un nouveau cas à traiter. Le texte brut
/// est renvoyé en plus, pour un message d'erreur utile quand le JSON
/// attendu (`error.message`) est absent.
pub(crate) async fn read_json_body(mut resp: reqwest::Response) -> AppResult<(serde_json::Value, String)> {
    let mut body = Vec::new();
    while let Some(chunk) = resp.chunk().await? {
        if body.len().saturating_add(chunk.len()) > MAX_PROVIDER_RESPONSE_BYTES {
            return Err(AppError::ProviderResponse("reponse provider trop volumineuse".to_string()));
        }
        body.extend_from_slice(&chunk);
    }
    let text = String::from_utf8_lossy(&body).to_string();
    let value = serde_json::from_str(&text).unwrap_or(serde_json::Value::Null);
    Ok((value, text))
}

/// Tronque un corps de réponse brut pour un message d'erreur — jamais une
/// page HTML entière affichée à l'utilisateur.
pub(crate) fn truncate_body_for_error(text: &str) -> String {
    const MAX_CHARS: usize = 300;
    let trimmed = text.trim();
    if trimmed.chars().count() > MAX_CHARS {
        format!("{}…", trimmed.chars().take(MAX_CHARS).collect::<String>())
    } else {
        trimmed.to_string()
    }
}

/// Point d'entrée unique pour appeler un provider LLM. `base_url` est déjà
/// résolu par l'appelant (défaut du registre ou surcharge utilisateur, voir
/// `provider_overrides`) — ce module ne connaît que "comment parler à un
/// provider", pas "où vit sa config", pour garder les responsabilités
/// séparées. Récupère la clé dans le trousseau OS puis délègue au client du
/// bon "kind" — c'est le seul endroit qui relie provider ↔ clé.
pub async fn dispatch(
    client: &reqwest::Client,
    provider: &str,
    base_url: &str,
    model: &str,
    messages: &[ChatMessage],
    tools: &[ToolSpec],
    temperature: Option<f32>,
) -> AppResult<ChatResponse> {
    let def = find(provider)?;

    // Le fournisseur "Personnalisé" a une URL de base vide par défaut
    // (jamais renseignée tant que l'utilisateur ne l'a pas configurée) — la
    // laisser passer produirait une URL relative ("/chat/completions") que
    // reqwest rejette avec une erreur de bas niveau opaque ("relative URL
    // without a base"), affichée telle quelle et mal étiquetée "erreur
    // réseau". On la rejette ici avec un message actionnable à la place.
    if base_url.trim().is_empty() {
        return Err(AppError::Validation(format!(
            "aucune URL configurée pour le fournisseur '{}' — renseigne-la dans Paramètres > Fournisseurs",
            def.name
        )));
    }

    let api_key = get_api_key_optional(provider)?;
    if def.api_key_required && api_key.is_none() {
        return Err(AppError::MissingApiKey(provider.to_string()));
    }

    match def.kind {
        ProviderKind::Codex => {
            if !tools.is_empty() {
                return Err(AppError::Validation(
                    "L'abonnement Codex local est disponible dans Chat et Comparer. Le mode Work exige encore un fournisseur API afin de conserver les outils, le journal et les confirmations PinLLM."
                        .to_string(),
                ));
            }
            codex_app_server::chat_completion(model, messages, None).await
        }
        ProviderKind::OpenAiCompatible => {
            openai_compatible::chat_completion(
                client,
                base_url,
                api_key.as_deref(),
                model,
                messages,
                tools,
                temperature,
            )
            .await
        }
        ProviderKind::Anthropic => {
            let key = api_key.ok_or_else(|| AppError::MissingApiKey(provider.to_string()))?;
            anthropic::chat_completion(client, base_url, &key, model, messages, tools, temperature).await
        }
        ProviderKind::Gemini => {
            let key = api_key.ok_or_else(|| AppError::MissingApiKey(provider.to_string()))?;
            gemini::chat_completion(client, base_url, &key, model, messages, tools, temperature).await
        }
    }
}

pub async fn dispatch_stream(
    client: &reqwest::Client,
    provider: &str,
    base_url: &str,
    model: &str,
    messages: &[ChatMessage],
    temperature: Option<f32>,
    on_delta: StreamCallback,
) -> AppResult<ChatResponse> {
    let def = find(provider)?;
    if base_url.trim().is_empty() {
        return Err(AppError::Validation(format!(
            "aucune URL configurée pour le fournisseur '{}'",
            def.name
        )));
    }
    let api_key = get_api_key_optional(provider)?;
    if def.api_key_required && api_key.is_none() {
        return Err(AppError::MissingApiKey(provider.to_string()));
    }
    match def.kind {
        ProviderKind::Codex => codex_app_server::chat_completion(model, messages, Some(on_delta)).await,
        ProviderKind::OpenAiCompatible => {
            openai_compatible::chat_completion_stream(
                client,
                base_url,
                api_key.as_deref(),
                model,
                messages,
                temperature,
                on_delta,
            )
            .await
        }
        ProviderKind::Anthropic => {
            let key = api_key.ok_or_else(|| AppError::MissingApiKey(provider.to_string()))?;
            anthropic::chat_completion_stream(client, base_url, &key, model, messages, temperature, on_delta)
                .await
        }
        ProviderKind::Gemini => {
            let key = api_key.ok_or_else(|| AppError::MissingApiKey(provider.to_string()))?;
            gemini::chat_completion_stream(client, base_url, &key, model, messages, temperature, on_delta)
                .await
        }
    }
}

pub async fn list_models(
    client: &reqwest::Client,
    provider: &str,
    base_url: &str,
) -> AppResult<Vec<ModelInfo>> {
    let def = find(provider)?;

    if base_url.trim().is_empty() {
        return Err(AppError::Validation(format!(
            "aucune URL configurée pour le fournisseur '{}' — renseigne-la dans Paramètres > Fournisseurs",
            def.name
        )));
    }

    let api_key = get_api_key_optional(provider)?;
    if def.api_key_required && api_key.is_none() {
        return Err(AppError::MissingApiKey(provider.to_string()));
    }

    match def.kind {
        ProviderKind::Codex => codex_app_server::list_models().await,
        ProviderKind::OpenAiCompatible => {
            openai_compatible::list_models(client, base_url, api_key.as_deref()).await
        }
        ProviderKind::Anthropic => {
            let key = api_key.ok_or_else(|| AppError::MissingApiKey(provider.to_string()))?;
            anthropic::list_models(client, base_url, &key).await
        }
        ProviderKind::Gemini => {
            let key = api_key.ok_or_else(|| AppError::MissingApiKey(provider.to_string()))?;
            gemini::list_models(client, base_url, &key).await
        }
    }
}

#[cfg(test)]
mod sse_tests {
    use super::SseBuffer;

    #[test]
    fn accepts_lf_crlf_fragmented_utf8_and_a_final_event_without_separator() {
        let mut buffer = SseBuffer::default();
        let message = "data: {\"text\":\"café\"}\r\n\r\ndata: tail".as_bytes();
        let split = message.iter().position(|byte| *byte == 0xc3).unwrap() + 1;
        assert!(buffer.push(&message[..split]).unwrap().is_empty());
        let first = buffer.push(&message[split..]).unwrap();
        assert_eq!(first, vec!["data: {\"text\":\"café\"}"]);
        assert_eq!(buffer.finish().unwrap(), vec!["data: tail"]);
    }

    #[test]
    fn accepts_standard_lf_event_boundaries() {
        let mut buffer = SseBuffer::default();
        assert_eq!(buffer.push(b"data: one\n\ndata: two\n\n").unwrap(), vec!["data: one", "data: two"]);
        assert!(buffer.finish().unwrap().is_empty());
    }
}
