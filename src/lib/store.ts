import { create } from "zustand";

import type {
  ActionLogEntry,
  AgentMode,
  AppSettings,
  ChatMessage,
  LicenseStatus,
  ModelInfo,
  PendingConfirmation,
  ProviderInfo,
  ProviderKeyStatus,
  WorkspaceInfo,
} from "@/types";
import { DEFAULT_APP_SETTINGS } from "@/types";

interface PinLLMState {
  workspace: WorkspaceInfo | null;
  workspaceLoading: boolean;

  providers: ProviderInfo[];
  provider: string;
  apiKeyStatus: ProviderKeyStatus[];

  models: ModelInfo[];
  modelsLoading: boolean;
  modelsError: string | null;
  model: string;

  mode: AgentMode;

  messages: ChatMessage[];
  actionLog: ActionLogEntry[];
  agentRunning: boolean;
  /** Continuité de session CLI pour "Claude Code (claude -p)" — voir agentLoop.ts. */
  claudeSessionId: string | null;

  pendingConfirmation: PendingConfirmation | null;

  settingsOpen: boolean;
  statsOpen: boolean;

  license: LicenseStatus;
  licenseLoading: boolean;

  settings: AppSettings;

  setWorkspace: (w: WorkspaceInfo | null) => void;
  setWorkspaceLoading: (loading: boolean) => void;

  setProviders: (list: ProviderInfo[]) => void;
  setProvider: (id: string) => void;
  setApiKeyStatus: (s: ProviderKeyStatus[]) => void;

  setModels: (list: ModelInfo[]) => void;
  setModelsLoading: (loading: boolean) => void;
  setModelsError: (error: string | null) => void;
  setModel: (id: string) => void;

  setMode: (mode: AgentMode) => void;

  addMessage: (m: ChatMessage) => void;
  clearConversation: () => void;

  setClaudeSessionId: (id: string | null) => void;

  addActionLogEntry: (e: ActionLogEntry) => void;
  updateActionLogEntry: (id: string, patch: Partial<ActionLogEntry>) => void;

  setAgentRunning: (running: boolean) => void;
  setPendingConfirmation: (pc: PendingConfirmation | null) => void;

  setSettingsOpen: (open: boolean) => void;
  setStatsOpen: (open: boolean) => void;

  setLicense: (l: LicenseStatus) => void;
  setLicenseLoading: (loading: boolean) => void;

  setSettings: (s: AppSettings) => void;
}

export const usePinLLMStore = create<PinLLMState>((set) => ({
  workspace: null,
  workspaceLoading: true,

  providers: [],
  provider: "",
  apiKeyStatus: [],

  models: [],
  modelsLoading: false,
  modelsError: null,
  model: "",

  mode: "work",

  messages: [],
  actionLog: [],
  agentRunning: false,
  claudeSessionId: null,

  pendingConfirmation: null,

  settingsOpen: false,
  statsOpen: false,

  license: { state: "none" },
  licenseLoading: true,

  settings: DEFAULT_APP_SETTINGS,

  setWorkspace: (w) => set({ workspace: w }),
  setWorkspaceLoading: (loading) => set({ workspaceLoading: loading }),

  setProviders: (list) =>
    set((state) => ({
      providers: list,
      provider: state.provider || list[0]?.id || "",
    })),
  // claudeSessionId est purgé ici : c'est un identifiant de session propre à
  // la CLI Claude Code (--resume) — changer de fournisseur en cours de
  // conversation ne doit jamais faire "reprendre" une session Claude Code
  // devenue obsolète/hors contexte au prochain retour sur ce fournisseur.
  setProvider: (id) => set({ provider: id, model: "", models: [], modelsError: null, claudeSessionId: null }),
  setApiKeyStatus: (s) => set({ apiKeyStatus: s }),

  setModels: (list) => set({ models: list }),
  setModelsLoading: (loading) => set({ modelsLoading: loading }),
  setModelsError: (error) => set({ modelsError: error }),
  setModel: (id) => set({ model: id }),

  setMode: (mode) => set({ mode }),

  addMessage: (m) => set((state) => ({ messages: [...state.messages, m] })),
  clearConversation: () => set({ messages: [], actionLog: [], claudeSessionId: null }),

  setClaudeSessionId: (id) => set({ claudeSessionId: id }),

  addActionLogEntry: (e) => set((state) => ({ actionLog: [...state.actionLog, e] })),
  updateActionLogEntry: (id, patch) =>
    set((state) => ({
      actionLog: state.actionLog.map((entry) => (entry.id === id ? { ...entry, ...patch } : entry)),
    })),

  setAgentRunning: (running) => set({ agentRunning: running }),
  // Ferme Paramètres/Statistiques dès qu'une confirmation devient en
  // attente : les trois modales partagent le même z-index (voir global.css),
  // donc un panneau déjà ouvert cacherait sinon la confirmation derrière lui
  // — l'agent semblerait bloqué sans qu'aucune raison ne soit visible.
  setPendingConfirmation: (pc) =>
    set(
      pc ? { pendingConfirmation: pc, settingsOpen: false, statsOpen: false } : { pendingConfirmation: pc }
    ),

  setSettingsOpen: (open) => set({ settingsOpen: open }),
  setStatsOpen: (open) => set({ statsOpen: open }),

  setLicense: (l) => set({ license: l }),
  setLicenseLoading: (loading) => set({ licenseLoading: loading }),

  setSettings: (s) => set({ settings: s }),
}));

/** Le provider sélectionné est-il utilisable (clé configurée, ou pas requise) ? */
export function useCurrentProviderReady(): boolean {
  return usePinLLMStore((s) => {
    const def = s.providers.find((p) => p.id === s.provider);
    if (!def) return false;
    return (
      !def.apiKeyRequired || (s.apiKeyStatus.find((k) => k.provider === s.provider)?.configured ?? false)
    );
  });
}
