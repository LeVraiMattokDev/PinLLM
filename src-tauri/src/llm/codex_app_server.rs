use serde_json::{json, Value};
use std::path::PathBuf;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::time::{timeout, Duration};

use crate::error::{AppError, AppResult};

use super::types::{ChatMessage, ChatResponse, ModelInfo, Role};
use super::StreamCallback;

struct CodexServer {
    child: Child,
    stdin: ChildStdin,
    lines: Lines<BufReader<ChildStdout>>,
}

fn codex_executable() -> PathBuf {
    if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
        let versions = PathBuf::from(local_app_data).join("OpenAI").join("Codex").join("bin");
        if let Ok(entries) = std::fs::read_dir(versions) {
            let mut candidates: Vec<PathBuf> = entries
                .filter_map(Result::ok)
                .map(|entry| entry.path().join("codex.exe"))
                .filter(|path| path.is_file())
                .collect();
            candidates.sort();
            if let Some(path) = candidates.pop() {
                return path;
            }
        }
    }
    if let Some(profile) = std::env::var_os("USERPROFILE") {
        let bundled =
            PathBuf::from(profile).join(".codex").join("plugins").join(".plugin-appserver").join("codex.exe");
        if bundled.is_file() {
            return bundled;
        }
    }
    PathBuf::from("codex")
}

impl CodexServer {
    async fn start() -> AppResult<Self> {
        let mut child = Command::new(codex_executable())
            .arg("app-server")
            .kill_on_drop(true)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|error| {
                AppError::Validation(format!(
                    "Codex CLI est introuvable ({error}). Installe Codex, connecte-toi avec ChatGPT, puis redémarre PinLLM."
                ))
            })?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| AppError::ProviderResponse("stdin Codex indisponible".to_string()))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| AppError::ProviderResponse("stdout Codex indisponible".to_string()))?;
        let mut server = Self { child, stdin, lines: BufReader::new(stdout).lines() };
        server
            .send(json!({
                "method": "initialize",
                "id": 0,
                "params": {
                    "clientInfo": { "name": "pinllm", "title": "PinLLM Private Beta", "version": "0.1.0" }
                }
            }))
            .await?;
        server.response(0).await?;
        server.send(json!({ "method": "initialized", "params": {} })).await?;
        Ok(server)
    }

    async fn send(&mut self, value: Value) -> AppResult<()> {
        self.stdin.write_all(value.to_string().as_bytes()).await?;
        self.stdin.write_all(b"\n").await?;
        self.stdin.flush().await?;
        Ok(())
    }

    async fn next(&mut self) -> AppResult<Value> {
        loop {
            let line = self
                .lines
                .next_line()
                .await?
                .ok_or_else(|| AppError::ProviderResponse("Codex App Server s'est arrêté".to_string()))?;
            if let Ok(value) = serde_json::from_str::<Value>(&line) {
                return Ok(value);
            }
        }
    }

    async fn response(&mut self, id: i64) -> AppResult<Value> {
        loop {
            let value = self.next().await?;
            if value["id"].as_i64() != Some(id) {
                continue;
            }
            if let Some(message) = value["error"]["message"].as_str() {
                return Err(AppError::ProviderResponse(format!("Codex App Server : {message}")));
            }
            return Ok(value["result"].clone());
        }
    }

    async fn require_chatgpt_account(&mut self) -> AppResult<()> {
        self.send(json!({ "method": "account/read", "id": 1, "params": { "refreshToken": false } })).await?;
        let result = self.response(1).await?;
        match result["account"]["type"].as_str() {
            Some("chatgpt") => Ok(()),
            Some(other) => Err(AppError::Validation(format!(
                "Codex utilise actuellement l'authentification '{other}', pas l'abonnement ChatGPT. Reconnecte Codex avec ChatGPT."
            ))),
            None => Err(AppError::Validation(
                "Aucune session Codex ChatGPT détectée. Ouvre Codex et connecte-toi avec ton compte ChatGPT.".to_string(),
            )),
        }
    }
}

