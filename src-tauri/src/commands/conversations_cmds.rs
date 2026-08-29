use serde::Deserialize;
use tauri::AppHandle;

use crate::conversations::{self, Conversation, ConversationSummary, SaveConversationInput};
use crate::error::AppResult;
use crate::llm::ChatMessage;

use super::require_license;

#[tauri::command]
pub fn list_conversations(app: AppHandle) -> AppResult<Vec<ConversationSummary>> {
    conversations::list(&app)
}

#[tauri::command]
pub fn get_conversation(app: AppHandle, id: String) -> AppResult<Conversation> {
    conversations::get(&app, &id)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveConversationArgs {
    pub id: String,
    pub title: String,
    pub mode: String,
    pub provider: String,
    pub model: String,
    #[serde(default)]
    pub workspace_name: Option<String>,
    #[serde(default)]
    pub workspace_root: Option<String>,
    pub messages: Vec<ChatMessage>,
}

/// Sauvegarde (créée ou mise à jour) la conversation active — appelée par le
/// frontend après chaque tour (voir `agentLoop.ts`). Gardée derrière la même
/// licence que `chat_completion` : sans licence valide, aucune conversation
/// n'existe de toute façon (voir `require_license`).
#[tauri::command]
pub fn save_conversation(
    app: AppHandle,
    state: tauri::State<'_, crate::state::AppState>,
    args: SaveConversationArgs,
) -> AppResult<()> {
    require_license(&state)?;
    conversations::save(
        &app,
        SaveConversationInput {
            id: args.id,
            title: args.title,
            mode: args.mode,
            provider: args.provider,
            model: args.model,
            workspace_name: args.workspace_name,
            workspace_root: args.workspace_root,
            messages: args.messages,
        },
    )
}

#[tauri::command]
pub fn delete_conversation(app: AppHandle, id: String) -> AppResult<()> {
    conversations::delete(&app, &id)
}
