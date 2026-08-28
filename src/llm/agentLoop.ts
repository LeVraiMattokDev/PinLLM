import { api } from "@/lib/tauri";
import { usePinLLMStore } from "@/lib/store";
import { resolveConfirmation, waitForConfirmation } from "@/lib/confirmationBroker";
import { persistCurrentConversation } from "@/lib/conversations";
import { truncate } from "@/lib/format";
import type {
  ActionKind,
  ActionLogEntry,
  AppSettings,
  ChatMessage,
  PendingConfirmation,
  ToolCall,
} from "@/types";
import { CONFIRMATION_REQUIRED, errorMessage } from "@/types";
import { TOOL_NAME_TO_KIND, TOOL_SPECS } from "./tools";

/**
 * `CONFIRMATION_REQUIRED` (create/edit/execute) est un plancher que
 * `settings.confirmReads` ne peut qu'étendre, jamais réduire — voir README.
 * Seul `settings.autoApproveWork` (Paramètres > Agent, "Mode automatique",
 * opt-in explicite) peut le lever entièrement : c'est un choix délibéré de
 * l'utilisateur, pas une réduction silencieuse de la garantie par défaut.
 * Ne lève que la confirmation UX — le sandboxing au dossier de travail
 * (`workspace::resolve_in_workspace`) reste appliqué côté backend dans tous
 * les cas, ce réglage ne le désactive jamais.
 */
function needsConfirmation(kind: ActionKind, settings: AppSettings): boolean {
  if (settings.autoApproveWork) return false;
  if (CONFIRMATION_REQUIRED.has(kind)) return true;
  return settings.confirmReads && (kind === "read_file" || kind === "list_dir");
}

/**
 * `soulWork` (voir Paramètres > Personnalité, fichier soul.md) vient
 * TOUJOURS après ces règles, jamais à leur place — sandboxing et
 * confirmation obligatoire ne sont pas négociables via ce fichier, quoi que
 * l'utilisateur y écrive (voir soul.rs, même principe que
 * `CONFIRMATION_REQUIRED` côté agent).
 */
function buildWorkSystemPrompt(workspaceName: string | null, soulWork: string): string {
  const base = [
    "Tu es PinLLM, un agent IA qui aide l'utilisateur en travaillant directement sur son ordinateur.",
    workspaceName
      ? `Le dossier de travail actif est "${workspaceName}". Tous les chemins de fichiers que tu manipules sont relatifs à sa racine.`
      : "Aucun dossier de travail n'est sélectionné : tu ne peux utiliser aucun outil fichier/commande tant que l'utilisateur n'en a pas choisi un.",
    "Tu ne peux jamais sortir de ce dossier : toute tentative est bloquée par le backend.",
    "Les actions create_file, edit_file et execute_command demandent une confirmation explicite de l'utilisateur avant exécution : il peut refuser, auquel cas tu dois t'adapter plutôt qu'insister.",
    "Sois concis dans tes réponses en texte ; laisse le journal d'actions parler pour le détail de ce que tu fais.",
  ].join("\n");
  return soulWork.trim() ? `${base}\n\n${soulWork.trim()}` : base;
}

function summarize(kind: ActionKind, args: Record<string, unknown>): string {
  const path = typeof args.path === "string" ? args.path : undefined;
  switch (kind) {
    case "read_file":
      return `Lecture de ${path ?? "?"}`;
    case "list_dir":
      return `Liste du dossier ${path || "."}`;
    case "create_file":
      return `Création / écrasement de ${path ?? "?"}`;
    case "edit_file":
      return `Modification de ${path ?? "?"}`;
    case "execute_command":
      return `Commande : ${typeof args.command === "string" ? args.command : "?"}`;
  }
}

/**
 * Ne construit le détail que pour le `kind` réellement appelé — un appelant
 * qui invoque ceci pour un `kind` non confirmable (voir `needsConfirmation`)
 * serait un bug logique, pas un cas à gérer silencieusement ici.
 */
function buildConfirmation(id: string, kind: ActionKind, args: Record<string, unknown>): PendingConfirmation {
  const path = typeof args.path === "string" ? args.path : undefined;

  if (kind === "read_file") {
    return {
      id,
      kind,
      path,
      title: `Lire "${path}"`,
      detail: `Le contenu de "${path}" sera envoyé au modèle.`,
    };
  }
  if (kind === "list_dir") {
    const label = path || ".";
    return {
      id,
      kind,
      path,
      title: `Lister le dossier "${label}"`,
      detail: `La liste des fichiers de "${label}" sera envoyée au modèle.`,
    };
  }
  if (kind === "create_file") {
    const content = typeof args.content === "string" ? args.content : "";
    return {
      id,
      kind,
      path,
      title: `Créer / écraser "${path}"`,
      detail: `${content.length} caractère(s) :\n\n${truncate(content, 2000)}`,
    };
  }
  if (kind === "edit_file") {
    const search = typeof args.search === "string" ? args.search : "";
    const replace = typeof args.replace === "string" ? args.replace : "";
    const replaceAll = args.replace_all === true;
    return {
      id,
      kind,
      path,
      title: `Modifier "${path}"`,
      detail: `Rechercher${replaceAll ? " (toutes occurrences)" : ""} :\n${truncate(search, 1000)}\n\nRemplacer par :\n${truncate(replace, 1000)}`,
    };
  }
  // execute_command
  const command = typeof args.command === "string" ? args.command : "";
  return {
    id,
    kind,
    title: "Exécuter une commande shell",
    detail: command,
  };
}

