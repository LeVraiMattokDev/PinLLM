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
#[serde(rename_all = "camelCase")]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: serde_json::Value,
    /// Opaque, uniquement renseigné par `llm::gemini` (modèles "thinking",
    /// Gemini 3+) — Google exige de renvoyer tel quel ce jeton au tour
    /// suivant sur le *premier* appel de fonction d'un tour, sinon l'appel
    /// suivant échoue en 400 ("Function call is missing a thought_signature").
    /// `None` pour tous les autres fournisseurs, qui n'ont pas ce concept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thought_signature: Option<String>,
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
    /// Purement pour l'affichage (repli/dépli "Réflexion du modèle", voir
    /// MessageBubble.tsx) — jamais réinjecté comme du raisonnement au tour
    /// suivant par aucun des `build_messages`/`build_system_and_messages`/
    /// `build_contents_and_system` des clients LLM. N'existait pas ici avant
    /// ce correctif, donc `save_conversation` le jetait silencieusement à
    /// chaque sauvegarde : recharger une conversation faisait disparaître
    /// les panneaux de réflexion déjà affichés.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<String>,
    /// Marque un message assistant comme une erreur de communication (voir
    /// CopyableError.tsx) plutôt qu'une vraie réponse du modèle. Comme
    /// `reasoning`, n'existait pas ici avant ce correctif : recharger une
    /// conversation faisait revenir une erreur affichée comme un message
    /// assistant normal, à la fois visuellement (plus de bloc d'erreur) et
    /// fonctionnellement (renvoyée au modèle comme si l'assistant l'avait
    /// vraiment dit — voir le filtre dans chaque `build_*` des clients LLM).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_error: Option<bool>,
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
    /// Raisonnement/"thinking" du modèle, quand le fournisseur le distingue
    /// structurellement de sa réponse finale (Gemini : parts marquées
    /// `thought: true` ; Anthropic : blocks `thinking` ; DeepSeek et
    /// assimilés : `message.reasoning_content`) — jamais mélangé à `content`,
    /// affiché séparément côté frontend (repli/dépli), jamais renvoyé dans
    /// l'historique au tour suivant (voir agentLoop.ts). `None` si le
    /// fournisseur ne fait pas cette distinction ou si le modèle ne "pense"
    /// pas pour cette réponse.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<String>,
}
