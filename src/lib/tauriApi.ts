import { invoke } from "@tauri-apps/api/core";
import { getVersion } from "@tauri-apps/api/app";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";

import type {
  AppSettings,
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
  ScheduledTask,
  TokRouterEntitlements,
  TokRouterToolPermission,
  UsageStats,
  WorkspaceInfo,
  WriteResult,
} from "@/types";
import type { PinLLMApi } from "./api";

export const tauriApi: PinLLMApi = {
  async pickWorkspaceDialog() {
    const selection = await open({
      directory: true,
      multiple: false,
      title: "Choisir le dossier de travail",
    });
    return typeof selection === "string" ? selection : null;
  },

  setWorkspace: (path) => invoke<WorkspaceInfo>("set_workspace", { path }),
  getWorkspace: () => invoke<WorkspaceInfo | null>("get_workspace"),
  getLastWorkspacePath: () => invoke<string | null>("get_last_workspace_path"),

  readFile: (path) => invoke<FileContent>("read_file", { path }),
  readFileRange: (path, startLine, endLine) =>
    invoke<FileContent>("read_file_range", { path, startLine, endLine }),
  searchText: (query, path, maxResults) => invoke<SearchMatch[]>("search_text", { query, path, maxResults }),
  listDir: (path) => invoke<DirEntryInfo[]>("list_dir", { path }),
  createFile: (path, content) => invoke<WriteResult>("create_file", { path, content }),
  editFile: (path, search, replace, replaceAll) =>
    invoke<WriteResult>("edit_file", { path, search, replace, replaceAll: replaceAll ?? false }),
  applyPatchFile: (path, edits) => invoke<WriteResult>("apply_patch_file", { path, edits }),
  movePath: (from, to) => invoke<PathActionResult>("move_path", { from, to }),
  deletePath: (path) => invoke<PathActionResult>("delete_path", { path }),

  getHistory: () => invoke<HistoryEntry[]>("get_history"),
  undoAction: (id) => invoke<void>("undo_action", { id }),

  executeCommand: (command) => invoke<CommandResult>("execute_command", { command }),
  gitStatus: () => invoke<GitResult>("git_status"),
  gitDiff: (staged) => invoke<GitResult>("git_diff", { staged }),
  gitCommit: (message) => invoke<GitResult>("git_commit", { message }),

  saveApiKey: (provider, key) => invoke<void>("save_api_key", { provider, key }),
  deleteApiKey: (provider) => invoke<void>("delete_api_key", { provider }),
  listApiKeyStatus: () => invoke<ProviderKeyStatus[]>("list_api_key_status"),

  listProviders: () => invoke<ProviderInfo[]>("list_providers"),
  setProviderBaseUrl: (provider, baseUrl) =>
    invoke<ProviderInfo>("set_provider_base_url", { provider, baseUrl }),
  listModels: (provider) => invoke<ModelInfo[]>("list_models", { provider }),
  listAvailableModels: () => invoke<ModelInfo[]>("list_available_models"),
  routeModel: (request) => invoke<RoutingDecision>("route_model", { request }),
  connectProviderOAuth: (provider) => invoke<void>("connect_provider_oauth", { provider }),
  openProviderLink: (provider, link) => invoke<void>("open_provider_link", { provider, link }),

  chatCompletion: (provider, model, messages, tools, temperature, requestId = crypto.randomUUID()) =>
    invoke<ChatResponse>("chat_completion", { provider, model, messages, tools, temperature, requestId }),
  cancelChatCompletion: (requestId) => invoke<void>("cancel_chat_completion", { requestId }),
  async chatCompletionStream(provider, model, messages, temperature, requestId, onDelta) {
    const unlisten = await listen<{ requestId: string; delta: string }>("chat-delta", (event) => {
      if (event.payload.requestId === requestId) onDelta(event.payload.delta);
    });
    try {
      return await invoke<ChatResponse>("chat_completion_stream", {
        provider,
        model,
        messages,
        temperature,
        requestId,
      });
    } finally {
      unlisten();
    }
  },

  recordActionStat: (kind, status) => invoke<void>("record_action_stat", { kind, status }),
  recordRoutingOutcome: (baselineCostUsd, actualCostUsd) =>
    invoke<void>("record_routing_outcome", { baselineCostUsd, actualCostUsd }),
  getUsageStats: (days) => invoke<UsageStats>("get_usage_stats", { days }),
  resetUsageStats: () => invoke<void>("reset_usage_stats"),

  getSettings: () => invoke<AppSettings>("get_settings"),
  saveSettings: (settings) => invoke<void>("save_settings", { settings }),

  activateLicense: (key) => invoke<LicenseStatus>("activate_license", { key }),
  getLicenseStatus: () => invoke<LicenseStatus>("get_license_status"),
  deactivateLicense: () => invoke<void>("deactivate_license"),
  getTokRouterEntitlements: () => invoke<TokRouterEntitlements>("get_tokrouter_entitlements"),
  getTokRouterToolPermission: (action) =>
    invoke<TokRouterToolPermission>("get_tokrouter_tool_permission", { action }),

  getAppVersion: () => getVersion(),

  listConversations: () => invoke<ConversationSummary[]>("list_conversations"),
  getConversation: (id) => invoke<Conversation>("get_conversation", { id }),
  saveConversation: (conversation) => invoke<void>("save_conversation", { args: conversation }),
  deleteConversation: (id) => invoke<void>("delete_conversation", { id }),

  getSoul: () => invoke<Soul>("get_soul"),
  saveSoul: (chat, work) => invoke<void>("save_soul", { chat, work }),
  exportUserData: () => invoke<string>("export_user_data"),
  importUserData: (payload) => invoke<void>("import_user_data", { payload }),
  clearUserData: () => invoke<void>("clear_user_data"),
  getMemory: () => invoke<string>("get_memory"),
  saveMemory: (content) => invoke<void>("save_memory", { content }),
  getProductData: () => invoke<ProductData>("get_product_data"),
  saveProductData: (data) => invoke<void>("save_product_data", { data }),
  listPluginTools: () => invoke<PluginToolInfo[]>("list_plugin_tools"),
  executePluginTool: (name, args) => invoke<PluginExecutionResult>("execute_plugin_tool", { name, args }),
  openPluginsDirectory: () => invoke<void>("open_plugins_directory"),
  listTasks: () => invoke<ScheduledTask[]>("list_tasks"),
  saveTask: (task) => invoke<void>("save_task", { task }),
  deleteTask: (id) => invoke<void>("delete_task", { id }),
  runTaskNow: (id) => invoke<string>("run_task_now", { id }),
};