/** Best-effort : ne doit jamais faire échouer la boucle agentique si l'écriture des stats rate. */
function recordStat(kind: ActionKind, status: "success" | "error" | "rejected"): void {
  void api.recordActionStat(kind, status).catch(() => {});
}

async function runTool(toolCall: ToolCall): Promise<string> {
  const kind = TOOL_NAME_TO_KIND[toolCall.name];
  const { addActionLogEntry, updateActionLogEntry, settings } = usePinLLMStore.getState();
  const args = toolCall.arguments ?? {};

  if (!kind) {
    return `Erreur : outil inconnu "${toolCall.name}".`;
  }

  const confirmationRequired = needsConfirmation(kind, settings);
  const entry: ActionLogEntry = {
    id: toolCall.id,
    kind,
    summary: summarize(kind, args),
    status: confirmationRequired ? "pending-confirmation" : "running",
    timestampMs: Date.now(),
  };
  addActionLogEntry(entry);

  if (confirmationRequired) {
    const confirmation = buildConfirmation(toolCall.id, kind, args);
    const approved = await waitForConfirmation(confirmation);
    if (!approved) {
      updateActionLogEntry(toolCall.id, { status: "rejected" });
      recordStat(kind, "rejected");
      return "Action refusée par l'utilisateur. N'insiste pas : propose une alternative ou demande des précisions.";
    }
    updateActionLogEntry(toolCall.id, { status: "running" });
  }

  try {
    switch (kind) {
      case "read_file": {
        const res = await api.readFile(String(args.path ?? ""));
        updateActionLogEntry(toolCall.id, { status: "success", detail: truncate(res.content, 4000) });
        recordStat(kind, "success");
        return JSON.stringify(res);
      }
      case "list_dir": {
        const res = await api.listDir(typeof args.path === "string" ? args.path : undefined);
        updateActionLogEntry(toolCall.id, {
          status: "success",
          detail: res.map((e) => (e.isDir ? `${e.path}/` : e.path)).join("\n") || "(dossier vide)",
        });
        recordStat(kind, "success");
        return JSON.stringify(res);
      }
      case "create_file": {
        const res = await api.createFile(String(args.path ?? ""), String(args.content ?? ""));
        updateActionLogEntry(toolCall.id, {
          status: "success",
          detail: res.created ? "Fichier créé." : "Fichier écrasé.",
          historyId: res.historyId,
        });
        recordStat(kind, "success");
        return JSON.stringify(res);
      }
      case "edit_file": {
        const res = await api.editFile(
          String(args.path ?? ""),
          String(args.search ?? ""),
          String(args.replace ?? ""),
          args.replace_all === true
        );
        updateActionLogEntry(toolCall.id, {
          status: "success",
          detail: "Fichier modifié.",
          historyId: res.historyId,
        });
        recordStat(kind, "success");
        return JSON.stringify(res);
      }
      case "execute_command": {
        const res = await api.executeCommand(String(args.command ?? ""));
        updateActionLogEntry(toolCall.id, {
          status: "success",
          detail: `Code de sortie : ${res.exitCode ?? "?"}\n\n${res.stdout}${res.stderr ? `\n[stderr]\n${res.stderr}` : ""}`,
        });
        recordStat(kind, "success");
        return JSON.stringify(res);
      }
    }
    return `Erreur interne : outil "${toolCall.name}" non géré.`;
  } catch (e) {
    const message = errorMessage(e);
    updateActionLogEntry(toolCall.id, { status: "error", error: message });
    recordStat(kind, "error");
    return `Erreur lors de l'exécution de ${toolCall.name} : ${message}`;
  }
}

/**
 * Mode "chat" : un seul aller-retour, sans outils ni contexte de dossier —
 * juste la conversation et la question. Pensé pour être rapide et léger
 * (moins de tokens envoyés, pas de boucle d'outils), pour les questions qui
 * n'ont rien à voir avec le dossier de travail.
 */
async function sendChatMessage(): Promise<void> {
  const { provider, model, messages, settings, soul } = usePinLLMStore.getState();
  // Contrairement au mode Work, le mode Chat n'a historiquement aucun prompt
  // système — n'en ajouter un que si soul.chat (Paramètres > Personnalité)
  // a effectivement du contenu, pour ne rien changer par défaut.
  const fullMessages: ChatMessage[] = soul.chat.trim()
    ? [{ role: "system", content: soul.chat.trim() }, ...messages]
    : messages;
  const response = await api.chatCompletion(
    provider,
    model,
    fullMessages,
    [],
    settings.temperature ?? undefined
  );
  // Pas d'annulation réseau réelle (voir le commentaire sur `stopRequested`
  // dans store.ts) : la requête va à son terme même après un clic sur
  // "Arrêter", mais on n'affiche pas une réponse que l'utilisateur a déjà
  // explicitement abandonnée.
  if (stopAndNotify()) return;
  usePinLLMStore.getState().addMessage({
    role: "assistant",
    content: appendTruncationNotice(response.content, response.stopReason),
    reasoning: response.reasoning,
  });
}

