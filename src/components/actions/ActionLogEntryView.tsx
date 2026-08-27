import type { ActionLogEntry } from "@/types";
import { formatTime } from "@/lib/format";
import CopyableError from "@/components/common/CopyableError";

const STATUS_LABEL: Record<ActionLogEntry["status"], string> = {
  "pending-confirmation": "en attente de confirmation",
  running: "en cours",
  success: "terminé",
  error: "erreur",
  rejected: "refusé",
};

export default function ActionLogEntryView({ entry }: { entry: ActionLogEntry }) {
  return (
    <details
      className="action-entry"
      open={entry.status === "pending-confirmation" || entry.status === "error"}
    >
      <summary>
        <span className={`status-dot ${entry.status}`} title={STATUS_LABEL[entry.status]} />
        <span className="action-title">{entry.summary}</span>
        <span className="message-meta">{formatTime(entry.timestampMs)}</span>
      </summary>
      <div className="detail">
        {entry.error ? (
          <CopyableError message={entry.error} context={`Action: ${entry.kind} · ${entry.summary}`} />
        ) : (
          entry.detail || STATUS_LABEL[entry.status]
        )}
      </div>
    </details>
  );
}
