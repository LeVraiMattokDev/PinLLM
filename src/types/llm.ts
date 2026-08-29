// Miroir TypeScript de src-tauri/src/llm/types.rs — garder synchronisé.
// Tout le JSON échangé avec le backend Rust est en camelCase (voir le
// commentaire dans types.rs sur pourquoi ce n'est pas automatique).

export type Role = "system" | "user" | "assistant" | "tool";

export interface Attachment {
  id: string;
  name: string;
  mimeType: string;
  /** Contenu base64 sans prefixe data:. */
  data: string;
  size: number;
}

export interface ToolCall {
  id: string;
  name: string;
  arguments: Record<string, unknown>;
  /**
   * Uniquement renseigné par Gemini (modèles "thinking", Gemini 3+) — jeton
   * opaque à renvoyer tel quel au tour suivant (voir llm/gemini.rs). Le
   * frontend ne le lit ni ne l'interprète jamais, seulement le transporte :
   * il vit dans `store.messages` et repart avec l'historique complet au
   * prochain appel `chat_completion`.
   */
  thoughtSignature?: string;
}

export interface ChatMessage {
  role: Role;
  content?: string;
  attachments?: Attachment[];
  /** Etiquette d'origine pour les comparaisons et le routing. */
  sourceLabel?: string;
  toolCalls?: ToolCall[];
  /** Requis quand role === "tool". */
  toolCallId?: string;
  /** Requis quand role === "tool" — voir le commentaire sur ce champ côté Rust (Gemini en a besoin). */
  toolName?: string;
  /**
   * Raisonnement/"thinking" du modèle pour ce message (voir ChatResponse.reasoning)
   * — copié ici pour l'affichage uniquement (repli/dépli, MessageBubble.tsx).
   * Champ purement frontend : `ChatMessage` côté Rust ne le connaît pas, il
   * est ignoré sans erreur s'il est renvoyé dans l'historique (jamais lu par
   * `build_contents_and_system`/`build_messages`) — jamais réinjecté comme
   * du raisonnement au tour suivant, volontairement.
   */
  reasoning?: string;
  /**
   * Ce message représente une erreur (échec d'appel LLM, ex. réseau/quota/
   * clé invalide) plutôt qu'une vraie réponse du modèle — purement frontend,
   * comme `reasoning`, jamais lu ni réinjecté côté Rust. Change juste le
   * rendu (MessageBubble.tsx) pour un bloc copiable plutôt qu'une bulle de
   * conversation normale.
   */
  isError?: boolean;
  /** Provenance provider/model et metriques de routing de cette reponse. */
  provenance?: MessageProvenance;
}

export interface MessageProvenance {
  provider: string;
  model: string;
  routed: boolean;
  routingProfile?: string;
  reasons?: string[];
  estimatedCostUsd?: number;
  actualCostUsd?: number;
  inputTokens?: number;
  outputTokens?: number;
  confidence?: number;
  alternatives?: string[];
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
  /**
   * Raisonnement du modèle, distinct de la réponse finale, quand le
   * fournisseur fait cette distinction structurellement (Gemini "thinking",
   * DeepSeek-R1 `reasoning_content`…) — voir llm/gemini.rs et
   * llm/openai_compatible.rs. Jamais mélangé à `content`.
   */
  reasoning?: string;
}

export interface ModelInfo {
  id: string;
  label: string;
  provider?: string;
  inputCostPer1m?: number;
  outputCostPer1m?: number;
  contextWindow?: number;
  supportsVision?: boolean;
  supportsTools?: boolean;
  supportsReasoning?: boolean;
  supportsStructuredOutput?: boolean;
  supportsImages?: boolean;
  supportsAudio?: boolean;
  qualityScore?: number;
  speedScore?: number;
  isLocal?: boolean;
  status?: "available" | "unavailable" | "deprecated" | string;
}

// Miroir de src-tauri/src/llm/providers.rs — le registre lui-même (quels
// providers existent, avec quelle URL/authentification) vit uniquement côté
// Rust ; le frontend le récupère via `list_providers` plutôt que de le
// dupliquer ici (une seule source de vérité, voir commands/providers.rs).
export type ProviderKind = "openAiCompatible" | "anthropic" | "gemini" | "codex";

export interface ProviderInfo {
  id: string;
  name: string;
  kind: ProviderKind;
  baseUrl: string;
  baseUrlConfigurable: boolean;
  apiKeyRequired: boolean;
  oauthAvailable: boolean;
  docsUrl: string;
  /** Un bouton "Obtenir une clé" distinct de "Documentation" a-t-il un sens ? Voir api.openProviderLink. */
  hasSignupUrl: boolean;
  /** Description courte d'un quota gratuit permanent, si ce fournisseur en propose un. */
  freeTierNote?: string;
}
