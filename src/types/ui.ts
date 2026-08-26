import type { ActionKind } from "./agent";

/** Données (sérialisables) d'une confirmation en attente, affichées par ConfirmDialog. */
export interface PendingConfirmation {
  id: string;
  kind: ActionKind;
  title: string;
  /** Texte de la commande, ou diff avant/après pour une écriture de fichier. */
  detail: string;
  path?: string;
}
