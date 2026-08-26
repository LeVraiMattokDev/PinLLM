pub mod anthropic;
pub mod claude_cli;
pub mod gemini;
pub mod openai_compatible;
pub mod providers;
pub mod types;

use std::path::Path;

use crate::commands::secrets::get_api_key_optional;
use crate::error::{AppError, AppResult};
use providers::{find, ProviderKind};

pub use types::{ChatMessage, ChatResponse, ModelInfo, ToolSpec};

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
pub(crate) async fn read_json_body(resp: reqwest::Response) -> AppResult<(serde_json::Value, String)> {
    let text = resp.text().await?;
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
///
/// `workspace_root`/`session_id` ne servent qu'à `ProviderKind::ClaudeCli`
/// (dossier borné pour ses propres outils, continuité de session CLI) —
/// ignorés par tous les autres "kind", qui restent des appels HTTP sans état.
#[allow(clippy::too_many_arguments)]
pub async fn dispatch(
    client: &reqwest::Client,
    provider: &str,
    base_url: &str,
    model: &str,
    messages: &[ChatMessage],
    tools: &[ToolSpec],
    temperature: Option<f32>,
    workspace_root: Option<&Path>,
    session_id: Option<&str>,
) -> AppResult<ChatResponse> {
    let def = find(provider)?;

    if def.kind == ProviderKind::ClaudeCli {
        return claude_cli::chat_completion(
            base_url,
            workspace_root,
            model,
            messages,
            !tools.is_empty(),
            session_id,
        )
        .await;
    }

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
        ProviderKind::ClaudeCli => unreachable!("géré plus haut, avant la lecture de la clé API"),
    }
}

pub async fn list_models(
    client: &reqwest::Client,
    provider: &str,
    base_url: &str,
) -> AppResult<Vec<ModelInfo>> {
    let def = find(provider)?;

    if def.kind == ProviderKind::ClaudeCli {
        // Aucune API de listage côté CLI (vérifié avant implémentation) —
        // liste d'alias figée, voir `claude_cli::models`.
        return Ok(claude_cli::models());
    }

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
        ProviderKind::ClaudeCli => unreachable!("géré plus haut, avant la lecture de la clé API"),
    }
}
