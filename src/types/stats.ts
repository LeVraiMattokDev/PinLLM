// Miroir de src-tauri/src/usage.rs.

export interface TokenPair {
  inputTokens: number;
  outputTokens: number;
}

export interface ModelStat {
  provider: string;
  model: string;
  requests: number;
  inputTokens: number;
  outputTokens: number;
  /** `undefined` si le modèle n'est pas répertorié dans la table de prix (jamais un chiffre inventé). */
  costUsd?: number;
}

export interface DayStat {
  date: string;
  inputTokens: number;
  outputTokens: number;
  costUsd: number;
}

export interface ActionCounts {
  success: number;
  error: number;
  rejected: number;
}

export interface UsageStats {
  today: TokenPair;
  todayCostUsd: number;
  month: TokenPair;
  monthCostUsd: number;
  projectedMonthCostUsd?: number;
  totalRequestsMonth: number;
  byModel: ModelStat[];
  daily: DayStat[];
  actionCounts: Record<string, ActionCounts>;
  hasUnpricedModels: boolean;
  routedRequestsMonth: number;
  estimatedWithoutTokRouterUsd: number;
  actualWithTokRouterUsd: number;
  savedByTokRouterUsd: number;
  savedByTokRouterPct: number;
}
