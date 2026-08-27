//! Client générique pour tout fournisseur exposant l'API "Chat Completions"
//! au format OpenAI (`POST {base_url}/chat/completions`, `GET {base_url}/models`).
//! Couvre OpenAI, Mistral, Groq, DeepSeek, xAI, OpenRouter, Ollama et tout
//! fournisseur personnalisé — un seul client au lieu d'en dupliquer un par
//! fournisseur, puisqu'ils partagent le même contrat d'API.

use serde_json::json;

use crate::error::{AppError, AppResult};

use super::types::{ChatMessage, ChatResponse, Role, ToolCall, ToolSpec, Usage};
use super::{read_json_body, truncate_body_for_error, ModelInfo};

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
        .map(|m| {
            let mut obj = json!({ "role": role_str(m.role) });
            if let Some(content) = &m.content {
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

    let choice = payload["choices"]
        .get(0)
        .ok_or_else(|| AppError::ProviderResponse("réponse sans 'choices'".to_string()))?;
    let message = &choice["message"];

    let content = message["content"].as_str().map(|s| s.to_string());
    // Convention introduite par DeepSeek-R1 (`reasoning_content`), reprise
    // telle quelle par plusieurs fournisseurs compatibles OpenAI pour leurs
    // modèles "reasoning" (ex. Groq) — jamais mélangé à `content` par ces
    // API elles-mêmes, contrairement à Gemini (voir `llm/gemini.rs`).
    let reasoning = message["reasoning_content"].as_str().map(|s| s.to_string());

    let mut tool_calls = Vec::new();
    if let Some(arr) = message["tool_calls"].as_array() {
        for tc in arr {
            let id = tc["id"].as_str().unwrap_or_default().to_string();
            let name = tc["function"]["name"].as_str().unwrap_or_default().to_string();
            let raw_args = tc["function"]["arguments"].as_str().unwrap_or("{}");
            let arguments =
                serde_json::from_str(raw_args).unwrap_or_else(|_| serde_json::json!({ "_raw": raw_args }));
            tool_calls.push(ToolCall { id, name, arguments, thought_signature: None });
        }
    }

    let finish_reason = choice["finish_reason"].as_str().unwrap_or("stop");
    let stop_reason = match finish_reason {
        "tool_calls" => "tool_calls",
        "length" => "length",
        "stop" => "stop",
        _ => "other",
    }
    .to_string();

    let usage = payload.get("usage").map(|u| Usage {
        input_tokens: u["prompt_tokens"].as_u64().unwrap_or(0) as u32,
        output_tokens: u["completion_tokens"].as_u64().unwrap_or(0) as u32,
    });

    Ok(ChatResponse { content, tool_calls, stop_reason, usage, reasoning })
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
        .filter_map(|m| m["id"].as_str().map(|id| ModelInfo { id: id.to_string(), label: id.to_string() }))
        .collect();
    models.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(models)
}
