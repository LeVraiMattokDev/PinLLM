//! Client Anthropic (Messages API). `base_url` vient toujours du registre
//! (`llm::providers`), jamais du frontend ou d'un plugin — voir le README,
//! section sécurité, sur pourquoi les endpoints ne sont pas paramétrables.

use base64::Engine;
use serde_json::json;

use crate::error::{AppError, AppResult};

use super::types::{ChatMessage, ChatResponse, Role, ToolCall, ToolSpec, Usage};
use super::{read_json_body, truncate_body_for_error, ModelInfo, StreamCallback};

const ANTHROPIC_VERSION: &str = "2023-06-01";
// `max_tokens` est obligatoire côté API Messages (contrairement à OpenAI/
// Gemini, qui ont un défaut raisonnable si le champ est omis) — 4096 coupait
// silencieusement une réponse en cours de phrase sur une tâche un peu
// longue, bien en dessous de ce que la gamme Claude actuelle supporte. Reste
// une valeur fixe plutôt qu'un réglage par modèle (aucune autre partie du
// code ne connaît les capacités précises d'un modèle donné) : `stop_reason:
// "length"` est de toute façon maintenant surfacé côté frontend
// (agentLoop.ts) si jamais cette limite est atteinte.
const DEFAULT_MAX_TOKENS: u32 = 8192;

/// Anthropic sépare le system prompt des messages, et représente les tool
/// calls/résultats comme des content blocks plutôt que des champs dédiés.
/// On reconstruit ce format à chaque appel à partir de l'historique générique.
fn build_system_and_messages(messages: &[ChatMessage]) -> (Option<String>, Vec<serde_json::Value>) {
    let mut system_parts = Vec::new();
    let mut out = Vec::new();

    // `isError` (voir ChatMessage) marque un message d'erreur affiché dans
    // l'UI (CopyableError.tsx), jamais une vraie réponse du modèle — le
    // renvoyer au tour suivant le ferait passer pour ce qu'il n'est pas.
    for m in messages.iter().filter(|m| m.is_error != Some(true)) {
        match m.role {
            Role::System => {
                if let Some(c) = &m.content {
                    system_parts.push(c.clone());
                }
            }
            Role::User => {
                let mut blocks =
                    vec![json!({ "type": "text", "text": m.content.clone().unwrap_or_default() })];
                for attachment in &m.attachments {
                    if attachment.mime_type.starts_with("image/") {
                        blocks.push(json!({
                            "type": "image",
                            "source": { "type": "base64", "media_type": attachment.mime_type, "data": attachment.data }
                        }));
                    } else if attachment.mime_type == "application/pdf" {
                        blocks.push(json!({
                            "type": "document",
                            "source": { "type": "base64", "media_type": "application/pdf", "data": attachment.data },
                            "title": attachment.name
                        }));
                    } else if let Ok(bytes) =
                        base64::engine::general_purpose::STANDARD.decode(&attachment.data)
                    {
                        if let Ok(text) = String::from_utf8(bytes) {
                            blocks.push(json!({ "type": "text", "text": format!("Fichier {}:\n{}", attachment.name, text) }));
                        }
                    }
                }
                out.push(json!({
                    "role": "user",
                    "content": blocks
                }));
            }
            Role::Assistant => {
                let mut blocks = Vec::new();
                if let Some(c) = &m.content {
                    if !c.is_empty() {
                        blocks.push(json!({ "type": "text", "text": c }));
                    }
                }
                for tc in &m.tool_calls {
                    blocks.push(json!({
                        "type": "tool_use",
                        "id": tc.id,
                        "name": tc.name,
                        "input": tc.arguments,
                    }));
                }
                out.push(json!({ "role": "assistant", "content": blocks }));
            }
            Role::Tool => {
                out.push(json!({
                    "role": "user",
                    "content": [{
                        "type": "tool_result",
                        "tool_use_id": m.tool_call_id.clone().unwrap_or_default(),
                        "content": m.content.clone().unwrap_or_default(),
                    }]
                }));
            }
        }
    }

    let system = if system_parts.is_empty() { None } else { Some(system_parts.join("\n\n")) };
    (system, out)
}

fn build_tools(tools: &[ToolSpec]) -> Option<serde_json::Value> {
    if tools.is_empty() {
        return None;
    }
    Some(json!(tools
        .iter()
        .map(|t| json!({
            "name": t.name,
            "description": t.description,
            "input_schema": t.parameters,
        }))
        .collect::<Vec<_>>()))
}

