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

use base64::Engine;
use serde_json::json;

use crate::error::{AppError, AppResult};

use super::types::{ChatMessage, ChatResponse, Role, ToolCall, ToolSpec, Usage};
use super::{read_json_body, truncate_body_for_error, ModelInfo, StreamCallback};

fn build_contents_and_system(
    messages: &[ChatMessage],
) -> (Option<serde_json::Value>, Vec<serde_json::Value>) {
    let mut system_parts = Vec::new();
    let mut contents = Vec::new();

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
                let mut parts = vec![json!({ "text": m.content.clone().unwrap_or_default() })];
                for attachment in &m.attachments {
                    if attachment.mime_type.starts_with("image/") || attachment.mime_type == "application/pdf"
                    {
                        parts.push(json!({ "inlineData": { "mimeType": attachment.mime_type, "data": attachment.data } }));
                    } else if let Ok(bytes) =
                        base64::engine::general_purpose::STANDARD.decode(&attachment.data)
                    {
                        if let Ok(text) = String::from_utf8(bytes) {
                            parts.push(json!({ "text": format!("Fichier {}:\n{}", attachment.name, text) }));
                        }
                    }
                }
                contents.push(json!({
                    "role": "user",
                    "parts": parts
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
                    let mut part = json!({
                        "functionCall": { "name": tc.name, "id": tc.id, "args": tc.arguments }
                    });
                    // Champ frère de "functionCall", pas imbriqué dedans — doit être
                    // renvoyé tel quel (voir ai.google.dev/gemini-api/docs/thinking#signatures),
                    // sinon Gemini rejette le tour suivant en 400. Absent pour tout appel
                    // parallèle après le premier d'un même tour (Gemini ne le fournit
                    // alors pas non plus) : rien à faire dans ce cas, l'omettre est correct.
                    if let Some(sig) = &tc.thought_signature {
                        part["thoughtSignature"] = json!(sig);
                    }
                    parts.push(part);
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

/// Extrait (contenu final, raisonnement, appels d'outils) d'un tableau
/// `content.parts` — factorisé hors de `chat_completion` pour être testable
/// sans faire de vraie requête HTTP. Une part de "réflexion" (résumé du
/// raisonnement interne, modèles "thinking") porte `thought: true` — même
/// champ `text` que la réponse finale, donc jamais concaténée aveuglément
/// dans le contenu sous peine de mélanger raisonnement et réponse dans le
/// même texte visible (c'était le bug avant l'introduction de cette fonction).
fn parse_parts(parts: &[serde_json::Value]) -> (String, String, Vec<ToolCall>) {
    let mut content = String::new();
    let mut reasoning = String::new();
    let mut tool_calls = Vec::new();

    for (i, part) in parts.iter().enumerate() {
        if let Some(t) = part["text"].as_str() {
            if part["thought"].as_bool() == Some(true) {
                reasoning.push_str(t);
            } else {
                content.push_str(t);
            }
        }
        if part.get("functionCall").is_some() {
            let fc = &part["functionCall"];
            let id =
                fc["id"].as_str().map(|s| s.to_string()).unwrap_or_else(|| super::synthetic_tool_call_id(i));
            // `thoughtSignature` est un champ frère de `functionCall` sur la
            // *part*, pas imbriqué dedans (voir doc citée plus haut) — et
            // seul le premier appel d'un tour parallèle en porte un.
            let thought_signature = part["thoughtSignature"].as_str().map(|s| s.to_string());
            tool_calls.push(ToolCall {
                id,
                name: fc["name"].as_str().unwrap_or_default().to_string(),
                arguments: fc["args"].clone(),
                thought_signature,
            });
        }
    }

    (content, reasoning, tool_calls)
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

    let parts = candidate["content"]["parts"].as_array().cloned().unwrap_or_default();
    let (content, reasoning, tool_calls) = parse_parts(&parts);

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
        reasoning: if reasoning.is_empty() { None } else { Some(reasoning) },
    })
}

fn consume_stream_event(
    event: &str,
    content: &mut String,
    reasoning: &mut String,
    stop_reason: &mut String,
    usage: &mut Option<Usage>,
    on_delta: &StreamCallback,
) {
    for line in event.lines().filter_map(|line| line.trim_end_matches('\r').strip_prefix("data:")) {
        let Ok(payload) = serde_json::from_str::<serde_json::Value>(line.trim()) else { continue };
        if let Some(parts) = payload["candidates"][0]["content"]["parts"].as_array() {
            let (text, thought, _) = parse_parts(parts);
            if !text.is_empty() {
                on_delta(text.clone());
                content.push_str(&text);
            }
            reasoning.push_str(&thought);
        }
        if payload["candidates"][0]["finishReason"].as_str() == Some("MAX_TOKENS") {
            *stop_reason = "length".to_string();
        }
        if let Some(value) = payload.get("usageMetadata") {
            *usage = Some(Usage {
                input_tokens: value["promptTokenCount"].as_u64().unwrap_or(0) as u32,
                output_tokens: value["candidatesTokenCount"].as_u64().unwrap_or(0) as u32,
            });
        }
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
    let (system, contents) = build_contents_and_system(messages);
    let mut body = json!({ "contents": contents });
    if let Some(value) = system {
        body["systemInstruction"] = value;
    }
    if let Some(value) = temperature {
        body["generationConfig"] = json!({ "temperature": value });
    }
    let url =
        format!("{}/v1beta/models/{}:streamGenerateContent?alt=sse", base_url.trim_end_matches('/'), model);
    let mut response = client.post(url).header("x-goog-api-key", api_key).json(&body).send().await?;
    let status = response.status();
    if !status.is_success() {
        let (payload, raw) = read_json_body(response).await?;
        let message = payload["error"]["message"].as_str().unwrap_or(&raw);
        return Err(AppError::ProviderResponse(format!(
            "Gemini ({}): {}",
            status,
            truncate_body_for_error(message)
        )));
    }
    let mut buffer = super::SseBuffer::default();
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
        for event in buffer.push(&chunk)? {
            consume_stream_event(
                &event,
                &mut content,
                &mut reasoning,
                &mut stop_reason,
                &mut usage,
                &on_delta,
            );
        }
    }
    for event in buffer.finish()? {
        consume_stream_event(&event, &mut content, &mut reasoning, &mut stop_reason, &mut usage, &on_delta);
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
            Some(ModelInfo::basic(id, label))
        })
        .collect();
    Ok(models)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separates_thought_parts_from_the_final_answer() {
        let parts: Vec<serde_json::Value> = serde_json::from_str(
            r#"[
                { "text": "Le raisonnement interne du modèle.", "thought": true },
                { "text": "La réponse finale visible." }
            ]"#,
        )
        .unwrap();

        let (content, reasoning, tool_calls) = parse_parts(&parts);

        assert_eq!(content, "La réponse finale visible.");
        assert_eq!(reasoning, "Le raisonnement interne du modèle.");
        assert!(tool_calls.is_empty());
    }

    #[test]
    fn a_part_without_thought_is_never_treated_as_reasoning() {
        let parts: Vec<serde_json::Value> =
            serde_json::from_str(r#"[{ "text": "Réponse normale, sans modèle 'thinking'." }]"#).unwrap();

        let (content, reasoning, _) = parse_parts(&parts);

        assert_eq!(content, "Réponse normale, sans modèle 'thinking'.");
        assert_eq!(reasoning, "");
    }

    #[test]
    fn thought_false_is_treated_as_content_not_reasoning() {
        let parts: Vec<serde_json::Value> =
            serde_json::from_str(r#"[{ "text": "Texte normal.", "thought": false }]"#).unwrap();

        let (content, reasoning, _) = parse_parts(&parts);

        assert_eq!(content, "Texte normal.");
        assert_eq!(reasoning, "");
    }

    #[test]
    fn function_call_thought_signature_is_still_captured_alongside_reasoning() {
        let parts: Vec<serde_json::Value> = serde_json::from_str(
            r#"[
                { "text": "Je dois lister le dossier.", "thought": true },
                {
                    "functionCall": { "name": "list_dir", "id": "call_1", "args": { "path": "." } },
                    "thoughtSignature": "opaque-signature"
                }
            ]"#,
        )
        .unwrap();

        let (content, reasoning, tool_calls) = parse_parts(&parts);

        assert_eq!(content, "");
        assert_eq!(reasoning, "Je dois lister le dossier.");
        assert_eq!(tool_calls.len(), 1);
        assert_eq!(tool_calls[0].thought_signature.as_deref(), Some("opaque-signature"));
    }
}
