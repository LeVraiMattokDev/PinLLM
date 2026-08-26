//! Client pour "Claude Code (claude -p)" — pas un appel HTTP comme les
//! autres fournisseurs, mais l'invocation locale du binaire `claude` en
//! mode non-interactif (`-p`/`--print`). Authentification déjà gérée par la
//! CLI elle-même (`claude login`, ou `ANTHROPIC_API_KEY`) — ce client ne
//! gère et ne voit aucune clé.
//!
//! **Mode Chat** (aucun outil envoyé par `agentLoop.ts`) : `-p` texte seul,
//! tous les outils explicitement désactivés via `--tools ""` — même
//! contrat "réponse simple" que les autres fournisseurs en mode Chat.
//! `--allowedTools`/`--permission-mode` ne suffisent PAS pour ça : ils ne
//! gouvernent que les prompts de permission, pas la disponibilité des
//! outils (piège vérifié empiriquement, voir le commentaire dans
//! `chat_completion` — un premier correctif utilisait `--allowedTools ""`
//! et laissait en réalité un accès complet en lecture/écriture/shell).
//!
//! **Mode Work** (outils envoyés) : `claude -p` ne peut PAS renvoyer ses
//! tool-calls à PinLLM pour confirmation individuelle — limitation vérifiée
//! avant implémentation : cette interception n'existe que dans le SDK
//! Agent (`claude-agent-sdk`), un produit séparé de la CLI, pas exposée par
//! `-p`. Claude Code exécute donc lui-même ses outils (lecture/écriture/
//! shell — `--tools Read,Write,Edit,Bash,Glob,Grep`, pas plus, voir
//! remarque ci-dessus sur pourquoi c'est `--tools` et pas `--allowedTools`
//! qui borne réellement l'ensemble), borné au dossier de travail
//! (`--add-dir` + `current_dir`) — un modèle de confiance délibérément
//! différent des autres fournisseurs (choix explicite de l'utilisateur,
//! voir README, section Fournisseurs). Le `ChatResponse` renvoyé à PinLLM a
//! toujours `stop_reason: "stop"` et `tool_calls` vide : `agentLoop.ts` n'a
//! rien à exécuter lui-même pour ce fournisseur, la boucle agentique
//! s'arrête après ce seul aller-retour.
//!
//! **Continuité de session** : chaque appel renvoie un `session_id` (champ
//! du JSON de sortie de la CLI) réutilisé au tour suivant via `--resume`,
//! pour que Claude Code garde son propre contexte (y compris les outils
//! déjà exécutés) sans que PinLLM ait à re-sérialiser toute la
//! conversation — seul le dernier message utilisateur est transmis.

use std::path::Path;
use std::time::Duration;

use serde::Deserialize;
use tokio::process::Command;
use tokio::time::timeout;

use crate::error::{AppError, AppResult};

use super::types::{ChatMessage, ChatResponse, ModelInfo, Role, Usage};

const TIMEOUT_SECS: u64 = 300;

/// Alias de modèles acceptés par `claude --model` — aucune API de listage
/// n'existe côté CLI (vérifié avant implémentation), donc figée ici plutôt
/// que récupérée dynamiquement, contrairement aux autres fournisseurs.
pub fn models() -> Vec<ModelInfo> {
    vec![
        ModelInfo { id: "sonnet".to_string(), label: "Claude Sonnet (dernier)".to_string() },
        ModelInfo { id: "opus".to_string(), label: "Claude Opus (dernier)".to_string() },
        ModelInfo { id: "haiku".to_string(), label: "Claude Haiku (dernier)".to_string() },
        ModelInfo { id: "fable".to_string(), label: "Claude Fable (dernier)".to_string() },
    ]
}

#[derive(Debug, Deserialize)]
struct CliJsonResult {
    result: String,
    #[serde(default)]
    session_id: Option<String>,
    #[serde(default)]
    usage: Option<CliUsage>,
    #[serde(default)]
    is_error: bool,
}

#[derive(Debug, Deserialize)]
struct CliUsage {
    #[serde(default)]
    input_tokens: u32,
    #[serde(default)]
    output_tokens: u32,
}

/// Seul le dernier message utilisateur est transmis — le reste du contexte
/// vit dans la session CLI elle-même (`--resume`), jamais re-sérialisé
/// côté PinLLM. Élimine du même coup le prompt système `agentLoop.ts`
/// ("Tu es PinLLM...", décrivant les outils PinLLM) qui n'aurait aucun
/// sens pour Claude Code, agent autonome avec ses propres outils.
fn last_user_text(messages: &[ChatMessage]) -> AppResult<String> {
    messages.iter().rev().find(|m| m.role == Role::User).and_then(|m| m.content.clone()).ok_or_else(|| {
        AppError::ProviderResponse("aucun message utilisateur à envoyer à Claude Code".to_string())
    })
}

fn model_alias(model: &str) -> &str {
    if model.trim().is_empty() {
        "sonnet"
    } else {
        model
    }
}

