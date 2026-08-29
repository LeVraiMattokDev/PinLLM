// Miroir TypeScript de `src-tauri/src/settings.rs::AppSettings`.

import type { AgentMode } from "./agent";

export interface ModelTarget {
  provider: string;
  model: string;
}

export interface RoutingRule extends ModelTarget {
  keywords: string[];
}

export type AgentProfile = "balanced" | "concise" | "deep" | "coding";

export interface AppSettings {
  reopenLastWorkspace: boolean;
  defaultMode: AgentMode | null;
  lastProvider: string | null;
  lastModel: string | null;
  maxToolIterations: number;
  temperature: number | null;
  confirmReads: boolean;
  /**
   * Mode automatique du mode Work : quand actif, aucune action (lecture,
   * écriture, commande shell) ne demande confirmation — voir
   * `needsConfirmation` dans agentLoop.ts et le commentaire côté Rust
   * (settings.rs). Défaut `false` : la confirmation reste obligatoire tant
   * que l'utilisateur n'a pas explicitement activé ce réglage.
   */
  autoApproveWork: boolean;
  /** Autorisation distincte et plus risquee pour les commandes shell. */
  autoApproveShell: boolean;
  /** Réessaie au maximum deux fois un appel LLM qui échoue avant toute sortie. */
  autoRetryOnFailure: boolean;
  /** Budget approximatif envoye au modele, en tokens. */
  contextBudgetTokens: number;
  /** Taille maximale conservee pour une sortie d'outil dans le contexte. */
  maxToolOutputChars: number;
  agentProfile: AgentProfile;
  comparisonTargets: ModelTarget[];
  routingRules: RoutingRule[];
  favoriteModels: string[];
  monthlyBudgetUsd: number | null;
  /** Présentation de premier lancement (OnboardingTour.tsx) déjà vue. */
  onboardingSeen: boolean;
}

/**
 * Reflète exactement le comportement historique de l'appli (avant
 * l'existence d'un fichier de settings persisté) — utilisé comme état
 * initial du store le temps que `getSettings()` résolve, pour qu'il n'y ait
 * aucun flash de comportement différent au tout premier rendu.
 */
export const DEFAULT_APP_SETTINGS: AppSettings = {
  reopenLastWorkspace: true,
  defaultMode: null,
  lastProvider: null,
  lastModel: null,
  maxToolIterations: 25,
  temperature: null,
  confirmReads: false,
  autoApproveWork: false,
  autoApproveShell: false,
  autoRetryOnFailure: false,
  contextBudgetTokens: 32000,
  maxToolOutputChars: 20000,
  agentProfile: "balanced",
  comparisonTargets: [],
  routingRules: [],
  favoriteModels: [],
  monthlyBudgetUsd: null,
  onboardingSeen: false,
};