pub async fn chat_completion(
    client: &reqwest::Client,
    base_url: &str,
    api_key: &str,
    model: &str,
    messages: &[ChatMessage],
    tools: &[ToolSpec],
    temperature: Option<f32>,
) -> AppResult<ChatResponse> {
    let (system, msgs) = build_system_and_messages(messages);

    let mut body = json!({
        "model": model,
        "max_tokens": DEFAULT_MAX_TOKENS,
        "messages": msgs,
    });
    if let Some(system) = system {
        body["system"] = json!(system);
    }
    if let Some(tools_json) = build_tools(tools) {
        body["tools"] = tools_json;
    }
    // L'API Messages n'accepte que 0.0–1.0 (contrairement à OpenAI/Gemini,
    // souvent 0–2) — pas de clamp ici, le fournisseur renvoie une erreur
    // explicite (surfacée via AppError::ProviderResponse) plutôt que de
    // corriger silencieusement une valeur hors-plage saisie par l'utilisateur.
    if let Some(t) = temperature {
        body["temperature"] = json!(t);
    }

    let url = format!("{}/v1/messages", base_url.trim_end_matches('/'));
    let resp = client
        .post(url)
        .header("x-api-key", api_key)
        .header("anthropic-version", ANTHROPIC_VERSION)
        .json(&body)
        .send()
        .await?;

    let status = resp.status();
    let (payload, raw_text) = read_json_body(resp).await?;

    if !status.is_success() {
        let msg = payload["error"]["message"]
            .as_str()
            .map(|s| s.to_string())
            .unwrap_or_else(|| truncate_body_for_error(&raw_text));
        return Err(AppError::ProviderResponse(format!("Anthropic ({}): {}", status, msg)));
    }

    let mut content = String::new();
    let mut reasoning = String::new();
    let mut tool_calls = Vec::new();
    if let Some(blocks) = payload["content"].as_array() {
        for block in blocks {
            match block["type"].as_str() {
                Some("text") => {
                    if let Some(t) = block["text"].as_str() {
                        content.push_str(t);
                    }
                }
                // "Extended thinking" (Claude 3.7+/4+) : bloc distinct du texte
                // final, jamais mélangé à `content` — voir le même principe
                // pour `part.thought` côté Gemini. Le champ `signature` qui
                // accompagne ce bloc n'est utile que pour renvoyer le bloc de
                // pensée tel quel au tour suivant ; comme `content` (jamais
                // `reasoning`) est ce qui repart dans l'historique (voir
                // agentLoop.ts), il n'y a rien à conserver ici.
                Some("thinking") => {
                    if let Some(t) = block["thinking"].as_str() {
                        reasoning.push_str(t);
                    }
                }
                Some("tool_use") => {
                    tool_calls.push(ToolCall {
                        id: block["id"].as_str().unwrap_or_default().to_string(),
                        name: block["name"].as_str().unwrap_or_default().to_string(),
                        arguments: block["input"].clone(),
                        thought_signature: None,
                    });
                }
                _ => {}
            }
        }
    }

    let stop_reason = match payload["stop_reason"].as_str().unwrap_or("end_turn") {
        "tool_use" => "tool_calls",
        "end_turn" | "stop_sequence" => "stop",
        "max_tokens" => "length",
        _ => "other",
    }
    .to_string();

    let usage = payload.get("usage").map(|u| Usage {
        input_tokens: u["input_tokens"].as_u64().unwrap_or(0) as u32,
        output_tokens: u["output_tokens"].as_u64().unwrap_or(0) as u32,
    });

    Ok(ChatResponse {
        content: if content.is_empty() { None } else { Some(content) },
        tool_calls,
        stop_reason,
        usage,
        reasoning: if reasoning.is_empty() { None } else { Some(reasoning) },
    })
}

fn consume_stream_event(
    event: &str,
    content: &mut String,
    reasoning: &mut String,
    stop_reason: &mut String,
    input_tokens: &mut u32,
    output_tokens: &mut u32,
    on_delta: &StreamCallback,
) {
    for line in event.lines().filter_map(|line| line.trim_end_matches('\r').strip_prefix("data:")) {
        let Ok(payload) = serde_json::from_str::<serde_json::Value>(line.trim()) else { continue };
        match payload["delta"]["type"].as_str() {
            Some("text_delta") => {
                if let Some(value) = payload["delta"]["text"].as_str() {
                    content.push_str(value);
                    on_delta(value.to_string());
                }
            }
            Some("thinking_delta") => {
                if let Some(value) = payload["delta"]["thinking"].as_str() {
                    reasoning.push_str(value);
                }
            }
            _ => {}
        }
        if let Some(reason) = payload["delta"]["stop_reason"].as_str() {
            *stop_reason = if reason == "max_tokens" { "length" } else { "stop" }.to_string();
        }
        *input_tokens =
            (*input_tokens).max(payload["message"]["usage"]["input_tokens"].as_u64().unwrap_or(0) as u32);
        *output_tokens = (*output_tokens).max(payload["usage"]["output_tokens"].as_u64().unwrap_or(0) as u32);
    }
}

