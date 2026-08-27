import { useEffect, useState } from "react";

import { api } from "@/lib/tauri";
import { usePinLLMStore } from "@/lib/store";
import { errorMessage } from "@/types";
import DangerConfirmModal from "./DangerConfirmModal";

export default function PrivacyTab() {
  const providers = usePinLLMStore((s) => s.providers);
  const setApiKeyStatus = usePinLLMStore((s) => s.setApiKeyStatus);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [done, setDone] = useState(false);
  const [version, setVersion] = useState<string | null>(null);
  const [confirmingClear, setConfirmingClear] = useState(false);

  useEffect(() => {
    void api.getAppVersion().then(setVersion);
  }, []);

  async function clearAllKeys() {
    setConfirmingClear(false);
    setBusy(true);
    setError(null);
    setDone(false);
    try {
      await Promise.all(providers.map((p) => api.deleteApiKey(p.id)));
      setDone(true);
      void api.listApiKeyStatus().then(setApiKeyStatus);
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div>
      <h4 className="settings-section-title">Confidentialité & sécurité</h4>
      <p className="settings-section-desc">Modèle de sécurité de PinLLM et actions de nettoyage.</p>

      <div className="security-note" style={{ marginTop: 0 }}>
        <strong>Stockage.</strong> Les clés API sont enregistrées dans le trousseau natif de l'OS (Windows
        Credential Manager / Keychain / Secret Service), jamais dans un fichier en clair. Elles ne quittent
        jamais le backend Rust : le frontend ne les voit jamais, seuls les appels HTTPS vers les endpoints
        officiels des providers les utilisent — y compris pour la connexion OAuth, qui renvoie une clé stockée
        exactement de la même façon.
      </div>

      <div className="setting-row">
        <div className="setting-row-text">
          <div className="setting-row-label">Effacer toutes les clés API</div>
          <div className="setting-row-hint">
            Supprime les clés de tous les fournisseurs du trousseau OS. Irréversible — il faudra les
            ressaisir.
            {done && <span style={{ color: "var(--success)" }}> Clés supprimées.</span>}
            {error && <span style={{ color: "var(--danger)" }}> {error}</span>}
          </div>
        </div>
        <button className="btn btn-danger btn-sm" onClick={() => setConfirmingClear(true)} disabled={busy}>
          Effacer
        </button>
      </div>

      <div className="field-hint" style={{ marginTop: 24, textAlign: "center" }}>
        PinLLM {version ?? "…"}
      </div>

      {confirmingClear && (
        <DangerConfirmModal
          title="Effacer toutes les clés API ?"
          message="Supprime les clés de tous les fournisseurs du trousseau OS. Irréversible — il faudra les ressaisir."
          confirmLabel="Effacer"
          onConfirm={() => void clearAllKeys()}
          onCancel={() => setConfirmingClear(false)}
        />
      )}
    </div>
  );
}
