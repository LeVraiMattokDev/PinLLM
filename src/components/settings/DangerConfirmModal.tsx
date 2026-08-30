import { useId } from "react";
import { useDialogFocus } from "@/lib/useDialogFocus";

interface Props {
  title: string;
  message: string;
  confirmLabel?: string;
  onConfirm: () => void;
  onCancel: () => void;
}

/**
 * `window.confirm()` ne bloque pas dans ce shell Tauri (WebView2) — il rend
 * un dialogue natif qui n'est jamais réellement affiché, et se résout comme
 * si l'utilisateur avait cliqué "OK" sans qu'aucune interaction n'ait eu
 * lieu (constaté en testant le Mode automatique : le réglage s'activait
 * instantanément, sans aucune boîte de dialogue visible). Toute confirmation
 * avant une action sensible (irréversible, ou qui affaiblit une garantie de
 * sécurité) doit donc passer par une vraie modale React comme celle-ci —
 * jamais par `window.confirm`/`window.prompt`, qui sont silencieusement
 * inopérants dans cette appli.
 */
export default function DangerConfirmModal({
  title,
  message,
  confirmLabel = "Confirmer",
  onConfirm,
  onCancel,
}: Props) {
  const dialogRef = useDialogFocus(true, onCancel);
  const titleId = useId();
  return (
    <div
      className="modal-overlay"
      role="dialog"
      aria-modal="true"
      aria-labelledby={titleId}
      onClick={onCancel}
      // Toujours au-dessus du panneau Paramètres qui l'a ouverte : les deux
      // partagent la classe `.modal-overlay` (même z-index de base), et
      // l'empilement par simple ordre du DOM s'est déjà révélé peu fiable
      // dans cette appli (voir store.ts, setPendingConfirmation) — on force
      // explicitement un z-index supérieur plutôt que d'en dépendre.
      style={{ zIndex: 60 }}
    >
      <div ref={dialogRef} className="modal" tabIndex={-1} onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <span className="badge badge-danger">Action sensible</span>
          <h3 id={titleId}>{title}</h3>
        </div>
        <div className="modal-body">
          <p style={{ whiteSpace: "pre-line", margin: 0 }}>{message}</p>
        </div>
        <div className="modal-footer">
          <button className="btn btn-ghost" onClick={onCancel}>
            Annuler
          </button>
          <button className="btn btn-danger" onClick={onConfirm}>
            {confirmLabel}
          </button>
        </div>
      </div>
    </div>
  );
}