pub async fn chat_completion_stream(
    client: &reqwest::Client,
    base_url: &str,
    api_key: &str,
    model: &str,
    messages: &[ChatMessage],
    temperature: Option<f32>,
    on_delta: StreamCallback,
) -> AppResult<ChatResponse> {
    let (system, msgs) = build_system_and_messages(messages);
    let mut body =
        json!({ "model": model, "max_tokens": DEFAULT_MAX_TOKENS, "messages": msgs, "stream": true });
    if let Some(value) = system {
        body["system"] = json!(value);
    }
    if let Some(value) = temperature {
        body["temperature"] = json!(value);
    }
    let url = format!("{}/v1/messages", base_url.trim_end_matches('/'));
    let mut response = client
        .post(url)
        .header("x-api-key", api_key)
        .header("anthropic-version", ANTHROPIC_VERSION)
        .json(&body)
        .send()
        .await?;
    let status = response.status();
    if !status.is_success() {
        let (payload, raw) = read_json_body(response).await?;
        let message = payload["error"]["message"].as_str().unwrap_or(&raw);
        return Err(AppError::ProviderResponse(format!(
            "Anthropic ({}): {}",
            status,
            truncate_body_for_error(message)
        )));
    }
    let mut buffer = super::SseBuffer::default();
    let mut content = String::new();
    let mut reasoning = String::new();
    let mut stop_reason = "stop".to_string();
    let mut input_tokens = 0;
    let mut output_tokens = 0;
    let mut received_bytes = 0usize;
    while let Some(chunk) = response.chunk().await? {
        received_bytes = received_bytes.saturating_add(chunk.len());
        if received_bytes > crate::llm::MAX_PROVIDER_RESPONSE_BYTES {
            return Err(AppError::ProviderResponse("flux provider trop volumineux".to_string()));
        }
        for event in buffer.push(&chunk)? {
            consume_stream_event(
                &event,
                &mut content,
                &mut reasoning,
                &mut stop_reason,
                &mut input_tokens,
                &mut output_tokens,
                &on_delta,
            );
        }
    }
    for event in buffer.finish()? {
        consume_stream_event(
            &event,
            &mut content,
            &mut reasoning,
            &mut stop_reason,
            &mut input_tokens,
            &mut output_tokens,
            &on_delta,
        );
    }
    Ok(ChatResponse {
        content: (!content.is_empty()).then_some(content),
        tool_calls: Vec::new(),
        stop_reason,
        usage: Some(Usage { input_tokens, output_tokens }),
        reasoning: (!reasoning.is_empty()).then_some(reasoning),
    })
}

/// `last_id`/`after_id` viennent de l'API elle-même (pas d'entrée
/// utilisateur), mais on encode quand même par prudence plutôt que de faire
/// confiance à leur contenu dans une chaîne de requête construite à la main.
fn percent_encode_query_value(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// L'API `/v1/models` d'Anthropic est paginée (`has_more` + `last_id`/
/// `after_id`, page par défaut limitée) — s'arrêter à la première page
/// laissait le sélecteur de modèle silencieusement incomplet dès que le
/// catalogue dépasse une page. `limit=1000` (le maximum documenté) réduit
/// déjà le nombre de tours à un seul dans l'immense majorité des cas, mais
/// la boucle suit quand même `has_more` pour rester correcte si Anthropic
/// enrichit encore son catalogue à l'avenir.
pub async fn list_models(
    client: &reqwest::Client,
    base_url: &str,
    api_key: &str,
) -> AppResult<Vec<ModelInfo>> {
    let mut models = Vec::new();
    let mut after_id: Option<String> = None;

    loop {
        let mut url = format!("{}/v1/models?limit=1000", base_url.trim_end_matches('/'));
        if let Some(id) = &after_id {
            url.push_str(&format!("&after_id={}", percent_encode_query_value(id)));
        }
        let resp = client
            .get(url)
            .header("x-api-key", api_key)
            .header("anthropic-version", ANTHROPIC_VERSION)
            .send()
            .await?;

        let status = resp.status();
        let (payload, raw_text) = read_json_body(resp).await?;
        if !status.is_success() {
            let msg = payload["error"]["message"]
                .as_str()
                .map(|s| s.to_string())
                .unwrap_or_else(|| truncate_body_for_error(&raw_text));
            return Err(AppError::ProviderResponse(format!("Anthropic ({}): {}", status, msg)));
        }

        models.extend(payload["data"].as_array().into_iter().flatten().filter_map(|m| {
            let id = m["id"].as_str()?.to_string();
            let label = m["display_name"].as_str().unwrap_or(&id).to_string();
            Some(ModelInfo::basic(id, label))
        }));

        let has_more = payload["has_more"].as_bool().unwrap_or(false);
        let last_id = payload["last_id"].as_str().map(|s| s.to_string());
        match (has_more, last_id) {
            (true, Some(id)) => after_id = Some(id),
            _ => break,
        }
    }

    Ok(models)
}
