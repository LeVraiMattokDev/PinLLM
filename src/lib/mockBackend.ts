import type {
  ActionCounts,
  AppSettings,
  ChatResponse,
  CommandResult,
  Conversation,
  ConversationSummary,
  DirEntryInfo,
  FileContent,
  HistoryEntry,
  HistoryAction,
  LicenseStatus,
  ModelInfo,
  ModelStat,
  ProviderInfo,
  ProviderKeyStatus,
  Soul,
  UsageStats,
  WorkspaceInfo,
  WriteResult,
} from "@/types";
import { DEFAULT_APP_SETTINGS } from "@/types";
import type { PinLLMApi } from "./api";

// Miroir approximatif, pour la démo navigateur, du registre réel de
// src-tauri/src/llm/providers.rs — pas la source de vérité (celle-ci vit
// côté Rust et n'existe qu'à l'exécution réelle).
const MOCK_PROVIDERS: ProviderInfo[] = [
  {
    id: "openai",
    name: "OpenAI",
    kind: "openAiCompatible",
    baseUrl: "https://api.openai.com/v1",
    baseUrlConfigurable: false,
    apiKeyRequired: true,
    oauthAvailable: false,
    docsUrl: "https://platform.openai.com/docs",
    hasSignupUrl: false,
  },
  {
    id: "anthropic",
    name: "Anthropic",
    kind: "anthropic",
    baseUrl: "https://api.anthropic.com",
    baseUrlConfigurable: false,
    apiKeyRequired: true,
    oauthAvailable: false,
    docsUrl: "https://platform.claude.com/docs",
    hasSignupUrl: false,
  },
  {
    id: "google",
    name: "Google Gemini",
    kind: "gemini",
    baseUrl: "https://generativelanguage.googleapis.com",
    baseUrlConfigurable: false,
    apiKeyRequired: true,
    oauthAvailable: false,
    docsUrl: "https://ai.google.dev/gemini-api/docs/pricing",
    hasSignupUrl: true,
    freeTierNote:
      "Quota gratuit permanent sans carte bancaire (Gemini Flash/Flash-Lite/Pro) — débit limité, non publié précisément par Google ; le contenu envoyé peut être utilisé pour améliorer leurs produits sur ce palier.",
  },
  {
    id: "mistral",
    name: "Mistral",
    kind: "openAiCompatible",
    baseUrl: "https://api.mistral.ai/v1",
    baseUrlConfigurable: false,
    apiKeyRequired: true,
    oauthAvailable: false,
    docsUrl: "https://docs.mistral.ai",
    hasSignupUrl: true,
    freeTierNote:
      "Mode gratuit (« Experiment ») activé par défaut sans carte bancaire, sur tous les modèles — limites de débit non publiées, consultables dans la console une fois connecté.",
  },
  {
    id: "groq",
    name: "Groq",
    kind: "openAiCompatible",
    baseUrl: "https://api.groq.com/openai/v1",
    baseUrlConfigurable: false,
    apiKeyRequired: true,
    oauthAvailable: false,
    docsUrl: "https://console.groq.com/docs/rate-limits",
    hasSignupUrl: true,
    freeTierNote:
      "Free Plan permanent sans carte bancaire (ex. gpt-oss-120b/20b : 30 req/min, 1000 req/jour, 200 000 tokens/jour) — inférence très rapide.",
  },
  {
    id: "deepseek",
    name: "DeepSeek",
    kind: "openAiCompatible",
    baseUrl: "https://api.deepseek.com/v1",
    baseUrlConfigurable: false,
    apiKeyRequired: true,
    oauthAvailable: false,
    docsUrl: "https://api-docs.deepseek.com",
    hasSignupUrl: false,
  },
  {
    id: "xai",
    name: "xAI (Grok)",
    kind: "openAiCompatible",
    baseUrl: "https://api.x.ai/v1",
    baseUrlConfigurable: false,
    apiKeyRequired: true,
    oauthAvailable: false,
    docsUrl: "https://docs.x.ai",
    hasSignupUrl: false,
  },
  {
    id: "openrouter",
    name: "OpenRouter",
    kind: "openAiCompatible",
    baseUrl: "https://openrouter.ai/api/v1",
    baseUrlConfigurable: false,
    apiKeyRequired: true,
    oauthAvailable: true,
    docsUrl: "https://openrouter.ai/docs",
    hasSignupUrl: true,
    freeTierNote:
      "Modèles au suffixe « :free » utilisables gratuitement sans carte bancaire — 20 req/min, 50 req/jour (1000/jour à vie après un premier achat de 10 $ de crédits).",
  },
  {
    id: "cohere",
    name: "Cohere",
    kind: "openAiCompatible",
    baseUrl: "https://api.cohere.ai/compatibility/v1",
    baseUrlConfigurable: false,
    apiKeyRequired: true,
    oauthAvailable: false,
    docsUrl: "https://docs.cohere.com/docs/compatibility-api",
    hasSignupUrl: true,
    freeTierNote:
      "Clé « Trial » gratuite créée à l'inscription, sans carte bancaire, utilisable indéfiniment — 20 req/min sur les modèles Command, plafond global de 1000 appels/mois (usage non commercial).",
  },
  {
    id: "nvidia",
    name: "NVIDIA NIM",
    kind: "openAiCompatible",
    baseUrl: "https://integrate.api.nvidia.com/v1",
    baseUrlConfigurable: false,
    apiKeyRequired: true,
    oauthAvailable: false,
    docsUrl: "https://docs.api.nvidia.com/nim/reference/llm-apis",
    hasSignupUrl: true,
    freeTierNote:
      "Compte NVIDIA Developer Program gratuit (email seulement, pas de carte bancaire) donnant accès à 100+ modèles hébergés (Llama, Mistral, Nemotron…) — débit limité à ~40 req/min, sans garantie de SLA.",
  },
  {
    id: "sambanova",
    name: "SambaNova Cloud",
    kind: "openAiCompatible",
    baseUrl: "https://api.sambanova.ai/v1",
    baseUrlConfigurable: false,
    apiKeyRequired: true,
    oauthAvailable: false,
    docsUrl: "https://docs.sambanova.ai/docs/en/features/openai-compatibility",
    hasSignupUrl: true,
    freeTierNote:
      "Palier gratuit permanent tant qu'aucun moyen de paiement n'est lié au compte — 20 req/min, 20 req/jour, 200 000 tokens/jour par modèle (DeepSeek-V3.1, Llama-3.3-70B, gpt-oss-120b). ⚠️ La documentation officielle est ambiguë sur l'exigence d'une carte : à vérifier à l'inscription.",
  },
  {
    id: "huggingface",
    name: "Hugging Face",
    kind: "openAiCompatible",
    baseUrl: "https://router.huggingface.co/v1",
    baseUrlConfigurable: false,
    apiKeyRequired: true,
    oauthAvailable: false,
    docsUrl: "https://huggingface.co/docs/inference-providers/index",
    hasSignupUrl: true,
    freeTierNote:
      "0,10 $ de crédits « Inference Providers » offerts chaque mois (renouvelés), sans carte bancaire, valables chez ~15 fournisseurs partenaires (Groq, Together, Cerebras, DeepInfra…) — quota minime mais réel et permanent.",
  },
  {
    id: "ollama",
    name: "Ollama (local)",
    kind: "openAiCompatible",
    baseUrl: "http://localhost:11434/v1",
    baseUrlConfigurable: true,
    apiKeyRequired: false,
    oauthAvailable: false,
    docsUrl: "https://docs.ollama.com/api/openai-compatibility",
    hasSignupUrl: false,
  },
  {
    id: "custom",
    name: "Personnalisé (compatible OpenAI)",
    kind: "openAiCompatible",
    baseUrl: "",
    baseUrlConfigurable: true,
    apiKeyRequired: false,
    oauthAvailable: false,
    docsUrl: "",
    hasSignupUrl: false,
  },
];

