import { useEffect, useRef } from "react";

import { usePinLLMStore } from "@/lib/store";
import ActionLogEntryView from "./ActionLogEntryView";

export default function ActionLog() {
  const actionLog = usePinLLMStore((s) => s.actionLog);
  const autoApproveWork = usePinLLMStore((s) => s.settings.autoApproveWork);
  const endRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    endRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [actionLog.length]);

  return (
    <div className="action-panel">
      <div className="panel-header">
        Journal d'actions
        {autoApproveWork && (
          <span
            className="badge badge-danger"
            title="Aucune confirmation demandée — désactivable dans Paramètres > Agent"
          >
            Auto
          </span>
        )}
      </div>
      <div className="action-log">
        {actionLog.length === 0 ? (
          <div className="action-log-empty">
            Les lectures, écritures et commandes de l'agent apparaîtront ici en temps réel.
          </div>
        ) : (
          actionLog.map((entry) => <ActionLogEntryView key={entry.id} entry={entry} />)
        )}
        <div ref={endRef} />
      </div>
    </div>
  );
}
