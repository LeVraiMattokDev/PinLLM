use serde::Serialize;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};

use crate::error::AppResult;
use crate::llm::providers;
use crate::llm::{self, ChatMessage, ChatResponse, ToolSpec};
use crate::provider_overrides;
use crate::state::AppState;
use crate::usage;

use super::require_license;
use tokio_util::sync::CancellationToken;

/// Unique commande exposée pour parler à un LLM : le frontend orchestre la
/// boucle agentique (envoyer, lire les tool_calls, exécuter les tools après
/// confirmation, renvoyer les résultats), mais ne fait jamais l'appel HTTP
/// lui-même et ne voit jamais la clé API — tout ça reste côté Rust.
///
/// C'est le seul point de contrôle de la licence (voir `require_license`) :
/// rien de ce que fait l'agent ne dépend d'un autre point d'entrée.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn chat_completion(
    app: AppHandle,
    state: State<'_, AppState>,
    provider: String,
    model: String,
    messages: Vec<ChatMessage>,
    tools: Vec<ToolSpec>,
    temperature: Option<f32>,
    request_id: String,
) -> AppResult<ChatResponse> {
    require_license(&state)?;

    let def = providers::find(&provider)?;
    let overrides = provider_overrides::load(&app)?;
    let base_url = super::providers::resolve_base_url(def, &overrides)?;

    let cancellation = CancellationToken::new();
    state
        .chat_cancellations
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(request_id.clone(), cancellation.clone());
    let result = tokio::select! {
        response = llm::dispatch(&state.http_client, &provider, &base_url, &model, &messages, &tools, temperature) => response,
        _ = cancellation.cancelled() => Err(crate::error::AppError::Cancelled),
    };
    state.chat_cancellations.lock().unwrap_or_else(|e| e.into_inner()).remove(&request_id);
    let response = result?;
    // L'échec d'écriture des stats ne doit jamais faire échouer la réponse au LLM.
    let _ = usage::record_model_usage(&app, &state.usage_lock, &provider, &model, response.usage.as_ref());
    Ok(response)
}

#[tauri::command]
pub fn cancel_chat_completion(state: State<'_, AppState>, request_id: String) {
    if let Some(token) = state.chat_cancellations.lock().unwrap_or_else(|e| e.into_inner()).get(&request_id) {
        token.cancel();
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ChatDelta {
    request_id: String,
    delta: String,
}

#[tauri::command]
pub async fn chat_completion_stream(
    app: AppHandle,
    state: State<'_, AppState>,
    provider: String,
    model: String,
    messages: Vec<ChatMessage>,
    temperature: Option<f32>,
    request_id: String,
) -> AppResult<ChatResponse> {
    require_license(&state)?;
    let def = providers::find(&provider)?;
    let overrides = provider_overrides::load(&app)?;
    let base_url = super::providers::resolve_base_url(def, &overrides)?;
    let cancellation = CancellationToken::new();
    state
        .chat_cancellations
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .insert(request_id.clone(), cancellation.clone());
    let event_app = app.clone();
    let event_request_id = request_id.clone();
    let on_delta: crate::llm::StreamCallback = Arc::new(move |delta| {
        let _ = event_app.emit("chat-delta", ChatDelta { request_id: event_request_id.clone(), delta });
    });
    let result = tokio::select! {
        response = llm::dispatch_stream(&state.http_client, &provider, &base_url, &model, &messages, temperature, on_delta) => response,
        _ = cancellation.cancelled() => Err(crate::error::AppError::Cancelled),
    };
    state.chat_cancellations.lock().unwrap_or_else(|error| error.into_inner()).remove(&request_id);
    let response = result?;
    let _ = usage::record_model_usage(&app, &state.usage_lock, &provider, &model, response.usage.as_ref());
    Ok(response)
}
