import { api } from "@/lib/tauri";
import { usePinLLMStore } from "@/lib/store";
import type { Conversation, ConversationSummary } from "@/types";

/** Longueur du titre auto-généré à partir du premier message utilisateur. */
const TITLE_MAX_LENGTH = 60;

export async function listConversations(): Promise<ConversationSummary[]> {
  return api.listConversations();
}

/** Réinitialise la vue sur une conversation vierge, sans toucher au workspace/fournisseur en cours. */
export function startNewConversation(): void {
  usePinLLMStore.getState().clearConversation();
}

/**
 * Charge une conversation sauvegardée dans la vue courante — remplace
 * messages/mode/fournisseur/modèle, vide le journal d'actions (non persisté,
 * voir `conversations.rs`) puisque rien n'est réellement "en cours".
 *
 * `setProvider` réinitialise volontairement `models`/`model` (voir store.ts)
 * pour le cas normal "changement explicite de fournisseur dans la barre du
 * haut", où l'effet de `TitleBar.tsx` (dépendant de `[provider, ready]`)
 * relance aussitôt `listModels`. Mais si le fournisseur de la conversation
 * rechargée est déjà celui actif, la valeur de `provider` ne change pas —
 * cet effet ne se redéclenche donc jamais, et `models` resterait vidé pour
 * de bon. On n'appelle `setProvider` que si le fournisseur change vraiment ;
 * sinon la liste déjà en mémoire reste valide et `setModel` seul suffit.
 */
export async function openConversation(id: string): Promise<void> {
  const conversation = await api.getConversation(id);
  const store = usePinLLMStore.getState();
  store.setConversationId(conversation.id);
  store.setMessages(conversation.messages);
  store.setActionLog([]);
  if (conversation.provider !== store.provider) {
    store.setProvider(conversation.provider);
  }
  store.setModel(conversation.model);
  store.setMode(conversation.mode);
  store.setProductArea(conversation.mode === "work" ? "pincode" : "chat");
}

/** Levée quand la suppression est refusée parce qu'un tour est en cours. */
export const CONVERSATION_BUSY =
  "Une réponse est en cours dans cette conversation. Arrête-la avant de la supprimer.";

export async function deleteConversation(id: string): Promise<void> {
  const state = usePinLLMStore.getState();

  // Supprimer la conversation affichée pendant que l'agent répond la faisait
  // réapparaître, tronquée. L'enchaînement : `startNewConversation()` vide le
  // store et attribue un nouvel id, la boucle agentique — qui tourne toujours —
  // continue d'y écrire ses deltas et ses sorties d'outils, puis son `finally`
  // appelle `persistCurrentConversation()`. Une conversation que la personne
  // venait d'effacer était ainsi réécrite sur le disque sous un id neuf, avec
  // la moitié de son contenu, et le tour en cours perdait ses messages
  // antérieurs en cours de route.
  //
  // Le contrôle vit ici plutôt que dans le panneau d'historique : c'est la
  // fonction que traverse toute suppression, quelle que soit l'interface qui la
  // déclenche.
  if (state.conversationId === id && state.agentRunning) {
    throw new Error(CONVERSATION_BUSY);
  }

  await api.deleteConversation(id);
  // Supprimer la conversation actuellement affichée ne doit pas laisser la
  // vue pointer sur un id qui n'existe plus côté backend.
  if (usePinLLMStore.getState().conversationId === id) startNewConversation();
}

function deriveTitle(messages: Conversation["messages"]): string {
  const firstUserMessage = messages.find((m) => m.role === "user")?.content?.trim();
  if (!firstUserMessage) return "Nouvelle conversation";
  return firstUserMessage.length > TITLE_MAX_LENGTH
    ? `${firstUserMessage.slice(0, TITLE_MAX_LENGTH)}…`
    : firstUserMessage;
}

/**
 * Sauvegarde la conversation active — appelée après chaque tour complet
 * (voir `agentLoop.ts::sendUserMessage`), succès ou échec, pour ne jamais
 * perdre un tour à cause d'une erreur réseau/fournisseur survenue après le
 * message utilisateur. Assigne un id (côté frontend, `crypto.randomUUID()`)
 * à la toute première sauvegarde d'une conversation ; `created_at` reste
 * ensuite géré côté Rust (voir `conversations.rs::save`, jamais réécrit par
 * le frontend).
 */
export async function persistCurrentConversation(): Promise<void> {
  const store = usePinLLMStore.getState();
  if (store.messages.length === 0) return;

  const id = store.conversationId ?? crypto.randomUUID();
  if (!store.conversationId) store.setConversationId(id);

  const conversation: Conversation = {
    id,
    title: deriveTitle(store.messages),
    mode: store.mode,
    provider: store.provider,
    model: store.model,
    workspaceName: store.workspace?.name,
    workspaceRoot: store.workspace?.root,
    // Renseignés pour satisfaire le type `Conversation` ; ignorés par
    // `save_conversation`, qui les réassigne toujours côté serveur.
    createdAt: 0,
    updatedAt: 0,
    messages: store.messages,
  };
  await api.saveConversation(conversation);
}
