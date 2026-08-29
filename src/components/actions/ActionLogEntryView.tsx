import { useState } from "react";

import type { ActionLogEntry } from "@/types";
import { errorMessage } from "@/types";
import { formatTime } from "@/lib/format";
import { api } from "@/lib/tauri";
import { usePinLLMStore } from "@/lib/store";
import CopyableError from "@/components/common/CopyableError";

const STATUS_LABEL: Record<ActionLogEntry["status"], string> = {
  "pending-confirmation": "en attente de confirmation",
  running: "en cours",
  success: "terminé",
  error: "erreur",
  rejected: "refusé",
};

/** Seules create_file/edit_file sont annulables — une commande shell ne l'est jamais (voir HistoryAction côté Rust). */
const UNDOABLE_KINDS = new Set(["create_file", "edit_file", "apply_patch", "move_path", "delete_path"]);

export default function ActionLogEntryView({ entry }: { entry: ActionLogEntry }) {
  const updateActionLogEntry = usePinLLMStore((s) => s.updateActionLogEntry);
  const [undoing, setUndoing] = useState(false);
  const [undoError, setUndoError] = useState<string | null>(null);

  async function undo() {
    if (!entry.historyId) return;
    setUndoing(true);
    setUndoError(null);
    try {
      await api.undoAction(entry.historyId);
      updateActionLogEntry(entry.id, { undone: true });
    } catch (e) {
      setUndoError(errorMessage(e));
    } finally {
      setUndoing(false);
    }
  }

  const canUndo =
    entry.status === "success" && !!entry.historyId && !entry.undone && UNDOABLE_KINDS.has(entry.kind);

  return (
    <details
      className="action-entry"
      open={entry.status === "pending-confirmation" || entry.status === "error"}
    >
      <summary>
        <span className={`status-dot ${entry.status}`} title={STATUS_LABEL[entry.status]} />
        <span className="action-title">{entry.summary}</span>
        {entry.undone && <span className="action-undone-tag">annulé</span>}
        <span className="message-meta">{formatTime(entry.timestampMs)}</span>
      </summary>
      <div className="detail">
        {entry.error ? (
          <CopyableError message={entry.error} context={`Action: ${entry.kind} · ${entry.summary}`} />
        ) : (
          entry.detail || STATUS_LABEL[entry.status]
        )}
        {(canUndo || undoError) && (
          <div className="action-undo">
            {canUndo && (
              <button
                type="button"
                className="btn btn-sm btn-ghost"
                onClick={() => void undo()}
                disabled={undoing}
              >
                {undoing ? "Annulation…" : "Annuler cette action"}
              </button>
            )}
            {undoError && <span className="action-undo-error">{undoError}</span>}
          </div>
        )}
      </div>
    </details>
  );
}
