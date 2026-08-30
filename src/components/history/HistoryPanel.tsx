import { useEffect, useState } from "react";

import { usePinLLMStore } from "@/lib/store";
import { api } from "@/lib/tauri";
import {
  deleteConversation,
  listConversations,
  openConversation,
  startNewConversation,
} from "@/lib/conversations";
import { formatDateTime } from "@/lib/format";
import { errorMessage, type ConversationSummary } from "@/types";
import { IconChat, IconPlus, IconTrash, IconWork } from "@/components/icons";
import DangerConfirmModal from "@/components/settings/DangerConfirmModal";
import { useDialogFocus } from "@/lib/useDialogFocus";
import { featuresForEntitlements } from "@/lib/features";

const MODE_LABEL: Record<ConversationSummary["mode"], string> = {
  chat: "Chat",
  work: "Work",
  compare: "Comparaison",
};

export default function HistoryPanel() {
  const open = usePinLLMStore((s) => s.historyOpen);
  const setOpen = usePinLLMStore((s) => s.setHistoryOpen);
  const conversationId = usePinLLMStore((s) => s.conversationId);
  const agentRunning = usePinLLMStore((s) => s.agentRunning);
  const workspace = usePinLLMStore((s) => s.workspace);
  const setWorkspace = usePinLLMStore((s) => s.setWorkspace);
  const license = usePinLLMStore((s) => s.license);
  const tokRouterEntitlements = usePinLLMStore((s) => s.tokRouterEntitlements);
  const features = featuresForEntitlements(license, tokRouterEntitlements);

  const [conversations, setConversations] = useState<ConversationSummary[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [busyId, setBusyId] = useState<string | null>(null);
  const [pendingDeleteId, setPendingDeleteId] = useState<string | null>(null);
  const [workspaceMismatch, setWorkspaceMismatch] = useState<ConversationSummary | null>(null);
  const [query, setQuery] = useState("");
  const close = () => setOpen(false);
  const dialogRef = useDialogFocus(open, close);

  // Même forme que StatsPanel.tsx : le fetch vit directement dans l'effect
  // (IIFE async) plutôt que dans un `useCallback` séparé appelé depuis
  // l'effect — sinon eslint-plugin-react-hooks refuse un setState synchrone
  // "caché" derrière un appel de fonction au premier rendu de l'effect.
  useEffect(() => {
    if (!open) return;
    let cancelled = false;
    void (async () => {
      setLoading(true);
      setError(null);
      try {
        const list = await listConversations();
        if (!cancelled) setConversations(list);
      } catch (e) {
        if (!cancelled) setError(errorMessage(e));
      } finally {
        if (!cancelled) setLoading(false);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [open]);

  if (!open) return null;

  function refresh() {
    setLoading(true);
    setError(null);
    void listConversations()
      .then(setConversations)
      .catch((e) => setError(errorMessage(e)))
      .finally(() => setLoading(false));
  }

  async function handleOpen(id: string) {
    if (agentRunning || id === conversationId) return;
    const summary = conversations.find((conversation) => conversation.id === id);
    if (summary?.mode === "work" && !features.has("pinCode")) {
      setError("Cette conversation PinCode n'est pas autorisée par les droits actifs.");
      return;
    }
    if (summary?.mode === "compare" && !features.has("council")) {
      setError("Cette conversation Council n'est pas autorisée par les droits actifs.");
      return;
    }
    if (
      summary?.mode === "work" &&
      summary.workspaceRoot &&
      summary.workspaceRoot.toLowerCase() !== (workspace?.root ?? "").toLowerCase()
    ) {
      setWorkspaceMismatch(summary);
      return;
    }
    setBusyId(id);
    setError(null);
    try {
      await openConversation(id);
      setOpen(false);
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusyId(null);
    }
  }

  async function resolveWorkspaceMismatch(useOriginal: boolean) {
    const summary = workspaceMismatch;
    if (!summary) return;
    setWorkspaceMismatch(null);
    setBusyId(summary.id);
    setError(null);
    try {
      if (useOriginal && summary.workspaceRoot) setWorkspace(await api.setWorkspace(summary.workspaceRoot));
      await openConversation(summary.id);
      setOpen(false);
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusyId(null);
    }
  }

  async function handleDelete(id: string) {
    setPendingDeleteId(null);
    setBusyId(id);
    setError(null);
    try {
      await deleteConversation(id);
      refresh();
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setBusyId(null);
    }
  }

  const pendingDeleteTitle = conversations.find((c) => c.id === pendingDeleteId)?.title;
  const normalizedQuery = query.trim().toLowerCase();
  const filteredConversations = normalizedQuery
    ? conversations.filter((conversation) =>
        [conversation.title, conversation.provider, conversation.model, conversation.workspaceName]
          .filter(Boolean)
          .some((value) => value!.toLowerCase().includes(normalizedQuery))
      )
    : conversations;

  function handleNew() {
    startNewConversation();
    setOpen(false);
  }

  return (
    <div className="modal-overlay" onClick={close}>
      <div
        ref={dialogRef}
        className="modal modal-lg"
        role="dialog"
        aria-modal="true"
        aria-labelledby="history-dialog-title"
        tabIndex={-1}
        onClick={(e) => e.stopPropagation()}
      >
        <div className="modal-header">
          <h3 id="history-dialog-title">Historique des conversations</h3>
        </div>
        <div className="modal-body">
          <button className="btn btn-primary history-new-btn" onClick={handleNew} disabled={agentRunning}>
            <IconPlus width={14} height={14} />
            Nouvelle conversation
          </button>
          <input
            aria-label="Rechercher dans l'historique"
            className="select-inline history-search"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder="Rechercher dans l'historique…"
          />

          {loading && <div className="stats-empty">Chargement…</div>}
          {error && (
            <div className="stats-empty" style={{ color: "var(--danger)" }}>
              {error}
            </div>
          )}

          {!loading && !error && conversations.length === 0 && (
            <div className="stats-empty">Aucune conversation sauvegardée pour l'instant.</div>
          )}

          {!loading && conversations.length > 0 && filteredConversations.length === 0 && (
            <div className="stats-empty">Aucun résultat.</div>
          )}
          {!loading && filteredConversations.length > 0 && (
            <ul className="history-list">
              {filteredConversations.map((c) => (
                <li
                  key={c.id}
                  className={`history-row ${c.id === conversationId ? "active" : ""}`}
                  aria-disabled={agentRunning}
                >
                  <button
                    type="button"
                    className="history-row-open"
                    onClick={() => void handleOpen(c.id)}
                    disabled={agentRunning || busyId === c.id}
                    aria-current={c.id === conversationId ? "true" : undefined}
                  >
                    <span className="history-mode-icon" title={MODE_LABEL[c.mode]}>
                      {c.mode === "chat" || c.mode === "compare" ? (
                        <IconChat width={14} height={14} />
                      ) : (
                        <IconWork width={14} height={14} />
                      )}
                    </span>
                    <div className="history-row-main">
                      <div className="history-row-title">{c.title}</div>
                      <div className="history-row-meta">
                        {MODE_LABEL[c.mode]} · {c.provider}
                        {c.workspaceName ? ` · ${c.workspaceName}` : ""} · {formatDateTime(c.updatedAt)}
                      </div>
                    </div>
                  </button>
                  <button
                    type="button"
                    className="icon-btn history-delete-btn"
                    title="Supprimer cette conversation"
                    onClick={(e) => {
                      e.stopPropagation();
                      setPendingDeleteId(c.id);
                    }}
                    disabled={busyId === c.id}
                  >
                    <IconTrash width={14} height={14} />
                  </button>
                </li>
              ))}
            </ul>
          )}
        </div>
        <div className="modal-footer">
          <button className="btn btn-ghost" onClick={close}>
            Fermer
          </button>
        </div>
      </div>

      {pendingDeleteId && (
        <DangerConfirmModal
          title="Supprimer cette conversation ?"
          message={
            pendingDeleteTitle
              ? `« ${pendingDeleteTitle} » sera définitivement supprimée. Cette action est irréversible.`
              : "Cette conversation sera définitivement supprimée. Cette action est irréversible."
          }
          confirmLabel="Supprimer"
          onConfirm={() => void handleDelete(pendingDeleteId)}
          onCancel={() => setPendingDeleteId(null)}
        />
      )}
      {workspaceMismatch && (
        <div className="modal-overlay" role="dialog" aria-modal="true">
          <div className="modal" onClick={(event) => event.stopPropagation()}>
            <div className="modal-header">
              <h3>Workspace différent</h3>
            </div>
            <div className="modal-body">
              <p>
                Cette conversation appartient à{" "}
                <strong>{workspaceMismatch.workspaceName ?? workspaceMismatch.workspaceRoot}</strong>, mais le
                workspace actif est <strong>{workspace?.name ?? "inconnu"}</strong>.
              </p>
              <p className="field-hint">
                Choisis explicitement le dossier sur lequel la conversation doit continuer.
              </p>
            </div>
            <div className="modal-footer">
              <button className="btn btn-ghost" onClick={() => setWorkspaceMismatch(null)}>
                Annuler
              </button>
              <button className="btn" onClick={() => void resolveWorkspaceMismatch(false)}>
                Continuer ici
              </button>
              <button className="btn btn-primary" onClick={() => void resolveWorkspaceMismatch(true)}>
                Ouvrir le dossier d'origine
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
