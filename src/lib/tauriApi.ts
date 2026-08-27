import { invoke } from "@tauri-apps/api/core";
import { getVersion } from "@tauri-apps/api/app";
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
  LicenseStatus,
  ModelInfo,
  ProviderInfo,
  ProviderKeyStatus,
  Soul,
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
  listDir: (path) => invoke<DirEntryInfo[]>("list_dir", { path }),
  createFile: (path, content) => invoke<WriteResult>("create_file", { path, content }),
  editFile: (path, search, replace, replaceAll) =>
    invoke<WriteResult>("edit_file", { path, search, replace, replaceAll: replaceAll ?? false }),

  getHistory: () => invoke<HistoryEntry[]>("get_history"),
  undoAction: (id) => invoke<void>("undo_action", { id }),

  executeCommand: (command) => invoke<CommandResult>("execute_command", { command }),

  saveApiKey: (provider, key) => invoke<void>("save_api_key", { provider, key }),
  deleteApiKey: (provider) => invoke<void>("delete_api_key", { provider }),
  listApiKeyStatus: () => invoke<ProviderKeyStatus[]>("list_api_key_status"),

  listProviders: () => invoke<ProviderInfo[]>("list_providers"),
  setProviderBaseUrl: (provider, baseUrl, name) =>
    invoke<ProviderInfo>("set_provider_base_url", { provider, baseUrl, name }),
  listModels: (provider) => invoke<ModelInfo[]>("list_models", { provider }),
  connectProviderOAuth: (provider) => invoke<void>("connect_provider_oauth", { provider }),
  openProviderLink: (provider, link) => invoke<void>("open_provider_link", { provider, link }),

  chatCompletion: (provider, model, messages, tools, temperature) =>
    invoke<ChatResponse>("chat_completion", { provider, model, messages, tools, temperature }),

  recordActionStat: (kind, status) => invoke<void>("record_action_stat", { kind, status }),
  getUsageStats: (days) => invoke<UsageStats>("get_usage_stats", { days }),
  resetUsageStats: () => invoke<void>("reset_usage_stats"),

  getSettings: () => invoke<AppSettings>("get_settings"),
  saveSettings: (settings) => invoke<void>("save_settings", { settings }),

  activateLicense: (key) => invoke<LicenseStatus>("activate_license", { key }),
  getLicenseStatus: () => invoke<LicenseStatus>("get_license_status"),
  deactivateLicense: () => invoke<void>("deactivate_license"),

  getAppVersion: () => getVersion(),

  listConversations: () => invoke<ConversationSummary[]>("list_conversations"),
  getConversation: (id) => invoke<Conversation>("get_conversation", { id }),
  saveConversation: (conversation) => invoke<void>("save_conversation", { args: conversation }),
  deleteConversation: (id) => invoke<void>("delete_conversation", { id }),

  getSoul: () => invoke<Soul>("get_soul"),
  saveSoul: (chat, work) => invoke<void>("save_soul", { chat, work }),
};