const MOCK_MODELS: Record<string, ModelInfo[]> = {
  openai: [
    { id: "gpt-5.6-terra", label: "gpt-5.6-terra" },
    { id: "gpt-5.6-luna", label: "gpt-5.6-luna" },
  ],
  anthropic: [
    { id: "claude-opus-5", label: "Claude Opus 5" },
    { id: "claude-sonnet-5", label: "Claude Sonnet 5" },
    { id: "claude-haiku-4-5-20251001", label: "Claude Haiku 4.5" },
    { id: "claude-fable-5", label: "Claude Fable 5" },
  ],
  google: [
    { id: "gemini-2.5-pro", label: "Gemini 2.5 Pro" },
    { id: "gemini-2.5-flash", label: "Gemini 2.5 Flash" },
  ],
  cohere: [
    { id: "command-a-03-2025", label: "Command A" },
    { id: "command-r-plus", label: "Command R+" },
  ],
  nvidia: [
    { id: "meta/llama-3.3-70b-instruct", label: "Llama 3.3 70B Instruct" },
    { id: "mistralai/mixtral-8x22b-instruct-v0.1", label: "Mixtral 8x22B Instruct" },
  ],
  sambanova: [
    { id: "DeepSeek-V3.1", label: "DeepSeek V3.1" },
    { id: "Meta-Llama-3.3-70B-Instruct", label: "Llama 3.3 70B Instruct" },
  ],
  huggingface: [
    { id: "openai/gpt-oss-120b:fastest", label: "gpt-oss-120b (fastest)" },
    { id: "deepseek-ai/DeepSeek-V3.1:fastest", label: "DeepSeek V3.1 (fastest)" },
  ],
};

