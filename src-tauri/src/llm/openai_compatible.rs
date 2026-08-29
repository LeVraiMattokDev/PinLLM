//! Client générique pour tout fournisseur exposant l'API "Chat Completions"
//! au format OpenAI (`POST {base_url}/chat/completions`, `GET {base_url}/models`).
//! Couvre OpenAI, Mistral, Groq, DeepSeek, xAI, OpenRouter, Ollama et tout
//! fournisseur personnalisé — un seul client au lieu d'en dupliquer un par
//! fournisseur, puisqu'ils partagent le même contrat d'API.

use base64::Engine;
use serde_json::json;

use crate::error::{AppError, AppResult};

use super::types::{ChatMessage, ChatResponse, Role, ToolCall, ToolSpec, Usage};
use super::{read_json_body, truncate_body_for_error, ModelInfo, StreamCallback};

fn role_str(role: Role) -> &'static str {
    match role {
        Role::System => "system",
        Role::User => "user",
        Role::Assistant => "assistant",
        Role::Tool => "tool",
    }
}

fn build_messages(messages: &[ChatMessage]) -> serde_json::Value {
    let arr: Vec<serde_json::Value> = messages
        .iter()
        // `isError` (voir ChatMessage) marque un message d'erreur affiché
        // dans l'UI (CopyableError.tsx), jamais une vraie réponse du modèle —
        // le renvoyer ici le ferait passer pour ce qu'il n'est pas au tour
        // suivant, comme si l'assistant avait vraiment dit ce message d'erreur.
        .filter(|m| m.is_error != Some(true))
        .map(|m| {
            let mut obj = json!({ "role": role_str(m.role) });
            if m.role == Role::User && !m.attachments.is_empty() {
                let mut parts = Vec::new();
                if let Some(content) = &m.content {
                    parts.push(json!({ "type": "text", "text": content }));
                }
                for attachment in &m.attachments {
                    if attachment.mime_type.starts_with("image/") {
                        parts.push(json!({
                            "type": "image_url",
                            "image_url": { "url": format!("data:{};base64,{}", attachment.mime_type, attachment.data) }
                        }));
                    } else if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(&attachment.data) {
                        if let Ok(text) = String::from_utf8(bytes) {
                            parts.push(json!({ "type": "text", "text": format!("Fichier {}:\n{}", attachment.name, text) }));
                        }
                    }
                }
                obj["content"] = json!(parts);
            } else if let Some(content) = &m.content {
                obj["content"] = json!(content);
            } else if m.tool_calls.is_empty() {
                obj["content"] = json!("");
            }
            if !m.tool_calls.is_empty() {
                obj["tool_calls"] = json!(m
                    .tool_calls
                    .iter()
                    .map(|tc| json!({
                        "id": tc.id,
                        "type": "function",
                        "function": {
                            "name": tc.name,
                            "arguments": serde_json::to_string(&tc.arguments).unwrap_or_default(),
                        }
                    }))
                    .collect::<Vec<_>>());
            }
            if let Some(id) = &m.tool_call_id {
                obj["tool_call_id"] = json!(id);
            }
            obj
        })
        .collect();
    json!(arr)
}

fn build_tools(tools: &[ToolSpec]) -> Option<serde_json::Value> {
    if tools.is_empty() {
        return None;
    }
    Some(json!(tools
        .iter()
        .map(|t| json!({
            "type": "function",
            "function": {
                "name": t.name,
                "description": t.description,
                "parameters": t.parameters,
            }
        }))
        .collect::<Vec<_>>()))
}

fn apply_auth(builder: reqwest::RequestBuilder, api_key: Option<&str>) -> reqwest::RequestBuilder {
    match api_key {
        Some(key) if !key.is_empty() => builder.bearer_auth(key),
        _ => builder,
    }
}

