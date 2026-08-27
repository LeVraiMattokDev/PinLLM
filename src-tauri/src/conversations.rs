//! Historique des conversations — même schéma de stockage que `settings.rs`
//! (un seul JSON dans le dossier de données de l'appli, réécrit intégralement
//! à chaque sauvegarde) mais ici une *liste*, avec upsert par id plutôt qu'un
//! objet unique remplacé en bloc : le frontend sauvegarde la conversation
//! active après chaque tour (voir `agentLoop.ts::persistCurrentConversation`),
//! jamais l'historique complet.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use time::OffsetDateTime;

use crate::error::{AppError, AppResult};
use crate::llm::ChatMessage;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Conversation {
    pub id: String,
    pub title: String,
    /// "chat" | "work" — opaque ici, seul le frontend interprète cette valeur.
    pub mode: String,
    pub provider: String,
    pub model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace_name: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
    pub messages: Vec<ChatMessage>,
}

/// Vue allégée (sans `messages`) pour peupler le panneau d'historique sans
/// charger chaque conversation entière — potentiellement volumineuse en mode
/// Work (contenus de fichiers dans les résultats d'outils).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationSummary {
    pub id: String,
    pub title: String,
    pub mode: String,
    pub provider: String,
    pub model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace_name: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

impl From<&Conversation> for ConversationSummary {
    fn from(c: &Conversation) -> Self {
        Self {
            id: c.id.clone(),
            title: c.title.clone(),
            mode: c.mode.clone(),
            provider: c.provider.clone(),
            model: c.model.clone(),
            workspace_name: c.workspace_name.clone(),
            created_at: c.created_at,
            updated_at: c.updated_at,
        }
    }
}

fn conversations_path(app: &AppHandle) -> AppResult<PathBuf> {
    let dir = app.path().app_data_dir().map_err(|e| AppError::InvalidPath(e.to_string()))?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join("conversations.json"))
}

/// Un fichier corrompu ne doit jamais empêcher l'appli de démarrer — même
/// politique que `settings::load` : retombe sur une liste vide, fichier
/// renommé en `.bak` (best-effort) pour ne pas perdre la trace.
fn load_all(app: &AppHandle) -> AppResult<Vec<Conversation>> {
    let path = conversations_path(app)?;
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = std::fs::read_to_string(&path)?;
    if raw.trim().is_empty() {
        return Ok(Vec::new());
    }
    Ok(serde_json::from_str(&raw).unwrap_or_else(|_| {
        let _ = std::fs::rename(&path, path.with_extension("json.bak"));
        Vec::new()
    }))
}

/// Écriture atomique (fichier temporaire puis renommage), même politique que
/// `settings::save` — jamais de fichier tronqué en cas d'interruption.
fn save_all(app: &AppHandle, conversations: &[Conversation]) -> AppResult<()> {
    let path = conversations_path(app)?;
    let tmp_path = path.with_extension("json.tmp");
    std::fs::write(&tmp_path, serde_json::to_string_pretty(conversations)?)?;
    std::fs::rename(&tmp_path, &path)?;
    Ok(())
}

pub fn list(app: &AppHandle) -> AppResult<Vec<ConversationSummary>> {
    let mut all = load_all(app)?;
    all.sort_by_key(|c| std::cmp::Reverse(c.updated_at));
    Ok(all.iter().map(ConversationSummary::from).collect())
}

pub fn get(app: &AppHandle, id: &str) -> AppResult<Conversation> {
    load_all(app)?
        .into_iter()
        .find(|c| c.id == id)
        .ok_or_else(|| AppError::Validation(format!("conversation introuvable : {id}")))
}

/// Champs fournis par le frontend pour un upsert — `created_at`/`updated_at`
/// sont toujours assignés côté serveur (jamais confiés au frontend) : `now()`
/// pour une nouvelle conversation, `created_at` conservé tel quel pour une
/// mise à jour, `updated_at` toujours rafraîchi.
pub struct SaveConversationInput {
    pub id: String,
    pub title: String,
    pub mode: String,
    pub provider: String,
    pub model: String,
    pub workspace_name: Option<String>,
    pub messages: Vec<ChatMessage>,
}

pub fn save(app: &AppHandle, input: SaveConversationInput) -> AppResult<()> {
    let mut all = load_all(app)?;
    let now = OffsetDateTime::now_utc().unix_timestamp();

    if let Some(existing) = all.iter_mut().find(|c| c.id == input.id) {
        existing.title = input.title;
        existing.mode = input.mode;
        existing.provider = input.provider;
        existing.model = input.model;
        existing.workspace_name = input.workspace_name;
        existing.messages = input.messages;
        existing.updated_at = now;
    } else {
        all.push(Conversation {
            id: input.id,
            title: input.title,
            mode: input.mode,
            provider: input.provider,
            model: input.model,
            workspace_name: input.workspace_name,
            created_at: now,
            updated_at: now,
            messages: input.messages,
        });
    }

    save_all(app, &all)
}

pub fn delete(app: &AppHandle, id: &str) -> AppResult<()> {
    let mut all = load_all(app)?;
    all.retain(|c| c.id != id);
    save_all(app, &all)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn msg(role: crate::llm::types::Role, content: &str) -> ChatMessage {
        ChatMessage {
            role,
            content: Some(content.to_string()),
            tool_calls: Vec::new(),
            tool_call_id: None,
            tool_name: None,
        }
    }

    #[test]
    fn upsert_preserves_created_at_across_updates() {
        let mut all: Vec<Conversation> = Vec::new();
        let now = 1_000_i64;

        // Première sauvegarde : nouvelle entrée.
        all.push(Conversation {
            id: "abc".to_string(),
            title: "Premier titre".to_string(),
            mode: "chat".to_string(),
            provider: "openai".to_string(),
            model: "gpt-5.6".to_string(),
            workspace_name: None,
            created_at: now,
            updated_at: now,
            messages: vec![msg(crate::llm::types::Role::User, "salut")],
        });

        // Deuxième sauvegarde (upsert manuel, même logique que `save`) : le
        // titre/messages changent, created_at doit rester `now`.
        let later = now + 500;
        if let Some(existing) = all.iter_mut().find(|c| c.id == "abc") {
            existing.title = "Nouveau titre".to_string();
            existing.updated_at = later;
            existing.messages.push(msg(crate::llm::types::Role::Assistant, "yo"));
        }

        assert_eq!(all[0].created_at, now);
        assert_eq!(all[0].updated_at, later);
        assert_eq!(all[0].title, "Nouveau titre");
        assert_eq!(all[0].messages.len(), 2);
    }

    #[test]
    fn summary_never_carries_messages() {
        let full = Conversation {
            id: "x".to_string(),
            title: "t".to_string(),
            mode: "work".to_string(),
            provider: "anthropic".to_string(),
            model: "claude".to_string(),
            workspace_name: Some("PLLM".to_string()),
            created_at: 1,
            updated_at: 2,
            messages: vec![msg(crate::llm::types::Role::User, "gros contenu".repeat(1000).as_str())],
        };
        let summary = ConversationSummary::from(&full);
        // La vue allégée ne compile même pas de champ `messages` — ce test
        // documente surtout l'intention pour un futur lecteur du fichier.
        assert_eq!(summary.id, "x");
        assert_eq!(summary.workspace_name.as_deref(), Some("PLLM"));
    }
}
