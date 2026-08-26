import { useEffect, useRef } from "react";

import { usePinLLMStore } from "@/lib/store";
import ActionLogEntryView from "./ActionLogEntryView";

export default function ActionLog() {
  const actionLog = usePinLLMStore((s) => s.actionLog);
  const provider = usePinLLMStore((s) => s.provider);
  const endRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    endRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [actionLog.length]);

  // Claude Code (claude -p) exécute ses propres outils sans jamais renvoyer
  // de tool_calls à PinLLM (voir llm/claude_cli.rs) : ce journal reste vide
  // pour ce fournisseur même quand il travaille activement — pas un signe
  // que l'agent est bloqué ou inactif.
  const isClaudeCli = provider === "claude-code";

  return (
    <div className="action-panel">
      <div className="panel-header">Journal d'actions</div>
      <div className="action-log">
        {actionLog.length === 0 ? (
          <div className="action-log-empty">
            {isClaudeCli
              ? "Claude Code exécute ses actions lui-même (sa CLI ne les renvoie pas à PinLLM) — ce journal reste vide pour ce fournisseur, même en cours de travail."
              : "Les lectures, écritures et commandes de l'agent apparaîtront ici en temps réel."}
          </div>
        ) : (
          actionLog.map((entry) => <ActionLogEntryView key={entry.id} entry={entry} />)
        )}
        <div ref={endRef} />
      </div>
    </div>
  );
}