pub async fn chat_completion(
    client: &reqwest::Client,
    base_url: &str,
    api_key: Option<&str>,
    model: &str,
    messages: &[ChatMessage],
    tools: &[ToolSpec],
    temperature: Option<f32>,
) -> AppResult<ChatResponse> {
    let mut body = json!({
        "model": model,
        "messages": build_messages(messages),
    });
    if let Some(tools_json) = build_tools(tools) {
        body["tools"] = tools_json;
        body["tool_choice"] = json!("auto");
    }
    if let Some(t) = temperature {
        body["temperature"] = json!(t);
    }

    let url = format!("{}/chat/completions", base_url.trim_end_matches('/'));
    let resp = apply_auth(client.post(url), api_key).json(&body).send().await?;

    let status = resp.status();
    let (payload, raw_text) = read_json_body(resp).await?;

    if !status.is_success() {
        let msg = payload["error"]["message"]
            .as_str()
            .map(|s| s.to_string())
            .unwrap_or_else(|| truncate_body_for_error(&raw_text));
        return Err(AppError::ProviderResponse(format!("{} : {}", status, msg)));
    }

    parse_response(&payload)
}

fn parse_response(payload: &serde_json::Value) -> AppResult<ChatResponse> {
    if let Some(message) = provider_error(payload) {
        return Err(AppError::ProviderResponse(message));
    }
    let choice = payload["choices"].get(0).ok_or_else(|| {
        AppError::ProviderResponse(format!(
            "réponse sans 'choices' : {}",
            truncate_body_for_error(&payload.to_string())
        ))
    })?;
    let message = &choice["message"];

    let content = message["content"].as_str().map(|s| s.to_string());
    // Convention introduite par DeepSeek-R1 (`reasoning_content`), reprise
    // telle quelle par plusieurs fournisseurs compatibles OpenAI pour leurs
    // modèles "reasoning" (ex. Groq) — jamais mélangé à `content` par ces
    // API elles-mêmes, contrairement à Gemini (voir `llm/gemini.rs`).
    let reasoning = extract_reasoning(message);

    let mut tool_calls = Vec::new();
    if let Some(arr) = message["tool_calls"].as_array() {
        for (i, tc) in arr.iter().enumerate() {
            // Repli sur un id synthétique si le fournisseur en omet un (la
            // couche de compatibilité d'Ollama l'a fait par le passé) — sans
            // ça, plusieurs appels d'outils du même tour entrent en collision
            // sur `id: ""` (clés React dupliquées, tool_call_id vide renvoyé
            // au fournisseur). Même filet que gemini.rs::parse_parts.
            let id = tc["id"].as_str().map(|s| s.to_string()).unwrap_or_else(|| format!("call_{i}"));
            let name = tc["function"]["name"].as_str().unwrap_or_default().to_string();
            let raw_args = tc["function"]["arguments"].as_str().unwrap_or("{}");
            let arguments =
                serde_json::from_str(raw_args).unwrap_or_else(|_| serde_json::json!({ "_raw": raw_args }));
            tool_calls.push(ToolCall { id, name, arguments, thought_signature: None });
        }
    }

    // Certains fournisseurs OpenAI-compatibles (couche de compat d'Ollama,
    // certains modèles proxifiés par OpenRouter) renvoient `finish_reason:
    // "stop"` alors même que `tool_calls` est rempli — s'en remettre
    // uniquement à `finish_reason` faisait alors ignorer silencieusement les
    // appels d'outils (agentLoop.ts ne les exécute que si stopReason vaut
    // exactement "tool_calls"). La présence de `tool_calls` fait donc
    // toujours autorité sur `finish_reason`, comme dans gemini.rs.
    let finish_reason = choice["finish_reason"].as_str().unwrap_or("stop");
    let stop_reason = if !tool_calls.is_empty() {
        "tool_calls"
    } else {
        match finish_reason {
            "length" => "length",
            "stop" => "stop",
            _ => "other",
        }
    }
    .to_string();

    let usage = payload.get("usage").map(|u| Usage {
        input_tokens: u["prompt_tokens"].as_u64().unwrap_or(0) as u32,
        output_tokens: u["completion_tokens"].as_u64().unwrap_or(0) as u32,
    });

    Ok(ChatResponse { content, tool_calls, stop_reason, usage, reasoning })
}

fn provider_error(payload: &serde_json::Value) -> Option<String> {
    let error = payload.get("error")?;
    if error.is_null() {
        return None;
    }

    let message = error["message"]
        .as_str()
        .map(str::to_string)
        .unwrap_or_else(|| truncate_body_for_error(&error.to_string()));
    let code = error["code"]
        .as_str()
        .map(str::to_string)
        .or_else(|| error["code"].as_i64().map(|value| value.to_string()));
    let provider = error["metadata"]["provider_name"].as_str();
    let raw = error["metadata"]["raw"].as_str();

    let mut details = vec![message];
    if let Some(code) = code {
        details.push(format!("code {code}"));
    }
    if let Some(provider) = provider {
        details.push(format!("fournisseur d'exécution : {provider}"));
    }
    if let Some(raw) = raw {
        let raw = truncate_body_for_error(raw);
        if !raw.is_empty() && !details.iter().any(|detail| detail == &raw) {
            details.push(raw);
        }
    }
    Some(details.join(" · "))
}

