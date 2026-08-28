import { useEffect, useRef } from "react";

import { usePinLLMStore } from "@/lib/store";
import { resolveConfirmation } from "@/lib/confirmationBroker";

export default function ConfirmDialog() {
  const pending = usePinLLMStore((s) => s.pendingConfirmation);
  const refuseRef = useRef<HTMLButtonElement>(null);
  const confirmRef = useRef<HTMLButtonElement>(null);

  // Cette boîte de dialogue est vue des dizaines de fois par session (elle
  // gate chaque action destructrice) — ni Échap, ni auto-focus, ni piège à
  // focus n'existaient, ce qui la rendait pénible à utiliser au clavier.
  // Refuser est le choix par défaut le plus sûr, donc le seul auto-focusé.
  useEffect(() => {
    if (!pending) return;
    refuseRef.current?.focus();

    function onKeyDown(e: KeyboardEvent) {
      if (!pending) return;
      if (e.key === "Escape") {
        e.preventDefault();
        resolveConfirmation(pending.id, false);
        return;
      }
      // Piège à focus minimal : seuls Refuser/Confirmer sont interactifs
      // dans cette boîte, donc Tab/Shift+Tab n'a qu'à alterner entre les deux
      // plutôt que de laisser le focus s'échapper vers ce qu'il y a dessous.
      if (e.key === "Tab") {
        e.preventDefault();
        const onRefuse = document.activeElement === refuseRef.current;
        (onRefuse ? confirmRef.current : refuseRef.current)?.focus();
      }
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [pending]);

  if (!pending) return null;

  const isShellCommand = pending.kind === "execute_command";

  return (
    <div className="modal-overlay" role="dialog" aria-modal="true" aria-labelledby="confirm-dialog-title">
      <div className="modal">
        <div className="modal-header">
          <span className={`badge ${isShellCommand ? "badge-danger" : "badge-warning"}`}>
            {isShellCommand ? "Commande shell" : "Action destructive"}
          </span>
          <h3 id="confirm-dialog-title">{pending.title}</h3>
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
          <button ref={refuseRef} className="btn" onClick={() => resolveConfirmation(pending.id, false)}>
            Refuser
          </button>
          <button
            ref={confirmRef}
            className="btn btn-danger"
            onClick={() => resolveConfirmation(pending.id, true)}
          >
            Confirmer
          </button>
        </div>
      </div>
    </div>
  );
}
