import type { PendingConfirmation } from "@/types";
import { usePinLLMStore } from "./store";

/**
 * Pont entre la boucle agentique (async, dans agentLoop.ts) et l'UI de
 * confirmation (ConfirmDialog.tsx). On ne met jamais de fonction dans le
 * store zustand (mauvaise idée pour un state réactif) : seule la donnée
 * sérialisable de la confirmation y vit, le resolver de la promesse reste ici.
 */
const resolvers = new Map<string, (approved: boolean) => void>();

export function waitForConfirmation(pc: PendingConfirmation): Promise<boolean> {
  usePinLLMStore.getState().setPendingConfirmation(pc);
  return new Promise<boolean>((resolve) => {
    resolvers.set(pc.id, resolve);
  });
}

export function resolveConfirmation(id: string, approved: boolean): void {
  const resolve = resolvers.get(id);
  if (!resolve) return;
  resolvers.delete(id);
  usePinLLMStore.getState().setPendingConfirmation(null);
  resolve(approved);
}
