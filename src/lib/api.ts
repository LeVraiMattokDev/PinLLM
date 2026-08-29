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
  GitResult,
  LicenseStatus,
  ModelInfo,
  ProductData,
  ProviderInfo,
  PluginExecutionResult,
  PluginToolInfo,
  ProviderKeyStatus,
  PathActionResult,
  SearchMatch,
  Soul,
  RoutingDecision,
  RoutingRequest,
  ScheduledTask,
  TokRouterEntitlements,
  TokRouterToolPermission,
  TextEdit,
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
  readFileRange(path: string, startLine: number, endLine: number): Promise<FileContent>;
  searchText(query: string, path?: string, maxResults?: number): Promise<SearchMatch[]>;
  listDir(path?: string): Promise<DirEntryInfo[]>;
  createFile(path: string, content: string): Promise<WriteResult>;
  editFile(path: string, search: string, replace: string, replaceAll?: boolean): Promise<WriteResult>;
  applyPatchFile(path: string, edits: TextEdit[]): Promise<WriteResult>;
  movePath(from: string, to: string): Promise<PathActionResult>;
  deletePath(path: string): Promise<PathActionResult>;

  getHistory(): Promise<HistoryEntry[]>;
  undoAction(id: string): Promise<void>;

  executeCommand(command: string): Promise<CommandResult>;
  gitStatus(): Promise<GitResult>;
  gitDiff(staged?: boolean): Promise<GitResult>;
  gitCommit(message: string): Promise<GitResult>;

  saveApiKey(provider: string, key: string): Promise<void>;
  deleteApiKey(provider: string): Promise<void>;
  listApiKeyStatus(): Promise<ProviderKeyStatus[]>;

  listProviders(): Promise<ProviderInfo[]>;
  setProviderBaseUrl(provider: string, baseUrl: string): Promise<ProviderInfo>;
  listModels(provider: string): Promise<ModelInfo[]>;
  listAvailableModels(): Promise<ModelInfo[]>;
  routeModel(request: RoutingRequest): Promise<RoutingDecision>;
  connectProviderOAuth(provider: string): Promise<void>;
  /** Ouvre le navigateur système sur la doc ou la page d'inscription du fournisseur (URL résolue côté Rust). */
  openProviderLink(provider: string, link: "docs" | "signup"): Promise<void>;

  chatCompletion(
    provider: string,
    model: string,
    messages: ChatMessage[],
    tools: ToolSpec[],
    temperature?: number,
    requestId?: string
  ): Promise<ChatResponse>;
  cancelChatCompletion(requestId: string): Promise<void>;
  chatCompletionStream(
    provider: string,
    model: string,
    messages: ChatMessage[],
    temperature: number | undefined,
    requestId: string,
    onDelta: (delta: string) => void
  ): Promise<ChatResponse>;

  recordActionStat(kind: string, status: string): Promise<void>;
  recordRoutingOutcome(baselineCostUsd: number, actualCostUsd: number): Promise<void>;
  getUsageStats(days: number): Promise<UsageStats>;
  resetUsageStats(): Promise<void>;

  getSettings(): Promise<AppSettings>;
  saveSettings(settings: AppSettings): Promise<void>;

  activateLicense(key: string): Promise<LicenseStatus>;
  getLicenseStatus(): Promise<LicenseStatus>;
  deactivateLicense(): Promise<void>;
  getTokRouterEntitlements(): Promise<TokRouterEntitlements>;
  getTokRouterToolPermission(action: string): Promise<TokRouterToolPermission>;

  getAppVersion(): Promise<string>;

  listConversations(): Promise<ConversationSummary[]>;
  getConversation(id: string): Promise<Conversation>;
  saveConversation(conversation: Conversation): Promise<void>;
  deleteConversation(id: string): Promise<void>;

  getSoul(): Promise<Soul>;
  saveSoul(chat: string, work: string): Promise<void>;

  exportUserData(): Promise<string>;
  importUserData(payload: string): Promise<void>;
  clearUserData(): Promise<void>;
  getMemory(): Promise<string>;
  saveMemory(content: string): Promise<void>;
  getProductData(): Promise<ProductData>;
  saveProductData(data: ProductData): Promise<void>;
  listPluginTools(): Promise<PluginToolInfo[]>;
  executePluginTool(name: string, args: Record<string, unknown>): Promise<PluginExecutionResult>;
  openPluginsDirectory(): Promise<void>;
  listTasks(): Promise<ScheduledTask[]>;
  saveTask(task: ScheduledTask): Promise<void>;
  deleteTask(id: string): Promise<void>;
  runTaskNow(id: string): Promise<string>;
}
