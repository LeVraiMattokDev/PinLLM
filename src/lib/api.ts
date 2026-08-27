import type {
  AppSettings,
  ChatMessage,
  ChatResponse,
  CommandResult,
  Conversation,
  ConversationSummary,
  DirEntryInfo,
  FileContent,
  HistoryEntry,
  LicenseStatus,
  ModelInfo,
  ProviderInfo,
  ProviderKeyStatus,
  Soul,
  ToolSpec,
  UsageStats,
  WorkspaceInfo,
  WriteResult,
} from "@/types";

/**
 * Frontière typée unique vers le backend. Deux implémentations : la vraie
 * (tauriApi.ts, appelle invoke()) et un mock en mémoire (mockBackend.ts) qui
 * prend le relais quand l'app tourne dans un simple onglet de navigateur
 * (npm run dev, sans le shell Tauri) — pratique pour prévisualiser l'UI sans
 * compiler le backend Rust. Voir tauri.ts pour la sélection automatique.
 */
export interface PinLLMApi {
  pickWorkspaceDialog(): Promise<string | null>;
  setWorkspace(path: string): Promise<WorkspaceInfo>;
  getWorkspace(): Promise<WorkspaceInfo | null>;
  getLastWorkspacePath(): Promise<string | null>;

  readFile(path: string): Promise<FileContent>;
  listDir(path?: string): Promise<DirEntryInfo[]>;
  createFile(path: string, content: string): Promise<WriteResult>;
  editFile(path: string, search: string, replace: string, replaceAll?: boolean): Promise<WriteResult>;

  getHistory(): Promise<HistoryEntry[]>;
  undoAction(id: string): Promise<void>;

  executeCommand(command: string): Promise<CommandResult>;

  saveApiKey(provider: string, key: string): Promise<void>;
  deleteApiKey(provider: string): Promise<void>;
  listApiKeyStatus(): Promise<ProviderKeyStatus[]>;

  listProviders(): Promise<ProviderInfo[]>;
  setProviderBaseUrl(provider: string, baseUrl: string, name?: string): Promise<ProviderInfo>;
  listModels(provider: string): Promise<ModelInfo[]>;
  connectProviderOAuth(provider: string): Promise<void>;
  /** Ouvre le navigateur système sur la doc ou la page d'inscription du fournisseur (URL résolue côté Rust). */
  openProviderLink(provider: string, link: "docs" | "signup"): Promise<void>;

  chatCompletion(
    provider: string,
    model: string,
    messages: ChatMessage[],
    tools: ToolSpec[],
    temperature?: number
  ): Promise<ChatResponse>;

  recordActionStat(kind: string, status: string): Promise<void>;
  getUsageStats(days: number): Promise<UsageStats>;
  resetUsageStats(): Promise<void>;

  getSettings(): Promise<AppSettings>;
  saveSettings(settings: AppSettings): Promise<void>;

  activateLicense(key: string): Promise<LicenseStatus>;
  getLicenseStatus(): Promise<LicenseStatus>;
  deactivateLicense(): Promise<void>;

  getAppVersion(): Promise<string>;

  listConversations(): Promise<ConversationSummary[]>;
  getConversation(id: string): Promise<Conversation>;
  saveConversation(conversation: Conversation): Promise<void>;
  deleteConversation(id: string): Promise<void>;

  getSoul(): Promise<Soul>;
  saveSoul(chat: string, work: string): Promise<void>;
}