/**
 * `stopReason === "length"` (limite de tokens de sortie atteinte, ex.
 * max_tokens chez Anthropic) était calculé côté Rust mais jamais lu ici —
 * une réponse tronquée en pleine phrase s'affichait donc comme une réponse
 * normale et complète, sans le moindre signal pour l'utilisateur.
 */
function appendTruncationNotice(content: string | undefined, stopReason: string): string | undefined {
  if (stopReason !== "length") return content;
  const notice = "(réponse tronquée — limite de tokens de sortie atteinte)";
  return content ? `${content}\n\n${notice}` : notice;
}

/** Si une demande d'arrêt est en attente, poste un message de fin et renvoie `true`. */
function stopAndNotify(): boolean {
  if (!usePinLLMStore.getState().stopRequested) return false;
  usePinLLMStore.getState().addMessage({ role: "assistant", content: "(Arrêté par l'utilisateur.)" });
  return true;
}

/**
 * Mode "work" : fait tourner la boucle agentique complète (outils fichiers/
 * commandes, confirmations, journal d'actions) jusqu'à ce que le LLM
 * produise une réponse finale, avec un plafond d'itérations (configurable,
 * voir Paramètres > Agent) pour éviter toute boucle infinie.
 */
async function sendWorkMessage(): Promise<void> {
  const workspaceName = usePinLLMStore.getState().workspace?.name ?? null;
  const maxIterations = usePinLLMStore.getState().settings.maxToolIterations;

  for (let iteration = 0; iteration < maxIterations; iteration++) {
    if (stopAndNotify()) return;

    const { provider, model, messages, settings, soul } = usePinLLMStore.getState();
    const fullMessages: ChatMessage[] = [
      { role: "system", content: buildWorkSystemPrompt(workspaceName, soul.work) },
      ...messages,
    ];

    const response = await api.chatCompletion(
      provider,
      model,
      fullMessages,
      TOOL_SPECS,
      settings.temperature ?? undefined
    );

    // Pas d'annulation réseau réelle : cette requête est déjà allée à son
    // terme au moment où on peut vérifier `stopRequested` ici. Mais on
    // s'arrête avant de relancer un tour d'outils que l'utilisateur a
    // explicitement abandonné entre-temps.
    if (stopAndNotify()) return;

    usePinLLMStore.getState().addMessage({
      role: "assistant",
      content: appendTruncationNotice(response.content, response.stopReason),
      toolCalls: response.toolCalls.length ? response.toolCalls : undefined,
      reasoning: response.reasoning,
    });

    if (response.stopReason !== "tool_calls" || response.toolCalls.length === 0) {
      return;
    }

    for (const toolCall of response.toolCalls) {
      if (stopAndNotify()) return;
      const result = await runTool(toolCall);
      usePinLLMStore
        .getState()
        .addMessage({ role: "tool", toolCallId: toolCall.id, toolName: toolCall.name, content: result });
    }
  }

  usePinLLMStore.getState().addMessage({
    role: "assistant",
    content: `(Arrêt automatique après ${maxIterations} étapes d'outils consécutives, pour éviter une boucle infinie. Tu peux relancer une demande plus précise.)`,
  });
}

/**
 * Bouton "Arrêter" (ChatInput.tsx). Résout immédiatement une confirmation en
 * attente (comme un refus) — sinon la boucle resterait bloquée sur
 * `waitForConfirmation` et ne verrait jamais `stopRequested`, qui n'est
 * vérifié qu'entre deux étapes. Le tour en cours se termine ensuite au
 * prochain point de contrôle plutôt qu'immédiatement (pas d'annulation
 * réseau réelle, voir store.ts).
 */
export function stopAgent(): void {
  const { pendingConfirmation } = usePinLLMStore.getState();
  if (pendingConfirmation) {
    resolveConfirmation(pendingConfirmation.id, false);
  }
  usePinLLMStore.getState().requestStop();
}

export async function sendUserMessage(userText: string): Promise<void> {
  const store = usePinLLMStore.getState();
  store.addMessage({ role: "user", content: userText });
  store.setAgentRunning(true);

  try {
    if (store.mode === "chat") {
      await sendChatMessage();
    } else {
      await sendWorkMessage();
    }
  } catch (e) {
    usePinLLMStore.getState().addMessage({
      role: "assistant",
      content: `Erreur de communication avec le LLM : ${errorMessage(e)}`,
      isError: true,
    });
  } finally {
    usePinLLMStore.getState().setAgentRunning(false);
    // Sauvegarde le tour complet (succès ou échec) dans l'historique des
    // conversations — best-effort, ne doit jamais faire échouer la boucle
    // agentique si l'écriture rate (voir recordStat, même principe).
    void persistCurrentConversation().catch(() => {});
  }
}