fn prompt_from_messages(messages: &[ChatMessage]) -> String {
    let mut output = String::from(
        "Tu réponds comme modèle texte dans PinLLM. N'utilise aucun outil Codex et n'inspecte aucun fichier. Réponds uniquement à partir de la conversation ci-dessous.\n\n",
    );
    for message in messages {
        let role = match message.role {
            Role::System => "Système",
            Role::User => "Utilisateur",
            Role::Assistant => "Assistant",
            Role::Tool => "Outil",
        };
        if let Some(content) = &message.content {
            output.push_str(role);
            output.push_str(" : ");
            output.push_str(content);
            output.push_str("\n\n");
        }
    }
    output
}

pub async fn list_models() -> AppResult<Vec<ModelInfo>> {
    timeout(Duration::from_secs(20), async {
        let mut server = CodexServer::start().await?;
        server.require_chatgpt_account().await?;
        server
            .send(json!({ "method": "model/list", "id": 2, "params": { "limit": 100, "includeHidden": false } }))
            .await?;
        let result = server.response(2).await?;
        let models = result["data"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|item| {
                let id = item["model"].as_str().or_else(|| item["id"].as_str())?;
                let label = item["displayName"].as_str().unwrap_or(id);
                Some(ModelInfo::basic(id.to_string(), label.to_string()))
            })
            .collect();
        let _ = server.child.kill().await;
        Ok(models)
    })
    .await
    .map_err(|_| AppError::ProviderResponse("Codex App Server ne répond pas".to_string()))?
}

pub async fn chat_completion(
    model: &str,
    messages: &[ChatMessage],
    on_delta: Option<StreamCallback>,
) -> AppResult<ChatResponse> {
    timeout(Duration::from_secs(180), async {
        let mut server = CodexServer::start().await?;
        server.require_chatgpt_account().await?;
        server
            .send(json!({
                "method": "thread/start",
                "id": 2,
                "params": {
                    "model": model,
                    "approvalPolicy": "never",
                    "sandbox": "read-only",
                    "serviceName": "pinllm"
                }
            }))
            .await?;
        let thread = server.response(2).await?;
        let thread_id = thread["thread"]["id"]
            .as_str()
            .ok_or_else(|| AppError::ProviderResponse("Codex n'a pas créé de conversation".to_string()))?;
        server
            .send(json!({
                "method": "turn/start",
                "id": 3,
                "params": {
                    "threadId": thread_id,
                    "input": [{ "type": "text", "text": prompt_from_messages(messages) }],
                    "model": model,
                    "approvalPolicy": "never",
                    "sandboxPolicy": { "type": "readOnly" },
                    "summary": "concise"
                }
            }))
            .await?;
        server.response(3).await?;

        let mut content = String::new();
        let mut reasoning = String::new();
        loop {
            let event = server.next().await?;
            match event["method"].as_str() {
                Some("item/agentMessage/delta") => {
                    if let Some(delta) = event["params"]["delta"].as_str() {
                        content.push_str(delta);
                        if let Some(callback) = &on_delta {
                            callback(delta.to_string());
                        }
                    }
                }
                Some("item/reasoning/summaryTextDelta") => {
                    if let Some(delta) = event["params"]["delta"].as_str() {
                        reasoning.push_str(delta);
                    }
                }
                Some("error") => {
                    let message = event["params"]["error"]["message"].as_str().unwrap_or("échec Codex");
                    return Err(AppError::ProviderResponse(message.to_string()));
                }
                Some("turn/completed") => {
                    let turn = &event["params"]["turn"];
                    if turn["status"].as_str() == Some("failed") {
                        let message = turn["error"]["message"].as_str().unwrap_or("tour Codex échoué");
                        return Err(AppError::ProviderResponse(message.to_string()));
                    }
                    break;
                }
                _ => {}
            }
        }
        let _ = server.child.kill().await;
        Ok(ChatResponse {
            content: (!content.is_empty()).then_some(content),
            tool_calls: Vec::new(),
            stop_reason: "stop".to_string(),
            usage: None,
            reasoning: (!reasoning.is_empty()).then_some(reasoning),
        })
    })
    .await
    .map_err(|_| AppError::ProviderResponse("Codex a dépassé le délai de 180 secondes".to_string()))?
}
