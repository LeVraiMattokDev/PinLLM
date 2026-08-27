// Miroir TypeScript de `src-tauri/src/settings.rs::AppSettings`.

import type { AgentMode } from "./agent";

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
  monthlyBudgetUsd: null,
  onboardingSeen: false,
};
