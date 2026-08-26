use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: serde_json::Value,
}

/// Message générique, indépendant du provider. Un message assistant peut
/// porter à la fois du texte et des appels d'outils (comme chez OpenAI) ;
/// on aplatit/reconstruit vers/depuis le format natif de chaque provider à
/// chaque appel (aucun état spécifique-provider n'est conservé côté frontend).
///
/// `rename_all = "camelCase"` sur tous les types de ce fichier : c'est le
/// contrat JSON échangé avec le frontend TypeScript (voir src/types/llm.ts).
/// Seul le nom des *commandes* Tauri est camelCase par défaut côté IPC ; le
/// contenu des structs imbriquées ne l'est PAS automatiquement, d'où cet
/// attribut explicite pour éviter tout décalage snake_case/camelCase.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub role: Role,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_calls: Vec<ToolCall>,
    /// Requis quand `role == Tool` : id du tool_call auquel ce résultat répond.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    /// Requis quand `role == Tool` : nom de l'outil appelé. La corrélation
    /// OpenAI/Anthropic se fait uniquement par id, mais Gemini attend aussi
    /// le nom dans sa part `functionResponse` (voir `llm::gemini`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    /// JSON Schema des paramètres (objet), tel qu'attendu par OpenAI/Anthropic.
    pub parameters: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Usage {
    pub input_tokens: u32,
    pub output_tokens: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelInfo {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(default)]
    pub tool_calls: Vec<ToolCall>,
    /// "stop" | "tool_calls" | "length" | "other"
    pub stop_reason: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<Usage>,
    /// Uniquement renseigné par le fournisseur "Claude Code (claude -p)"
    /// (`llm::claude_cli`) — identifiant de session CLI à renvoyer via
    /// `--resume` au tour suivant, pour que Claude Code garde son propre
    /// contexte sans que PinLLM ait à le reconstituer. `None` pour tous les
    /// autres fournisseurs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
}