/**
 * Backend factice, utilisé uniquement quand l'app tourne dans un navigateur
 * ordinaire (npm run dev, hors shell Tauri) — voir tauri.ts. Permet de
 * prévisualiser et cliquer dans toute l'interface (workspace, fichiers,
 * confirmations, chat agent) sans avoir compilé le backend Rust. Ce module
 * n'est jamais utilisé dans l'application packagée : ne pas y ajouter de
 * logique qui compte réellement.
 */

let workspace: WorkspaceInfo | null = null;
const files = new Map<string, string>([
  [
    "README.md",
    "# Projet de démo\n\nCeci est un faux dossier de travail pour prévisualiser PinLLM dans le navigateur.\n",
  ],
  ["src/index.ts", 'export function hello() {\n  return "hello";\n}\n'],
  ["notes.txt", "TODO: remplacer par un vrai workspace une fois l'app lancée via `npm run tauri dev`.\n"],
]);
let history: HistoryEntry[] = [];
const providerOverrides = new Map<string, { baseUrl?: string; name?: string }>();
const mockActionCounts: Record<string, ActionCounts> = {};
const mockByModel = new Map<string, ModelStat>();
const mockTodayTokens = { input: 0, output: 0, costUsd: 0, requests: 0 };
let mockSettings: AppSettings = { ...DEFAULT_APP_SETTINGS };
// Mode démo : aucune vérification cryptographique — n'importe quelle clé
// non vide "active" une fausse licence, pour pouvoir tester l'écran de
// gate/les onglets Paramètres sans backend Rust ni vraie clé signée.
let mockLicense: LicenseStatus = { state: "none" };
let mockConversations: Conversation[] = [];
let mockSoul: Soul = { chat: "", work: "" };