fn extract_reasoning(message: &serde_json::Value) -> Option<String> {
    for field in ["reasoning", "reasoning_content"] {
        if let Some(value) = message[field].as_str().filter(|value| !value.trim().is_empty()) {
            return Some(value.to_string());
        }
    }

    let details = message["reasoning_details"].as_array()?;
    let parts: Vec<&str> = details
        .iter()
        .filter_map(|detail| detail["text"].as_str().or_else(|| detail["summary"].as_str()))
        .filter(|value| !value.trim().is_empty())
        .collect();
    (!parts.is_empty()).then(|| parts.join("\n\n"))
}

pub async fn chat_completion_stream(
    client: &reqwest::Client,
    base_url: &str,
    api_key: Option<&str>,
    model: &str,
    messages: &[ChatMessage],
    temperature: Option<f32>,
    on_delta: StreamCallback,
) -> AppResult<ChatResponse> {
    let mut body = json!({ "model": model, "messages": build_messages(messages), "stream": true });
    if let Some(value) = temperature {
        body["temperature"] = json!(value);
    }
    let url = format!("{}/chat/completions", base_url.trim_end_matches('/'));
    let mut response = apply_auth(client.post(url), api_key).json(&body).send().await?;
    let status = response.status();
    if !status.is_success() {
        let (payload, raw) = read_json_body(response).await?;
        let message = payload["error"]["message"].as_str().unwrap_or(&raw);
        return Err(AppError::ProviderResponse(format!("{} : {}", status, truncate_body_for_error(message))));
    }

    let mut buffer = String::new();
    let mut content = String::new();
    let mut reasoning = String::new();
    let mut stop_reason = "stop".to_string();
    let mut usage: Option<Usage> = None;
    let mut received_bytes = 0usize;
    while let Some(chunk) = response.chunk().await? {
        received_bytes = received_bytes.saturating_add(chunk.len());
        if received_bytes > crate::llm::MAX_PROVIDER_RESPONSE_BYTES {
            return Err(AppError::ProviderResponse("flux provider trop volumineux".to_string()));
        }
        buffer.push_str(&String::from_utf8_lossy(&chunk));
        while let Some(boundary) = buffer.find("\n\n") {
            let event = buffer[..boundary].to_string();
            buffer.drain(..boundary + 2);
            for line in event.lines().filter_map(|line| line.strip_prefix("data:")) {
                let data = line.trim();
                if data == "[DONE]" || data.is_empty() {
                    continue;
                }
                let Ok(payload) = serde_json::from_str::<serde_json::Value>(data) else { continue };
                if let Some(value) = payload["choices"][0]["delta"]["content"].as_str() {
                    content.push_str(value);
                    on_delta(value.to_string());
                }
                let delta = &payload["choices"][0]["delta"];
                if let Some(value) = extract_reasoning(delta) {
                    reasoning.push_str(&value);
                }
                if let Some(message) = provider_error(&payload) {
                    return Err(AppError::ProviderResponse(message));
                }
                if let Some(reason) = payload["choices"][0]["finish_reason"].as_str() {
                    stop_reason = if reason == "length" { "length" } else { "stop" }.to_string();
                }
                if let Some(value) = payload.get("usage") {
                    usage = Some(Usage {
                        input_tokens: value["prompt_tokens"].as_u64().unwrap_or(0) as u32,
                        output_tokens: value["completion_tokens"].as_u64().unwrap_or(0) as u32,
                    });
                }
            }
        }
    }
    Ok(ChatResponse {
        content: (!content.is_empty()).then_some(content),
        tool_calls: Vec::new(),
        stop_reason,
        usage,
        reasoning: (!reasoning.is_empty()).then_some(reasoning),
    })
}

