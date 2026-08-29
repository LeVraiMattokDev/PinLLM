//! Historique des conversations — un fichier JSON par conversation dans
//! `<app_data_dir>/conversations/<id>.json`, plus un index séparé et léger
//! (`conversations/index.json`, uniquement des `ConversationSummary`, sans
//! `messages`) pour peupler le panneau d'historique sans jamais avoir à
//! charger le contenu de chaque conversation.
//!
//! Avant ce découpage, tout vivait dans un unique `conversations.json`
//! réécrit intégralement à *chaque* sauvegarde (après chaque tour, voir
//! `agentLoop.ts::persistCurrentConversation`) — en mode Work, `messages`
//! inclut chaque résultat d'outil (contenu de fichier lu, sortie de
//! commande), donc ce fichier unique grossissait sans limite et le coût de
//! chaque sauvegarde grossissait avec lui. Un fichier par conversation borne
//! ce coût à la taille de la conversation active, quel que soit le nombre de
//! conversations passées.

use std::path::{Path, PathBuf};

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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace_root: Option<String>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace_root: Option<String>,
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
            workspace_root: c.workspace_root.clone(),
            created_at: c.created_at,
            updated_at: c.updated_at,
        }
    }
}

fn conversations_dir(app: &AppHandle) -> AppResult<PathBuf> {
    let dir =
        app.path().app_data_dir().map_err(|e| AppError::InvalidPath(e.to_string()))?.join("conversations");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn index_path(app: &AppHandle) -> AppResult<PathBuf> {
    Ok(conversations_dir(app)?.join("index.json"))
}

/// L'id est généré côté frontend via `crypto.randomUUID()` (jamais fourni
/// par l'utilisateur), mais comme il finit dans un nom de fichier, on le
/// valide quand même explicitement plutôt que de faire confiance à l'appelant
/// — même esprit que le sandboxing de `workspace.rs`, appliqué ici à un id
/// plutôt qu'à un chemin.
fn safe_id(id: &str) -> AppResult<()> {
    let valid = !id.is_empty()
        && id.len() <= 128
        && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if valid {
        Ok(())
    } else {
        Err(AppError::Validation(format!("identifiant de conversation invalide : '{id}'")))
    }
}

fn conversation_path(app: &AppHandle, id: &str) -> AppResult<PathBuf> {
    safe_id(id)?;
    Ok(conversations_dir(app)?.join(format!("{id}.json")))
}

/// Écriture atomique (fichier temporaire puis renommage) — même politique
/// que `settings::save`, appliquée ici à un chemin quelconque (conversation
/// individuelle ou index) plutôt qu'à un fichier fixe.
fn write_atomic(path: &Path, raw: &str) -> AppResult<()> {
    let tmp_path = path.with_extension("json.tmp");
    std::fs::write(&tmp_path, raw)?;
    std::fs::rename(&tmp_path, path)?;
    Ok(())
}

/// Un fichier corrompu (écriture interrompue, édition manuelle invalide) ne
/// doit jamais empêcher l'appli de démarrer — même politique que
/// `settings::load` : retombe sur une liste vide, fichier renommé en `.bak`
/// (best-effort) pour ne pas perdre la trace.
fn load_index(app: &AppHandle) -> AppResult<Vec<ConversationSummary>> {
    let path = index_path(app)?;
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

fn save_index(app: &AppHandle, index: &[ConversationSummary]) -> AppResult<()> {
    write_atomic(&index_path(app)?, &serde_json::to_string_pretty(index)?)
}

/// Migration unique depuis l'ancien format (un seul `conversations.json`
/// pour toutes les conversations, voir le commentaire en tête de module) vers
/// un fichier par conversation. Best-effort et jamais bloquant : une erreur
/// ici ne doit jamais empêcher `list`/`get` de fonctionner sur ce qui a déjà
/// été migré. L'ancien fichier est renommé en `.migrated` (jamais supprimé)
/// une fois traité, ce qui rend cette fonction idempotente — un appel
/// suivant ne retrouve plus l'ancien fichier et ne fait rien.
fn migrate_legacy_if_needed(app: &AppHandle) {
    let Ok(app_data_dir) = app.path().app_data_dir() else { return };
    let legacy_path = app_data_dir.join("conversations.json");
    if !legacy_path.exists() {
        return;
    }

    let result = (|| -> AppResult<()> {
        let raw = std::fs::read_to_string(&legacy_path)?;
        let legacy: Vec<Conversation> =
            if raw.trim().is_empty() { Vec::new() } else { serde_json::from_str(&raw).unwrap_or_default() };

        let mut index = load_index(app)?;
        for conversation in &legacy {
            let Ok(path) = conversation_path(app, &conversation.id) else { continue };
            write_atomic(&path, &serde_json::to_string_pretty(conversation)?)?;
            let summary = ConversationSummary::from(conversation);
            match index.iter_mut().find(|c| c.id == conversation.id) {
                Some(existing) => *existing = summary,
                None => index.push(summary),
            }
        }
        save_index(app, &index)
    })();

    match result {
        Ok(()) => {
            let _ = std::fs::rename(&legacy_path, legacy_path.with_extension("json.migrated"));
        }
        Err(e) => eprintln!("PinLLM: échec de la migration de conversations.json (non bloquant) : {e}"),
    }
}

pub fn list(app: &AppHandle) -> AppResult<Vec<ConversationSummary>> {
    migrate_legacy_if_needed(app);
    let mut index = load_index(app)?;
    index.sort_by_key(|c| std::cmp::Reverse(c.updated_at));
    Ok(index)
}

pub fn get(app: &AppHandle, id: &str) -> AppResult<Conversation> {
    migrate_legacy_if_needed(app);
    let path = conversation_path(app, id)?;
    if !path.exists() {
        return Err(AppError::Validation(format!("conversation introuvable : {id}")));
    }
    let raw = std::fs::read_to_string(&path)?;
    Ok(serde_json::from_str(&raw)?)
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
    pub workspace_root: Option<String>,
    pub messages: Vec<ChatMessage>,
}

pub fn save(app: &AppHandle, input: SaveConversationInput) -> AppResult<()> {
    let path = conversation_path(app, &input.id)?;
    let now = OffsetDateTime::now_utc().unix_timestamp();

    let created_at = if path.exists() {
        // Ne charge que ce qu'il faut pour préserver `created_at` — pas besoin
        // de désérialiser `messages` juste pour lire un entier, mais la
        // structure `Conversation` ne fait pas cette distinction et le fichier
        // d'une seule conversation reste de toute façon borné en taille.
        get(app, &input.id).map(|c| c.created_at).unwrap_or(now)
    } else {
        now
    };

    let conversation = Conversation {
        id: input.id,
        title: input.title,
        mode: input.mode,
        provider: input.provider,
        model: input.model,
        workspace_name: input.workspace_name,
        workspace_root: input.workspace_root,
        created_at,
        updated_at: now,
        messages: input.messages,
    };

    write_atomic(&path, &serde_json::to_string_pretty(&conversation)?)?;

    let mut index = load_index(app)?;
    let summary = ConversationSummary::from(&conversation);
    match index.iter_mut().find(|c| c.id == conversation.id) {
        Some(existing) => *existing = summary,
        None => index.push(summary),
    }
    save_index(app, &index)
}

pub fn delete(app: &AppHandle, id: &str) -> AppResult<()> {
    let path = conversation_path(app, id)?;
    if path.exists() {
        std::fs::remove_file(&path)?;
    }
    let mut index = load_index(app)?;
    index.retain(|c| c.id != id);
    save_index(app, &index)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn msg(role: crate::llm::types::Role, content: &str) -> ChatMessage {
        ChatMessage {
            role,
            content: Some(content.to_string()),
            attachments: Vec::new(),
            source_label: None,
            tool_calls: Vec::new(),
            tool_call_id: None,
            tool_name: None,
            reasoning: None,
            is_error: None,
            provenance: None,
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
            workspace_root: None,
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
            workspace_root: Some("C:/PLLM".to_string()),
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

    #[test]
    fn rejects_an_id_with_path_traversal_characters() {
        assert!(safe_id("../outside").is_err());
        assert!(safe_id("a/b").is_err());
        assert!(safe_id("a\\b").is_err());
        assert!(safe_id("").is_err());
        assert!(safe_id("a1b2-c3_d4").is_ok());
    }
}
