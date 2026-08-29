// Miroir TypeScript des types renvoyés par les commandes Rust dans
// src-tauri/src/commands/*.rs (fs_tools, shell_tools, workspace_cmds,
// secrets, history.rs). Garder synchronisé.

import type { Role } from "./llm";

export interface WorkspaceInfo {
  root: string;
  name: string;
}

export interface FileContent {
  path: string;
  content: string;
  truncated: boolean;
}

export interface SearchMatch {
  path: string;
  line: number;
  text: string;
}

export interface DirEntryInfo {
  name: string;
  path: string;
  isDir: boolean;
  size?: number;
}

export interface WriteResult {
  path: string;
  created: boolean;
  /** Absent si l'écriture du journal d'annulation a échoué (non bloquant côté Rust) — pas d'undo possible pour cette action. */
  historyId?: string;
}

export interface TextEdit {
  search: string;
  replace: string;
}

export interface PathActionResult {
  path: string;
  historyId?: string;
}

export interface CommandResult {
  command: string;
  stdout: string;
  stderr: string;
  exitCode?: number;
  truncated: boolean;
  /** Absent si l'écriture du journal a échoué — voir WriteResult.historyId. */
  historyId?: string;
}

export interface GitResult {
  stdout: string;
  stderr: string;
  exitCode?: number;
}

export interface ProviderKeyStatus {
  provider: string;
  configured: boolean;
}

export type HistoryAction =
  | { kind: "writeFile"; path: string; previousContent?: string; newContent: string }
  | { kind: "executeCommand"; command: string; exitCode?: number }
  | { kind: "movePath"; from: string; to: string }
  | { kind: "deletePath"; path: string; trashName: string };

export interface HistoryEntry {
  id: string;
  timestampMs: number;
  action: HistoryAction;
  undone: boolean;
}

/** Structured, typed error shape produced by AppError::serialize (Rust). */
export interface AppErrorPayload {
  kind: string;
  message: string;
}

export function isAppError(e: unknown): e is AppErrorPayload {
  return typeof e === "object" && e !== null && "kind" in e && "message" in e;
}

export function errorMessage(e: unknown): string {
  if (isAppError(e)) return e.message;
  if (e instanceof Error) return e.message;
  return String(e);
}

// --- Agent loop / UI state -------------------------------------------------

export type ActionLogStatus = "pending-confirmation" | "running" | "success" | "error" | "rejected";

export type ActionKind =
  | "read_file"
  | "read_file_range"
  | "search_text"
  | "list_dir"
  | "create_file"
  | "edit_file"
  | "apply_patch"
  | "move_path"
  | "delete_path"
  | "remember_memory"
  | "forget_memory"
  | "git_status"
  | "git_diff"
  | "git_commit"
  | "plugin_tool"
  | "execute_command";

export interface ActionLogEntry {
  id: string;
  kind: ActionKind;
  /** Résumé lisible affiché dans le journal (ex: "Lecture de src/main.rs"). */
  summary: string;
  status: ActionLogStatus;
  /** Détail (diff, stdout/stderr, contenu lu…) affichable en dépliant l'entrée. */
  detail?: string;
  timestampMs: number;
  error?: string;
  /**
   * Id de l'entrée d'historique côté Rust (voir WriteResult.historyId) —
   * uniquement pour create_file/edit_file (une commande shell n'est jamais
   * annulable, voir HistoryAction côté Rust). Absent si le journal
   * d'annulation a échoué à s'écrire (non bloquant) ou si le type d'action
   * n'est pas annulable.
   */
  historyId?: string;
  /** Vrai une fois `undoAction` appelé avec succès sur cette entrée. */
  undone?: boolean;
}

/**
 * Actions dites "destructives" : nécessitent une confirmation explicite avant
 * exécution — sauf si `settings.autoApproveWork` ("Mode automatique",
 * Paramètres > Agent) est activé, seul réglage qui peut lever cette
 * confirmation. Voir `needsConfirmation` dans `agentLoop.ts`.
 */
export const CONFIRMATION_REQUIRED: ReadonlySet<ActionKind> = new Set([
  "create_file",
  "edit_file",
  "apply_patch",
  "move_path",
  "delete_path",
  "remember_memory",
  "forget_memory",
  "git_commit",
  "execute_command",
]);

export interface ChatUiMessage {
  id: string;
  role: Role;
  content?: string;
  timestampMs: number;
}

/**
 * "chat" : question/réponse simple, sans outils ni contexte de dossier — un
 * seul aller-retour léger avec le LLM. "work" : boucle agentique complète
 * (lecture/écriture/commandes, confirmations, journal d'actions).
 */
export type AgentMode = "chat" | "work" | "compare";
