//! Client Google Gemini (`generateContent`). Volontairement sur l'API
//! "generateContent" (marquée "Legacy" par Google au profit de la nouvelle
//! Interactions API depuis 2026) plutôt que sur la nouvelle Interactions
//! API : generateContent reste documentée et supportée, son contrat est
//! stable et bien connu, alors que la nouvelle API (steps, function_call/
//! function_result, previous_interaction_id côté serveur) demanderait une
//! validation plus poussée avant d'y accrocher un usage réel. À migrer si
//! Google fixe une date de dépréciation.
//!
//! Différences avec OpenAI/Anthropic : rôles `user`/`model` uniquement (le
//! system prompt part dans `systemInstruction`, séparé de `contents`), les
//! tools sont déclarés sous `tools[].functionDeclarations[]`, et le résultat
//! d'un appel d'outil est renvoyé comme un tour `role: "user"` contenant une
//! part `functionResponse` — pas un rôle `tool` dédié.

use serde_json::json;

use crate::error::{AppError, AppResult};

use super::types::{ChatMessage, ChatResponse, Role, ToolCall, ToolSpec, Usage};
use super::{read_json_body, truncate_body_for_error, ModelInfo};

fn build_contents_and_system(
    messages: &[ChatMessage],
) -> (Option<serde_json::Value>, Vec<serde_json::Value>) {
    let mut system_parts = Vec::new();
    let mut contents = Vec::new();

    for m in messages {
        match m.role {
            Role::System => {
                if let Some(c) = &m.content {
                    system_parts.push(c.clone());
                }
            }
            Role::User => {
                contents.push(json!({
                    "role": "user",
                    "parts": [{ "text": m.content.clone().unwrap_or_default() }]
                }));
            }
            Role::Assistant => {
                let mut parts = Vec::new();
                if let Some(c) = &m.content {
                    if !c.is_empty() {
                        parts.push(json!({ "text": c }));
                    }
                }
                for tc in &m.tool_calls {
                    parts.push(json!({
                        "functionCall": { "name": tc.name, "id": tc.id, "args": tc.arguments }
                    }));
                }
                contents.push(json!({ "role": "model", "parts": parts }));
            }
            Role::Tool => {
                // Gemini n'a pas de rôle "tool" dédié : le résultat revient comme un
                // tour "user" contenant une part functionResponse, corrélée par id.
                contents.push(json!({
                    "role": "user",
                    "parts": [{
                        "functionResponse": {
                            "name": m.tool_name.clone().unwrap_or_default(),
                            "id": m.tool_call_id.clone().unwrap_or_default(),
                            "response": { "result": m.content.clone().unwrap_or_default() },
                        }
                    }]
                }));
            }
        }
    }

    let system = if system_parts.is_empty() {
        None
    } else {
        Some(json!({ "parts": [{ "text": system_parts.join("\n\n") }] }))
    };
    (system, contents)
}

fn build_tools(tools: &[ToolSpec]) -> Option<serde_json::Value> {
    if tools.is_empty() {
        return None;
    }
    Some(json!([{
        "functionDeclarations": tools
            .iter()
            .map(|t| json!({ "name": t.name, "description": t.description, "parameters": t.parameters }))
            .collect::<Vec<_>>()
    }]))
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
    let (system, contents) = build_contents_and_system(messages);

    let mut body = json!({ "contents": contents });
    if let Some(system) = system {
        body["systemInstruction"] = system;
    }
    if let Some(tools_json) = build_tools(tools) {
        body["tools"] = tools_json;
    }
    // Contrairement à OpenAI/Anthropic, Gemini n'a pas de champ top-level
    // "temperature" : il vit sous generationConfig.
    if let Some(t) = temperature {
        body["generationConfig"] = json!({ "temperature": t });
    }

    let url = format!("{}/v1beta/models/{}:generateContent", base_url.trim_end_matches('/'), model);
    let resp = client.post(url).header("x-goog-api-key", api_key).json(&body).send().await?;

    let status = resp.status();
    let (payload, raw_text) = read_json_body(resp).await?;

    if !status.is_success() {
        let msg = payload["error"]["message"]
            .as_str()
            .map(|s| s.to_string())
            .unwrap_or_else(|| truncate_body_for_error(&raw_text));
        return Err(AppError::ProviderResponse(format!("Gemini ({}): {}", status, msg)));
    }

    let candidate = payload["candidates"]
        .get(0)
        .ok_or_else(|| AppError::ProviderResponse("réponse Gemini sans 'candidates'".to_string()))?;

    let mut content = String::new();
    let mut tool_calls = Vec::new();
    if let Some(parts) = candidate["content"]["parts"].as_array() {
        for (i, part) in parts.iter().enumerate() {
            if let Some(t) = part["text"].as_str() {
                content.push_str(t);
            }
            if part.get("functionCall").is_some() {
                let fc = &part["functionCall"];
                let id = fc["id"].as_str().map(|s| s.to_string()).unwrap_or_else(|| format!("call_{}", i));
                tool_calls.push(ToolCall {
                    id,
                    name: fc["name"].as_str().unwrap_or_default().to_string(),
                    arguments: fc["args"].clone(),
                });
            }
        }
    }

    let stop_reason = if !tool_calls.is_empty() {
        "tool_calls".to_string()
    } else {
        match candidate["finishReason"].as_str().unwrap_or("STOP") {
            "STOP" => "stop",
            "MAX_TOKENS" => "length",
            _ => "other",
        }
        .to_string()
    };

    let usage = payload.get("usageMetadata").map(|u| Usage {
        input_tokens: u["promptTokenCount"].as_u64().unwrap_or(0) as u32,
        output_tokens: u["candidatesTokenCount"].as_u64().unwrap_or(0) as u32,
    });

    Ok(ChatResponse {
        content: if content.is_empty() { None } else { Some(content) },
        tool_calls,
        stop_reason,
        usage,
        session_id: None,
    })
}

pub async fn list_models(
    client: &reqwest::Client,
    base_url: &str,
    api_key: &str,
) -> AppResult<Vec<ModelInfo>> {
    let url = format!("{}/v1beta/models", base_url.trim_end_matches('/'));
    let resp = client.get(url).header("x-goog-api-key", api_key).send().await?;

    let status = resp.status();
    let (payload, raw_text) = read_json_body(resp).await?;
    if !status.is_success() {
        let msg = payload["error"]["message"]
            .as_str()
            .map(|s| s.to_string())
            .unwrap_or_else(|| truncate_body_for_error(&raw_text));
        return Err(AppError::ProviderResponse(format!("Gemini ({}): {}", status, msg)));
    }

    let models = payload["models"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| {
            m["supportedGenerationMethods"]
                .as_array()
                .is_some_and(|methods| methods.iter().any(|meth| meth.as_str() == Some("generateContent")))
        })
        .filter_map(|m| {
            let raw_name = m["name"].as_str()?;
            let id = raw_name.strip_prefix("models/").unwrap_or(raw_name).to_string();
            let label = m["displayName"].as_str().unwrap_or(&id).to_string();
            Some(ModelInfo { id, label })
        })
        .collect();
    Ok(models)
}
