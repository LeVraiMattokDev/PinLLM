use tauri::{AppHandle, State};

use crate::error::AppResult;
use crate::llm::providers;
use crate::llm::{self, ChatMessage, ChatResponse, ToolSpec};
use crate::provider_overrides;
use crate::state::AppState;
use crate::usage;

use super::require_license;

/// Unique commande exposée pour parler à un LLM : le frontend orchestre la
/// boucle agentique (envoyer, lire les tool_calls, exécuter les tools après
/// confirmation, renvoyer les résultats), mais ne fait jamais l'appel HTTP
/// lui-même et ne voit jamais la clé API — tout ça reste côté Rust.
///
/// C'est le seul point de contrôle de la licence (voir `require_license`) :
/// rien de ce que fait l'agent ne dépend d'un autre point d'entrée.
#[tauri::command]
pub async fn chat_completion(
    app: AppHandle,
    state: State<'_, AppState>,
    provider: String,
    model: String,
    messages: Vec<ChatMessage>,
    tools: Vec<ToolSpec>,
    temperature: Option<f32>,
) -> AppResult<ChatResponse> {
    require_license(&state)?;

    let def = providers::find(&provider)?;
    let overrides = provider_overrides::load(&app)?;
    let base_url = overrides
        .get(def.id)
        .and_then(|o| o.base_url.clone())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| def.default_base_url.to_string());

    let response =
        llm::dispatch(&state.http_client, &provider, &base_url, &model, &messages, &tools, temperature)
            .await?;
    // L'échec d'écriture des stats ne doit jamais faire échouer la réponse au LLM.
    let _ = usage::record_model_usage(&app, &state.usage_lock, &provider, &model, response.usage.as_ref());
    Ok(response)
}