pub async fn list_models(
    client: &reqwest::Client,
    base_url: &str,
    api_key: Option<&str>,
) -> AppResult<Vec<ModelInfo>> {
    let url = format!("{}/models", base_url.trim_end_matches('/'));
    let resp = apply_auth(client.get(url), api_key).send().await?;

    let status = resp.status();
    let (payload, raw_text) = read_json_body(resp).await?;
    if !status.is_success() {
        let msg = payload["error"]["message"]
            .as_str()
            .map(|s| s.to_string())
            .unwrap_or_else(|| truncate_body_for_error(&raw_text));
        return Err(AppError::ProviderResponse(format!("{} : {}", status, msg)));
    }

    let mut models: Vec<ModelInfo> = payload["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| m["id"].as_str().map(|id| ModelInfo::basic(id.to_string(), id.to_string())))
        .collect();
    models.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(models)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn tool_calls_win_over_a_finish_reason_of_stop() {
        // Régression H2 : certains fournisseurs OpenAI-compatibles (Ollama,
        // certains modèles proxifiés par OpenRouter) renvoient
        // finish_reason: "stop" alors que tool_calls est rempli.
        let payload = json!({
            "choices": [{
                "finish_reason": "stop",
                "message": {
                    "content": null,
                    "tool_calls": [{
                        "id": "call_1",
                        "function": { "name": "list_dir", "arguments": "{\"path\":\".\"}" }
                    }]
                }
            }]
        });
        let response = parse_response(&payload).unwrap();
        assert_eq!(response.stop_reason, "tool_calls");
        assert_eq!(response.tool_calls.len(), 1);
    }

    #[test]
    fn a_missing_tool_call_id_gets_a_synthetic_fallback() {
        let payload = json!({
            "choices": [{
                "finish_reason": "tool_calls",
                "message": {
                    "tool_calls": [
                        { "function": { "name": "read_file", "arguments": "{}" } },
                        { "function": { "name": "list_dir", "arguments": "{}" } }
                    ]
                }
            }]
        });
        let response = parse_response(&payload).unwrap();
        assert_eq!(response.tool_calls[0].id, "call_0");
        assert_eq!(response.tool_calls[1].id, "call_1");
        assert_ne!(response.tool_calls[0].id, response.tool_calls[1].id);
    }

    #[test]
    fn a_normal_text_response_still_stops_on_stop() {
        let payload = json!({
            "choices": [{
                "finish_reason": "stop",
                "message": { "content": "Bonjour !" }
            }]
        });
        let response = parse_response(&payload).unwrap();
        assert_eq!(response.stop_reason, "stop");
        assert_eq!(response.content.as_deref(), Some("Bonjour !"));
        assert!(response.tool_calls.is_empty());
    }

    #[test]
    fn a_truncated_response_reports_length() {
        let payload = json!({
            "choices": [{
                "finish_reason": "length",
                "message": { "content": "Réponse coup" }
            }]
        });
        let response = parse_response(&payload).unwrap();
        assert_eq!(response.stop_reason, "length");
    }

    #[test]
    fn openrouter_reasoning_field_is_preserved() {
        let payload = json!({
            "choices": [{
                "finish_reason": "stop",
                "message": { "content": "Réponse", "reasoning": "Analyse exposée par le modèle" }
            }]
        });
        let response = parse_response(&payload).unwrap();
        assert_eq!(response.reasoning.as_deref(), Some("Analyse exposée par le modèle"));
    }

    #[test]
    fn openrouter_reasoning_details_are_flattened() {
        let payload = json!({
            "choices": [{
                "finish_reason": "stop",
                "message": {
                    "content": "Réponse",
                    "reasoning_details": [
                        { "type": "reasoning.summary", "summary": "Étape résumée" },
                        { "type": "reasoning.text", "text": "Détail textuel" }
                    ]
                }
            }]
        });
        let response = parse_response(&payload).unwrap();
        assert_eq!(response.reasoning.as_deref(), Some("Étape résumée\n\nDétail textuel"));
    }

    #[test]
    fn openrouter_error_envelope_keeps_the_provider_detail() {
        let payload = json!({
            "error": {
                "code": 502,
                "message": "Provider returned an error",
                "metadata": {
                    "provider_name": "NVIDIA",
                    "raw": "Model does not support tool calls"
                }
            }
        });
        let error = parse_response(&payload).unwrap_err().to_string();
        assert!(error.contains("Provider returned an error"));
        assert!(error.contains("NVIDIA"));
        assert!(error.contains("Model does not support tool calls"));
    }
}