/** Simule des tokens + un coût plausible, pour rendre le panneau Statistiques testable en mode démo. */
function mockUsage(provider: string, model: string) {
  const inputTokens = 600 + Math.floor((idSeed * 37) % 900);
  const outputTokens = 150 + Math.floor((idSeed * 53) % 400);
  const costUsd = (inputTokens / 1_000_000) * 2 + (outputTokens / 1_000_000) * 10; // repère grossier, mode démo uniquement
  mockTodayTokens.input += inputTokens;
  mockTodayTokens.output += outputTokens;
  mockTodayTokens.costUsd += costUsd;
  mockTodayTokens.requests += 1;
  const key = `${provider}:${model}`;
  const existing = mockByModel.get(key) ?? {
    provider,
    model,
    requests: 0,
    inputTokens: 0,
    outputTokens: 0,
    costUsd: 0,
  };
  existing.requests += 1;
  existing.inputTokens += inputTokens;
  existing.outputTokens += outputTokens;
  existing.costUsd = (existing.costUsd ?? 0) + costUsd;
  mockByModel.set(key, existing);
  return { inputTokens, outputTokens };
}

let idSeed = 0;
const nextId = () => `mock-${Date.now()}-${idSeed++}`;

function appendHistory(action: HistoryAction): HistoryEntry {
  const entry: HistoryEntry = { id: nextId(), timestampMs: Date.now(), action, undone: false };
  history = [...history, entry];
  return entry;
}

const delay = (ms: number) => new Promise((r) => setTimeout(r, ms));

