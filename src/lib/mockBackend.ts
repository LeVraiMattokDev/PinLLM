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
  ProductData,
  ProviderInfo,
  ProviderKeyStatus,
  Soul,
  RoutingDecision,
  TokRouterEntitlements,
  UsageStats,
  WorkspaceInfo,
  WriteResult,
} from "@/types";
import { DEFAULT_APP_SETTINGS, DEFAULT_PRODUCT_DATA } from "@/types";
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
    id: "tokrouter",
    name: "TokRouter",
    kind: "openAiCompatible",
    baseUrl: "https://tokrouter.mattok.ch/api/v1",
    baseUrlConfigurable: false,
    apiKeyRequired: true,
    oauthAvailable: false,
    docsUrl: "https://tokrouter.mattok.ch/docs/connecter-api",
    hasSignupUrl: true,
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
  tokrouter: [
    { id: "openai/gpt-4o-mini", label: "GPT-4o mini via TokRouter" },
    { id: "anthropic/claude-sonnet", label: "Claude Sonnet via TokRouter" },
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

function enrichMockModel(provider: string, model: ModelInfo): ModelInfo {
  const id = model.id.toLowerCase();
  const isFast = /flash|haiku|luna|mini|small/.test(id);
  const isPremium = /opus|pro|terra|sonnet|120b/.test(id);
  const isLocal = provider === "ollama" || provider === "codex";
  return {
    ...model,
    provider,
    inputCostPer1m: isLocal ? undefined : isFast ? 0.2 : isPremium ? 3 : 1,
    outputCostPer1m: isLocal ? undefined : isFast ? 1 : isPremium ? 15 : 5,
    supportsVision: provider === "anthropic" || provider === "google" || /gpt/.test(id),
    supportsTools: true,
    supportsReasoning: isPremium,
    supportsStructuredOutput: true,
    qualityScore: isFast ? 78 : isPremium ? 92 : 85,
    speedScore: isFast ? 94 : isPremium ? 68 : 82,
    isLocal,
    status: "available",
  };
}

function allMockModels(): ModelInfo[] {
  return Object.entries(MOCK_MODELS).flatMap(([provider, models]) =>
    models.map((model) => enrichMockModel(provider, model))
  );
}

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
const deletedByTrash = new Map<string, Map<string, string>>();
const providerOverrides = new Map<string, { baseUrl?: string }>();
const mockActionCounts: Record<string, ActionCounts> = {};
const mockByModel = new Map<string, ModelStat>();
const mockTodayTokens = { input: 0, output: 0, costUsd: 0, requests: 0 };
const mockRouting = { requests: 0, baselineCostUsd: 0, actualCostUsd: 0 };
let mockSettings: AppSettings = { ...DEFAULT_APP_SETTINGS };
// Mode démo : aucune vérification cryptographique — n'importe quelle clé
// non vide "active" une fausse licence, pour pouvoir tester l'écran de
// gate/les onglets Paramètres sans backend Rust ni vraie clé signée.
let mockLicense: LicenseStatus = { state: "none" };
let mockConversations: Conversation[] = [];
let mockSoul: Soul = { chat: "", work: "" };
let mockMemory = "";
let mockProductData: ProductData = structuredClone(DEFAULT_PRODUCT_DATA);
let mockTasks: import("@/types").ScheduledTask[] = [];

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
  async readFileRange(path, startLine, endLine) {
    const file = await this.readFile(path);
    const content = file.content
      .split(/\r?\n/)
      .slice(Math.max(0, startLine - 1), endLine)
      .map((line, index) => `${String(startLine + index).padStart(6)}  ${line}`)
      .join("\n");
    return { ...file, content, truncated: false };
  },
  async searchText(query, path, maxResults = 100) {
    const prefix = path ? `${path.replace(/\/$/, "")}/` : "";
    const matches: Array<{ path: string; line: number; text: string }> = [];
    for (const [filePath, content] of files.entries()) {
      if (prefix && !filePath.startsWith(prefix)) continue;
      content.split(/\r?\n/).forEach((line, index) => {
        if (matches.length < maxResults && line.toLowerCase().includes(query.toLowerCase())) {
          matches.push({ path: filePath, line: index + 1, text: line });
        }
      });
    }
    return matches;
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
  async applyPatchFile(path, edits) {
    const original = files.get(path);
    if (original === undefined) throw { kind: "InvalidPath", message: `fichier introuvable : ${path}` };
    let next = original;
    for (const edit of edits) {
      const count = next.split(edit.search).length - 1;
      if (count !== 1)
        throw { kind: "Validation", message: `le patch exige une occurrence unique, ${count} trouvée(s)` };
      next = next.replace(edit.search, edit.replace);
    }
    files.set(path, next);
    const entry = appendHistory({ kind: "writeFile", path, previousContent: original, newContent: next });
    return { path, created: false, historyId: entry.id };
  },
  async movePath(from, to) {
    const moved = Array.from(files.entries()).filter(
      ([path]) => path === from || path.startsWith(`${from}/`)
    );
    if (!moved.length) throw { kind: "InvalidPath", message: `chemin introuvable : ${from}` };
    for (const [path, content] of moved) {
      files.delete(path);
      files.set(`${to}${path.slice(from.length)}`, content);
    }
    const entry = appendHistory({ kind: "movePath", from, to });
    return { path: to, historyId: entry.id };
  },
  async deletePath(path) {
    const deleted = new Map(
      Array.from(files.entries()).filter(([filePath]) => filePath === path || filePath.startsWith(`${path}/`))
    );
    if (!deleted.size) throw { kind: "InvalidPath", message: `chemin introuvable : ${path}` };
    for (const filePath of deleted.keys()) files.delete(filePath);
    const trashName = nextId();
    deletedByTrash.set(trashName, deleted);
    const entry = appendHistory({ kind: "deletePath", path, trashName });
    return { path, historyId: entry.id };
  },

  async getHistory() {
    return history;
  },

  async undoAction(id) {
    const entry = history.find((h) => h.id === id);
    if (!entry) throw { kind: "HistoryEntryNotFound", message: id };
    if (entry.action.kind === "writeFile") {
      if (entry.action.previousContent === undefined) files.delete(entry.action.path);
      else files.set(entry.action.path, entry.action.previousContent);
    } else if (entry.action.kind === "movePath") {
      const action = entry.action;
      const moved = Array.from(files.entries()).filter(
        ([path]) => path === action.to || path.startsWith(`${action.to}/`)
      );
      for (const [path, content] of moved) {
        files.delete(path);
        files.set(`${action.from}${path.slice(action.to.length)}`, content);
      }
    } else if (entry.action.kind === "deletePath") {
      for (const [path, content] of deletedByTrash.get(entry.action.trashName) ?? [])
        files.set(path, content);
    } else throw { kind: "InvalidPath", message: "non annulable" };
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
  async gitStatus() {
    return { stdout: "## main\n M src/index.ts\n", stderr: "", exitCode: 0 };
  },
  async gitDiff(staged) {
    return {
      stdout: staged ? "(aucun diff indexé)" : "diff --git a/src/index.ts b/src/index.ts\n",
      stderr: "",
      exitCode: 0,
    };
  },
  async gitCommit(message) {
    return { stdout: `[main mock] ${message}\n`, stderr: "", exitCode: 0 };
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

  async setProviderBaseUrl(provider, baseUrl) {
    await delay(80);
    const def = MOCK_PROVIDERS.find((p) => p.id === provider);
    if (!def) throw { kind: "UnknownProvider", message: provider };
    providerOverrides.set(provider, { baseUrl });
    return { ...def, baseUrl: baseUrl || def.baseUrl };
  },

  async listModels(provider) {
    await delay(300);
    return (MOCK_MODELS[provider] ?? []).map((model) => enrichMockModel(provider, model));
  },
  async listAvailableModels() {
    await delay(180);
    return allMockModels();
  },
  async routeModel(request) {
    await delay(80);
    const candidates = request.candidates.filter(
      (model) =>
        (!request.requiresTools || model.supportsTools) &&
        (!request.attachmentMimeTypes.some((mime) => mime.startsWith("image/")) || model.supportsVision)
    );
    if (!candidates.length) throw new Error("Aucun modele compatible disponible");
    const estimate = (model: ModelInfo) =>
      model.isLocal
        ? 0
        : model.inputCostPer1m !== undefined && model.outputCostPer1m !== undefined
          ? (request.contextTokens / 1_000_000) * model.inputCostPer1m +
            (1_200 / 1_000_000) * model.outputCostPer1m
          : undefined;
    const ranked = [...candidates].sort((left, right) => {
      const qualityPenaltyLeft = Math.max(0, request.minimumQualityTarget - (left.qualityScore ?? 0)) * 100;
      const qualityPenaltyRight = Math.max(0, request.minimumQualityTarget - (right.qualityScore ?? 0)) * 100;
      const leftScore = qualityPenaltyLeft + (estimate(left) ?? 1) * 10_000 - (left.speedScore ?? 0);
      const rightScore = qualityPenaltyRight + (estimate(right) ?? 1) * 10_000 - (right.speedScore ?? 0);
      return leftScore - rightScore;
    });
    const chosen = ranked[0];
    return {
      provider: chosen.provider ?? "",
      model: chosen.id,
      label: chosen.label,
      profile: request.profile,
      taskKind: /code|bug|test|repo/i.test(request.prompt) ? "code" : "general",
      reasons: [
        `Qualite estimee ${chosen.qualityScore ?? 0} / 100`,
        chosen.isLocal ? "Execution locale disponible" : "Qualite, cout et vitesse equilibres",
      ],
      estimatedCostUsd: estimate(chosen),
      baselineCostUsd: Math.max(...ranked.map((model) => estimate(model) ?? 0)),
      estimatedInputTokens: request.contextTokens,
      estimatedOutputTokens: 1_200,
      confidence: 84,
      qualityScore: chosen.qualityScore ?? 0,
      alternatives: ranked.slice(1, 5).map((model) => ({
        provider: model.provider ?? "",
        model: model.id,
        label: model.label,
        qualityScore: model.qualityScore ?? 0,
        speedScore: model.speedScore ?? 0,
        estimatedCostUsd: estimate(model),
      })),
      source: "localPolicy",
    } satisfies RoutingDecision;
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
  async cancelChatCompletion() {},
  async chatCompletionStream(provider, model, messages, _temperature, _requestId, onDelta) {
    const response = await this.chatCompletion(provider, model, messages, [], undefined);
    for (const word of (response.content ?? "").split(/(?<=\s)/)) {
      onDelta(word);
      await delay(15);
    }
    return response;
  },

  async recordActionStat(kind, status) {
    const bucket = (mockActionCounts[kind] ??= { success: 0, error: 0, rejected: 0 });
    if (status === "success" || status === "error" || status === "rejected") bucket[status]++;
  },
  async recordRoutingOutcome(baselineCostUsd, actualCostUsd) {
    mockRouting.requests += 1;
    mockRouting.baselineCostUsd += baselineCostUsd;
    mockRouting.actualCostUsd += actualCostUsd;
  },

  async resetUsageStats() {
    mockTodayTokens.input = 0;
    mockTodayTokens.output = 0;
    mockTodayTokens.costUsd = 0;
    mockTodayTokens.requests = 0;
    mockRouting.requests = 0;
    mockRouting.baselineCostUsd = 0;
    mockRouting.actualCostUsd = 0;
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
  async getTokRouterEntitlements() {
    const connected = localStorage.getItem("pinllm-mock-key-tokrouter") === "1";
    return {
      status: connected ? "active" : "missingKey",
      edition: connected ? "pro" : undefined,
      featureCodes: connected
        ? [
            "tokRouterAuto",
            "pinCode",
            "council",
            "advancedVault",
            "smartCompression",
            "contextDebugger",
            "replayCompareMerge",
            "mcp",
            "skills",
            "advancedAnalytics",
          ]
        : [],
      checkedAt: Date.now(),
      message: connected ? undefined : "Connecte une clé TokRouter pour synchroniser les droits.",
    } satisfies TokRouterEntitlements;
  },
  async getTokRouterToolPermission(_action) {
    const connected = localStorage.getItem("pinllm-mock-key-tokrouter") === "1";
    return {
      allowed: connected,
      checkedAt: Date.now(),
      expiresAt: Date.now() + 5 * 60_000,
      reasonCode: connected ? "allowed" : "missing_key",
    };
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
  async exportUserData() {
    return JSON.stringify({ formatVersion: 1, files: {} }, null, 2);
  },
  async importUserData() {},
  async clearUserData() {
    mockConversations = [];
    mockSettings = { ...DEFAULT_APP_SETTINGS };
    mockSoul = { chat: "", work: "" };
  },
  async getMemory() {
    return mockMemory;
  },
  async saveMemory(content) {
    mockMemory = content;
  },
  async getProductData() {
    return structuredClone(mockProductData);
  },
  async saveProductData(data) {
    mockProductData = structuredClone(data);
  },
  async listPluginTools() {
    return [];
  },
  async executePluginTool(name) {
    return { stdout: `Plugin ${name} exécuté en mode démo.`, stderr: "", exitCode: 0 };
  },
  async openPluginsDirectory() {},
  async listTasks() {
    return mockTasks;
  },
  async saveTask(task) {
    const index = mockTasks.findIndex((item) => item.id === task.id);
    if (index >= 0) mockTasks[index] = task;
    else mockTasks.push(task);
  },
  async deleteTask(id) {
    mockTasks = mockTasks.filter((task) => task.id !== id);
  },
  async runTaskNow(id) {
    const task = mockTasks.find((item) => item.id === id);
    if (!task) throw new Error("Tâche introuvable");
    task.lastRunMs = Date.now();
    task.lastResult = "Résultat de démonstration";
    return task.lastResult;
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
      routedRequestsMonth: mockRouting.requests,
      estimatedWithoutTokRouterUsd: mockRouting.baselineCostUsd,
      actualWithTokRouterUsd: mockRouting.actualCostUsd,
      savedByTokRouterUsd: Math.max(0, mockRouting.baselineCostUsd - mockRouting.actualCostUsd),
      savedByTokRouterPct:
        mockRouting.baselineCostUsd > 0
          ? (Math.max(0, mockRouting.baselineCostUsd - mockRouting.actualCostUsd) /
              mockRouting.baselineCostUsd) *
            100
          : 0,
    } satisfies UsageStats;
  },
};