pub async fn chat_completion(
    binary: &str,
    workspace_root: Option<&Path>,
    model: &str,
    messages: &[ChatMessage],
    allow_tools: bool,
    session_id: Option<&str>,
) -> AppResult<ChatResponse> {
    if allow_tools && workspace_root.is_none() {
        // Ne devrait jamais arriver — le frontend impose un workspace avant
        // le mode Work — mais on refuse explicitement plutôt que de laisser
        // Claude Code s'exécuter sans dossier borné (cwd non défini).
        return Err(AppError::NoWorkspace);
    }

    let prompt = last_user_text(messages)?;

    let mut cmd = Command::new(binary);
    cmd.arg("-p").arg(&prompt);
    cmd.arg("--output-format").arg("json");
    cmd.arg("--model").arg(model_alias(model));

    // Le dossier de travail est appliqué indépendamment de `allow_tools` —
    // défense en profondeur : même si la CLI accordait un jour un accès aux
    // outils par défaut malgré `--tools ""`, le process resterait borné au
    // bon dossier plutôt que d'hériter du cwd du process PinLLM lui-même.
    if let Some(root) = workspace_root {
        cmd.arg("--add-dir").arg(root);
        cmd.current_dir(root);
    }

    // IMPORTANT : `--allowedTools` + `--permission-mode` ne gouvernent que
    // les PROMPTS de permission, pas la disponibilité des outils — vérifié
    // empiriquement contre le vrai binaire `claude` avant ce correctif :
    // avec `--allowedTools "" --permission-mode dontAsk`, le modèle a quand
    // même lu un fichier et exécuté une commande shell (aucune permission
    // refusée). Le flag qui contrôle réellement quels outils existent dans
    // la session est `--tools` (`--tools ""` désactive tous les outils,
    // confirmé par `claude --help` et par test direct). Sans lui, le mode
    // Chat (censé n'avoir aucun outil) avait en réalité un accès complet en
    // lecture/écriture/shell, et le mode Work avait accès à l'ensemble des
    // outils par défaut (WebFetch, WebSearch, Task…) plutôt qu'aux six
    // listés ci-dessous.
    if allow_tools {
        cmd.arg("--tools").arg("Read,Write,Edit,Bash,Glob,Grep");
        cmd.arg("--permission-mode").arg("bypassPermissions");
    } else {
        cmd.arg("--tools").arg("");
        cmd.arg("--permission-mode").arg("dontAsk");
    }

    if let Some(id) = session_id {
        cmd.arg("--resume").arg(id);
    }

    cmd.kill_on_drop(true);

    let output = match timeout(Duration::from_secs(TIMEOUT_SECS), cmd.output()).await {
        Ok(res) => res.map_err(|e| {
            AppError::ProviderResponse(format!(
                "impossible de lancer '{binary}' — vérifie que Claude Code est installé et accessible (essaie 'claude --version' dans un terminal) : {e}"
            ))
        })?,
        Err(_) => {
            return Err(AppError::ProviderResponse(format!(
                "Claude Code n'a pas répondu après {TIMEOUT_SECS}s"
            )))
        }
    };

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(AppError::ProviderResponse(format!(
            "Claude Code a échoué (code {:?}) : {}",
            output.status.code(),
            stderr.trim()
        )));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: CliJsonResult = serde_json::from_str(stdout.trim())
        .map_err(|e| AppError::ProviderResponse(format!("réponse Claude Code illisible : {e}")))?;

    if parsed.is_error {
        return Err(AppError::ProviderResponse(parsed.result));
    }

    let usage = parsed.usage.map(|u| Usage { input_tokens: u.input_tokens, output_tokens: u.output_tokens });

    Ok(ChatResponse {
        content: Some(parsed.result),
        tool_calls: Vec::new(),
        stop_reason: "stop".to_string(),
        usage,
        session_id: parsed.session_id,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user_msg(text: &str) -> ChatMessage {
        ChatMessage {
            role: Role::User,
            content: Some(text.to_string()),
            tool_calls: Vec::new(),
            tool_call_id: None,
            tool_name: None,
        }
    }

    fn system_msg(text: &str) -> ChatMessage {
        ChatMessage {
            role: Role::System,
            content: Some(text.to_string()),
            tool_calls: Vec::new(),
            tool_call_id: None,
            tool_name: None,
        }
    }

    #[test]
    fn last_user_text_picks_the_most_recent_user_message() {
        let messages = vec![user_msg("premier"), user_msg("second")];
        assert_eq!(last_user_text(&messages).unwrap(), "second");
    }

    #[test]
    fn last_user_text_ignores_the_system_prompt() {
        let messages = vec![system_msg("Tu es PinLLM..."), user_msg("bonjour")];
        assert_eq!(last_user_text(&messages).unwrap(), "bonjour");
    }

    #[test]
    fn last_user_text_errors_without_any_user_message() {
        let messages = vec![system_msg("Tu es PinLLM...")];
        assert!(last_user_text(&messages).is_err());
    }

    #[test]
    fn model_alias_defaults_to_sonnet_when_empty() {
        assert_eq!(model_alias(""), "sonnet");
        assert_eq!(model_alias("opus"), "opus");
    }

    #[test]
    fn parses_a_successful_cli_json_result() {
        let raw = r#"{"result":"bonjour","session_id":"abc123","usage":{"input_tokens":10,"output_tokens":5},"is_error":false}"#;
        let parsed: CliJsonResult = serde_json::from_str(raw).unwrap();
        assert_eq!(parsed.result, "bonjour");
        assert_eq!(parsed.session_id.as_deref(), Some("abc123"));
        assert_eq!(parsed.usage.unwrap().input_tokens, 10);
        assert!(!parsed.is_error);
    }

    #[test]
    fn parses_a_minimal_cli_json_result_without_optional_fields() {
        let raw = r#"{"result":"bonjour"}"#;
        let parsed: CliJsonResult = serde_json::from_str(raw).unwrap();
        assert_eq!(parsed.result, "bonjour");
        assert!(parsed.session_id.is_none());
        assert!(parsed.usage.is_none());
        assert!(!parsed.is_error);
    }
}
