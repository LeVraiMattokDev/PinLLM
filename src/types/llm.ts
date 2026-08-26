// Miroir TypeScript de src-tauri/src/llm/types.rs — garder synchronisé.
// Tout le JSON échangé avec le backend Rust est en camelCase (voir le
// commentaire dans types.rs sur pourquoi ce n'est pas automatique).

export type Role = "system" | "user" | "assistant" | "tool";

export interface ToolCall {
  id: string;
  name: string;
  arguments: Record<string, unknown>;
}

export interface ChatMessage {
  role: Role;
  content?: string;
  toolCalls?: ToolCall[];
  /** Requis quand role === "tool". */
  toolCallId?: string;
  /** Requis quand role === "tool" — voir le commentaire sur ce champ côté Rust (Gemini en a besoin). */
  toolName?: string;
}

export interface ToolSpec {
  name: string;
  description: string;
  /** JSON Schema (objet) des paramètres, tel qu'attendu par les providers. */
  parameters: Record<string, unknown>;
}

export interface Usage {
  inputTokens: number;
  outputTokens: number;
}

export type StopReason = "stop" | "tool_calls" | "length" | "other";

export interface ChatResponse {
  content?: string;
  toolCalls: ToolCall[];
  stopReason: StopReason;
  usage?: Usage;
  /** Uniquement renseigné par le fournisseur "Claude Code (claude -p)" — voir agentLoop.ts. */
  sessionId?: string;
}

export interface ModelInfo {
  id: string;
  label: string;
}

// Miroir de src-tauri/src/llm/providers.rs — le registre lui-même (quels
// providers existent, avec quelle URL/authentification) vit uniquement côté
// Rust ; le frontend le récupère via `list_providers` plutôt que de le
// dupliquer ici (une seule source de vérité, voir commands/providers.rs).
export type ProviderKind = "openAiCompatible" | "anthropic" | "gemini" | "claudeCli";

export interface ProviderInfo {
  id: string;
  name: string;
  kind: ProviderKind;
  baseUrl: string;
  baseUrlConfigurable: boolean;
  apiKeyRequired: boolean;
  oauthAvailable: boolean;
  docsUrl: string;
}
