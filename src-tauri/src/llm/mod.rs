pub mod anthropic;
pub mod gemini;
pub mod openai_compatible;
pub mod providers;
pub mod types;

use crate::commands::secrets::get_api_key_optional;
use crate::error::{AppError, AppResult};
use providers::{find, ProviderKind};

pub use types::{ChatMessage, ChatResponse, ModelInfo, ToolSpec};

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
    let api_key = get_api_key_optional(provider)?;
    if def.api_key_required && api_key.is_none() {
        return Err(AppError::MissingApiKey(provider.to_string()));
    }

    match def.kind {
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

pub async fn list_models(
    client: &reqwest::Client,
    provider: &str,
    base_url: &str,
) -> AppResult<Vec<ModelInfo>> {
    let def = find(provider)?;
    let api_key = get_api_key_optional(provider)?;
    if def.api_key_required && api_key.is_none() {
        return Err(AppError::MissingApiKey(provider.to_string()));
    }

    match def.kind {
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
