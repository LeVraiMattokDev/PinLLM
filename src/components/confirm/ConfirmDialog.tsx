import { usePinLLMStore } from "@/lib/store";
import { resolveConfirmation } from "@/lib/confirmationBroker";

export default function ConfirmDialog() {
  const pending = usePinLLMStore((s) => s.pendingConfirmation);
  if (!pending) return null;

  const isShellCommand = pending.kind === "execute_command";

  return (
    <div className="modal-overlay" role="dialog" aria-modal="true">
      <div className="modal">
        <div className="modal-header">
          <span className={`badge ${isShellCommand ? "badge-danger" : "badge-warning"}`}>
            {isShellCommand ? "Commande shell" : "Action destructive"}
          </span>
          <h3>{pending.title}</h3>
        </div>
        <div className="modal-body">
          {pending.path && (
            <p style={{ color: "var(--text-secondary)", marginTop: 0 }}>
              Fichier : <code>{pending.path}</code>
            </p>
          )}
          <div className="confirm-detail">{pending.detail}</div>
          {isShellCommand && (
            <p style={{ color: "var(--text-secondary)", fontSize: 12, marginBottom: 0 }}>
              Cette commande s'exécute dans le dossier de travail, mais n'est pas confinée à celui-ci comme le
              sont les outils fichiers — relis-la avant d'accepter.
            </p>
          )}
        </div>
        <div className="modal-footer">
          <button className="btn" onClick={() => resolveConfirmation(pending.id, false)}>
            Refuser
          </button>
          <button className="btn btn-danger" onClick={() => resolveConfirmation(pending.id, true)}>
            Confirmer
          </button>
        </div>
      </div>
    </div>
  );
}
