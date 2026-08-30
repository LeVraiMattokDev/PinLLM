import type { ModelInfo } from "./llm";

export type RoutingProfile = "auto" | "fast" | "balanced" | "best" | "cheap" | "code" | "research";

export interface RoutingRequest {
  profile: RoutingProfile;
  prompt: string;
  contextTokens: number;
  attachmentMimeTypes: string[];
  requiresTools: boolean;
  minimumQualityTarget: number;
  perRequestLimitUsd?: number;
  candidates: ModelInfo[];
}

export interface RoutingAlternative {
  provider: string;
  model: string;
  label: string;
  qualityScore: number;
  speedScore: number;
  estimatedCostUsd?: number;
}

export interface RoutingDecision {
  provider: string;
  model: string;
  label: string;
  profile: RoutingProfile;
  taskKind: string;
  reasons: string[];
  estimatedCostUsd?: number;
  baselineCostUsd?: number;
  estimatedInputTokens: number;
  estimatedOutputTokens: number;
  confidence: number;
  qualityScore: number;
  alternatives: RoutingAlternative[];
  source: "localPolicy" | "tokRouter" | string;
}

export type PrivacyMode = "cloud" | "private" | "local";

export interface ContextVaultItem {
  id: string;
  title: string;
  kind:
    | "memory"
    | "project"
    | "document"
    | "instruction"
    | "preference"
    | "snippet"
    | "source"
    | "conversation"
    | string;
  content: string;
  enabled: boolean;
  pinned: boolean;
  workspaceIds: string[];
  assistantIds: string[];
  sourceTrust: "trusted" | "untrusted" | string;
  createdAt: number;
  updatedAt: number;
}

export interface SkillDefinition {
  id: string;
  name: string;
  description: string;
  systemPrompt: string;
  instructions: string;
  tools: string[];
  mcpServerIds: string[];
  contextItemIds: string[];
  recommendedProvider?: string;
  recommendedModel?: string;
  recommendedRoutingProfile?: RoutingProfile;
  fallbacks: string[];
  temperature?: number;
  enabled: boolean;
  createdAt: number;
  updatedAt: number;
}

export interface McpServerDefinition {
  id: string;
  name: string;
  enabled: boolean;
  transport: "stdio" | "http";
  command?: string;
  args: string[];
  url?: string;
  credentialRefs: Record<string, string>;
  permissions: string[];
  workspaceIds: string[];
  status: "untested" | "connected" | "invalid" | "unavailable" | string;
}

export interface WorkspacePolicy {
  id: string;
  name: string;
  root?: string;
  role: "owner" | "admin" | "member" | "viewer";
  allowedProviders: string[];
  allowedModels: string[];
  skillIds: string[];
  mcpServerIds: string[];
}

export interface BudgetPolicy {
  currency: string;
  monthlyGlobal?: number;
  providerLimits: Record<string, number>;
  workspaceLimits: Record<string, number>;
  modelLimits: Record<string, number>;
  perRequestLimit?: number;
  warningThresholdPct: number;
  nearLimitBehavior: "warn" | "preferCheap" | "block";
  minimumQualityTarget: number;
}

export interface ProductData {
  formatVersion: number;
  contextItems: ContextVaultItem[];
  skills: SkillDefinition[];
  mcpServers: McpServerDefinition[];
  workspaces: WorkspacePolicy[];
  budgetPolicy: BudgetPolicy;
  privacyMode: PrivacyMode;
}

export const DEFAULT_PRODUCT_DATA: ProductData = {
  formatVersion: 1,
  contextItems: [],
  skills: [],
  mcpServers: [],
  workspaces: [],
  budgetPolicy: {
    currency: "USD",
    providerLimits: {},
    workspaceLimits: {},
    modelLimits: {},
    warningThresholdPct: 80,
    nearLimitBehavior: "preferCheap",
    minimumQualityTarget: 85,
  },
  privacyMode: "local",
};

export type ProductArea =
  "chat" | "tokrouter" | "pincode" | "workspaces" | "contextVault" | "skills" | "integrations" | "usage";

export type TokRouterEntitlementStatus = "active" | "inactive" | "unavailable" | "missingKey";

export interface TokRouterEntitlements {
  status: TokRouterEntitlementStatus;
  edition?: "free" | "pro" | "team";
  featureCodes: string[];
  checkedAt: number;
  expiresAt?: number;
  message?: string;
}

/**
 * Décision courte et sans données personnelles, obtenue auprès du chemin
 * TokRouter fixe avant l'exécution d'un outil local sensible.
 */
export interface TokRouterToolPermission {
  allowed: boolean;
  checkedAt: number;
  expiresAt?: number;
  reasonCode: string;
}

export interface ContextCategory {
  id: string;
  label: string;
  tokens: number;
  enabled: boolean;
  preview: string;
  sensitive?: boolean;
}

export interface ContextCompressionResult {
  savedTokens: number;
  summary: string;
  createdAt: number;
}
