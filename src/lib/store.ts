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
  Soul,
  WorkspaceInfo,
} from "@/types";
import { DEFAULT_APP_SETTINGS, EMPTY_SOUL } from "@/types";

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
  /**
   * Demande d'arrêt posée par l'utilisateur (bouton "Arrêter") pendant que
   * `agentRunning` est vrai. Vérifié par agentLoop.ts entre chaque itération
   * de la boucle d'outils et avant chaque appel d'outil — jamais en cours de
   * requête HTTP elle-même (pas d'annulation réseau réelle, voir le
   * commentaire sur le timeout dans state.rs côté Rust). Remis à `false` à
   * chaque nouveau message envoyé (voir `setAgentRunning`).
   */
  stopRequested: boolean;
  /** `null` = conversation pas encore sauvegardée (aucun message envoyé depuis "Nouvelle conversation"). */
  conversationId: string | null;

  pendingConfirmation: PendingConfirmation | null;

  settingsOpen: boolean;
  statsOpen: boolean;
  historyOpen: boolean;

  license: LicenseStatus;
  licenseLoading: boolean;

  settings: AppSettings;
  /** Personnalisation soul.md (voir Paramètres > Personnalité), chargée une fois au démarrage. */
  soul: Soul;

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
  /** Remplace l'historique complet (chargement d'une conversation sauvegardée) — jamais un ajout. */
  setMessages: (messages: ChatMessage[]) => void;
  clearConversation: () => void;
  setConversationId: (id: string | null) => void;

  addActionLogEntry: (e: ActionLogEntry) => void;
  updateActionLogEntry: (id: string, patch: Partial<ActionLogEntry>) => void;
  setActionLog: (entries: ActionLogEntry[]) => void;

  setAgentRunning: (running: boolean) => void;
  requestStop: () => void;
  setPendingConfirmation: (pc: PendingConfirmation | null) => void;

  setSettingsOpen: (open: boolean) => void;
  setStatsOpen: (open: boolean) => void;
  setHistoryOpen: (open: boolean) => void;

  setLicense: (l: LicenseStatus) => void;
  setLicenseLoading: (loading: boolean) => void;

  setSettings: (s: AppSettings) => void;
  setSoul: (soul: Soul) => void;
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
  stopRequested: false,
  conversationId: null,

  pendingConfirmation: null,

  settingsOpen: false,
  statsOpen: false,
  historyOpen: false,

  license: { state: "none" },
  licenseLoading: true,

  settings: DEFAULT_APP_SETTINGS,
  soul: EMPTY_SOUL,

  setWorkspace: (w) => set({ workspace: w }),
  setWorkspaceLoading: (loading) => set({ workspaceLoading: loading }),

  setProviders: (list) =>
    set((state) => ({
      providers: list,
      provider: state.provider || list[0]?.id || "",
    })),
  setProvider: (id) => set({ provider: id, model: "", models: [], modelsError: null }),
  setApiKeyStatus: (s) => set({ apiKeyStatus: s }),

  setModels: (list) => set({ models: list }),
  setModelsLoading: (loading) => set({ modelsLoading: loading }),
  setModelsError: (error) => set({ modelsError: error }),
  setModel: (id) => set({ model: id }),

  setMode: (mode) => set({ mode }),

  addMessage: (m) => set((state) => ({ messages: [...state.messages, m] })),
  setMessages: (messages) => set({ messages }),
  clearConversation: () => set({ messages: [], actionLog: [], conversationId: null }),
  setConversationId: (id) => set({ conversationId: id }),

  addActionLogEntry: (e) => set((state) => ({ actionLog: [...state.actionLog, e] })),
  updateActionLogEntry: (id, patch) =>
    set((state) => ({
      actionLog: state.actionLog.map((entry) => (entry.id === id ? { ...entry, ...patch } : entry)),
    })),
  setActionLog: (entries) => set({ actionLog: entries }),

  // Repart toujours de `stopRequested: false` au lancement d'un nouveau tour
  // — sinon une demande d'arrêt jamais consommée (ex. posée juste après la
  // fin du tour précédent) tuerait silencieusement le suivant.
  setAgentRunning: (running) => set({ agentRunning: running, ...(running ? { stopRequested: false } : {}) }),
  requestStop: () => set({ stopRequested: true }),
  // Ferme Paramètres/Statistiques/Historique dès qu'une confirmation devient
  // en attente : ces modales partagent le même z-index (voir global.css),
  // donc un panneau déjà ouvert cacherait sinon la confirmation derrière lui
  // — l'agent semblerait bloqué sans qu'aucune raison ne soit visible.
  setPendingConfirmation: (pc) =>
    set(
      pc
        ? { pendingConfirmation: pc, settingsOpen: false, statsOpen: false, historyOpen: false }
        : { pendingConfirmation: pc }
    ),

  setSettingsOpen: (open) => set({ settingsOpen: open }),
  setStatsOpen: (open) => set({ statsOpen: open }),
  setHistoryOpen: (open) => set({ historyOpen: open }),

  setLicense: (l) => set({ license: l }),
  setLicenseLoading: (loading) => set({ licenseLoading: loading }),

  setSettings: (s) => set({ settings: s }),
  setSoul: (soul) => set({ soul }),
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
