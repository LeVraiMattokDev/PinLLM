import { useEffect, useState } from "react";

import { usePinLLMStore } from "@/lib/store";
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

const MODE_LABEL: Record<ConversationSummary["mode"], string> = { chat: "Chat", work: "Work" };

export default function HistoryPanel() {
  const open = usePinLLMStore((s) => s.historyOpen);
  const setOpen = usePinLLMStore((s) => s.setHistoryOpen);
  const conversationId = usePinLLMStore((s) => s.conversationId);
  const agentRunning = usePinLLMStore((s) => s.agentRunning);

  const [conversations, setConversations] = useState<ConversationSummary[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [busyId, setBusyId] = useState<string | null>(null);
  const [pendingDeleteId, setPendingDeleteId] = useState<string | null>(null);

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

  function handleNew() {
    startNewConversation();
    setOpen(false);
  }

  return (
    <div className="modal-overlay" onClick={() => setOpen(false)}>
      <div className="modal modal-lg" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h3>Historique des conversations</h3>
        </div>
        <div className="modal-body">
          <button className="btn btn-primary history-new-btn" onClick={handleNew} disabled={agentRunning}>
            <IconPlus width={14} height={14} />
            Nouvelle conversation
          </button>

          {loading && <div className="stats-empty">Chargement…</div>}
          {error && (
            <div className="stats-empty" style={{ color: "var(--danger)" }}>
              {error}
            </div>
          )}

          {!loading && !error && conversations.length === 0 && (
            <div className="stats-empty">Aucune conversation sauvegardée pour l'instant.</div>
          )}

          {!loading && conversations.length > 0 && (
            <ul className="history-list">
              {conversations.map((c) => (
                <li
                  key={c.id}
                  className={`history-row ${c.id === conversationId ? "active" : ""}`}
                  onClick={() => void handleOpen(c.id)}
                  aria-disabled={agentRunning}
                >
                  <span className="history-mode-icon" title={MODE_LABEL[c.mode]}>
                    {c.mode === "chat" ? (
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
          <button className="btn btn-ghost" onClick={() => setOpen(false)}>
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
    </div>
  );
}