export const mockApi: PinLLMApi = {
  async pickWorkspaceDialog() {
    await delay(200);
    return "C:/Users/demo/projet-demo";
  },

  async setWorkspace(path) {
    await delay(150);
    const name = path.split(/[\\/]/).filter(Boolean).pop() ?? path;
    workspace = { root: path, name };
    return workspace;
  },

  async getWorkspace() {
    return workspace;
  },

  async getLastWorkspacePath() {
    return null;
  },

  async readFile(path) {
    await delay(120);
    const content = files.get(path);
    if (content === undefined) throw { kind: "InvalidPath", message: `fichier introuvable : ${path}` };
    return { path, content, truncated: false } satisfies FileContent;
  },

  async listDir(path) {
    await delay(150);
    const prefix = !path || path === "." ? "" : `${path}/`;
    const seen = new Map<string, DirEntryInfo>();
    for (const filePath of files.keys()) {
      if (!filePath.startsWith(prefix)) continue;
      const rest = filePath.slice(prefix.length);
      if (!rest) continue;
      const slash = rest.indexOf("/");
      if (slash === -1) {
        seen.set(rest, { name: rest, path: filePath, isDir: false, size: files.get(filePath)!.length });
      } else {
        const subDirName = rest.slice(0, slash);
        const dirPath = prefix + subDirName;
        if (!seen.has(subDirName)) seen.set(subDirName, { name: subDirName, path: dirPath, isDir: true });
      }
    }
    return Array.from(seen.values()).sort(
      (a, b) => Number(b.isDir) - Number(a.isDir) || a.name.localeCompare(b.name)
    );
  },

  async createFile(path, content) {
    await delay(150);
    const created = !files.has(path);
    files.set(path, content);
    const entry = appendHistory({
      kind: "writeFile",
      path,
      previousContent: created ? undefined : content,
      newContent: content,
    });
    return { path, created, historyId: entry.id } satisfies WriteResult;
  },

  async editFile(path, search, replace, replaceAll) {
    await delay(150);
    const original = files.get(path);
    if (original === undefined)
      throw { kind: "InvalidPath", message: `'${path}' n'existe pas encore — utiliser create_file` };
    const occurrences = original.split(search).length - 1;
    if (occurrences === 0)
      throw { kind: "InvalidPath", message: `chaîne recherchée introuvable dans '${path}'` };
    if (occurrences > 1 && !replaceAll) {
      throw {
        kind: "InvalidPath",
        message: `${occurrences} occurrences trouvées dans '${path}' — élargis le contexte ou passe replaceAll`,
      };
    }
    const newContent = replaceAll ? original.split(search).join(replace) : original.replace(search, replace);
    files.set(path, newContent);
    const entry = appendHistory({ kind: "writeFile", path, previousContent: original, newContent });
    return { path, created: false, historyId: entry.id } satisfies WriteResult;
  },

  async getHistory() {
    return history;
  },

  async undoAction(id) {
    const entry = history.find((h) => h.id === id);
    if (!entry) throw { kind: "HistoryEntryNotFound", message: id };
    if (entry.action.kind !== "writeFile") throw { kind: "InvalidPath", message: "non annulable" };
    if (entry.action.previousContent === undefined) files.delete(entry.action.path);
    else files.set(entry.action.path, entry.action.previousContent);
    entry.undone = true;
  },

  async executeCommand(command) {
    await delay(400);
    const entry = appendHistory({ kind: "executeCommand", command, exitCode: 0 });
    return {
      command,
      stdout: `$ ${command}\n(mode démo navigateur — aucune commande n'est réellement exécutée ; lance \`npm run tauri dev\` pour l'exécution réelle)`,
      stderr: "",
      exitCode: 0,
      truncated: false,
      historyId: entry.id,
    } satisfies CommandResult;
  },

  async saveApiKey(provider, key) {
    localStorage.setItem(`pinllm-mock-key-${provider}`, key ? "1" : "");
  },
  async deleteApiKey(provider) {
    localStorage.removeItem(`pinllm-mock-key-${provider}`);
  },
  async listApiKeyStatus() {
    return MOCK_PROVIDERS.map((p): ProviderKeyStatus => ({
      provider: p.id,
      configured: !!localStorage.getItem(`pinllm-mock-key-${p.id}`),
    }));
  },

  async listProviders() {
    await delay(80);
    return MOCK_PROVIDERS.map((p) => ({ ...p, baseUrl: providerOverrides.get(p.id)?.baseUrl ?? p.baseUrl }));
  },

  async setProviderBaseUrl(provider, baseUrl, name) {
    await delay(80);
    const def = MOCK_PROVIDERS.find((p) => p.id === provider);
    if (!def) throw { kind: "UnknownProvider", message: provider };
    providerOverrides.set(provider, { baseUrl, name });
    return { ...def, baseUrl: baseUrl || def.baseUrl, name: name || def.name };
  },

  async listModels(provider) {
    await delay(300);
    return MOCK_MODELS[provider] ?? [];
  },

  async connectProviderOAuth(provider) {
    await delay(600);
    localStorage.setItem(`pinllm-mock-key-${provider}`, "1");
  },
  async openProviderLink(provider, _link) {
    await delay(60);
    // Contrairement à tauriApi.ts, l'URL réelle de signup n'est pas exposée
    // au frontend (résolue uniquement côté Rust, voir types/llm.ts) — le mock
    // n'a que docsUrl sous la main, donc les deux liens y pointent pareil.
    const url = MOCK_PROVIDERS.find((p) => p.id === provider)?.docsUrl;
    if (url) window.open(url, "_blank", "noopener,noreferrer");
  },

  async chatCompletion(provider, model, messages) {
    await delay(500);
    const last = messages[messages.length - 1];
    const usage = mockUsage(provider, model);

    if (last.role === "tool") {
      return {
        content: "Terminé — c'est une réponse simulée (mode démo navigateur, aucun vrai LLM n'a été appelé).",
        toolCalls: [],
        stopReason: "stop",
        usage,
      } satisfies ChatResponse;
    }

    const text = (last.content ?? "").toLowerCase();
    if (/(liste|list|dossier|folder)/.test(text)) {
      return {
        toolCalls: [{ id: nextId(), name: "list_dir", arguments: {} }],
        stopReason: "tool_calls",
        usage,
      } satisfies ChatResponse;
    }
    if (/(crée|cree|create|écris|ecris|write)/.test(text)) {
      return {
        toolCalls: [
          {
            id: nextId(),
            name: "create_file",
            arguments: { path: "demo.txt", content: "Fichier créé par la démo PinLLM.\n" },
          },
        ],
        stopReason: "tool_calls",
        usage,
      } satisfies ChatResponse;
    }
    if (/(exécute|execute|commande|command|run)/.test(text)) {
      return {
        toolCalls: [{ id: nextId(), name: "execute_command", arguments: { command: "echo bonjour" } }],
        stopReason: "tool_calls",
        usage,
      } satisfies ChatResponse;
    }

    return {
      content:
        "(Réponse simulée — mode démo navigateur.) Je peux lister le dossier, créer un fichier ou exécuter une commande : demande-le-moi en le formulant dans ton message.",
      toolCalls: [],
      stopReason: "stop",
      usage,
    } satisfies ChatResponse;
  },

  async recordActionStat(kind, status) {
    const bucket = (mockActionCounts[kind] ??= { success: 0, error: 0, rejected: 0 });
    if (status === "success" || status === "error" || status === "rejected") bucket[status]++;
  },

  async resetUsageStats() {
    mockTodayTokens.input = 0;
    mockTodayTokens.output = 0;
    mockTodayTokens.costUsd = 0;
    mockTodayTokens.requests = 0;
    mockByModel.clear();
    for (const key of Object.keys(mockActionCounts)) delete mockActionCounts[key];
  },

  async getSettings() {
    await delay(60);
    return mockSettings;
  },
  async saveSettings(settings) {
    await delay(60);
    mockSettings = settings;
  },

  async activateLicense(key) {
    await delay(300);
    if (!key.trim()) throw { kind: "LicenseInvalid", message: "clé vide" };
    mockLicense = {
      state: "valid",
      lastVerifiedAt: Math.floor(Date.now() / 1000),
      offlineGrace: false,
    };
    return mockLicense;
  },
  async getLicenseStatus() {
    await delay(60);
    return mockLicense;
  },
  async deactivateLicense() {
    await delay(60);
    mockLicense = { state: "none" };
  },

  async getAppVersion() {
    return "0.1.0";
  },

  async listConversations() {
    await delay(60);
    return [...mockConversations]
      .sort((a, b) => b.updatedAt - a.updatedAt)
      .map(({ messages: _messages, ...summary }) => summary satisfies ConversationSummary);
  },
  async getConversation(id) {
    await delay(60);
    const found = mockConversations.find((c) => c.id === id);
    if (!found) throw { kind: "Validation", message: `conversation introuvable : ${id}` };
    return found;
  },
  async saveConversation(conversation) {
    await delay(60);
    const now = Math.floor(Date.now() / 1000);
    const existing = mockConversations.find((c) => c.id === conversation.id);
    if (existing) {
      Object.assign(existing, conversation, { createdAt: existing.createdAt, updatedAt: now });
    } else {
      mockConversations.push({ ...conversation, createdAt: now, updatedAt: now });
    }
  },
  async deleteConversation(id) {
    await delay(60);
    mockConversations = mockConversations.filter((c) => c.id !== id);
  },

  async getSoul() {
    await delay(60);
    return mockSoul;
  },
  async saveSoul(chat, work) {
    await delay(60);
    mockSoul = { chat, work };
  },

  async getUsageStats() {
    await delay(120);
    const today = { inputTokens: mockTodayTokens.input, outputTokens: mockTodayTokens.output };
    return {
      today,
      todayCostUsd: mockTodayTokens.costUsd,
      month: today,
      monthCostUsd: mockTodayTokens.costUsd,
      projectedMonthCostUsd: mockTodayTokens.costUsd > 0 ? mockTodayTokens.costUsd * 30 : undefined,
      totalRequestsMonth: mockTodayTokens.requests,
      byModel: Array.from(mockByModel.values()),
      daily: [{ date: new Date().toISOString().slice(0, 10), ...today, costUsd: mockTodayTokens.costUsd }],
      actionCounts: mockActionCounts,
      hasUnpricedModels: false,
    } satisfies UsageStats;
  },
};
