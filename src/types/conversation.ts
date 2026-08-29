// Miroir de src-tauri/src/conversations.rs — garder synchronisé.

import type { AgentMode } from "./agent";
import type { ChatMessage } from "./llm";

export interface ConversationSummary {
  id: string;
  title: string;
  mode: AgentMode;
  provider: string;
  model: string;
  workspaceName?: string;
  workspaceRoot?: string;
  createdAt: number;
  updatedAt: number;
}

export interface Conversation extends ConversationSummary {
  messages: ChatMessage[];
}
