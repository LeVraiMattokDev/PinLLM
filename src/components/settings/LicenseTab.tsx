import { useState } from "react";

import { api } from "@/lib/tauri";
import { usePinLLMStore } from "@/lib/store";
import { errorMessage } from "@/types";
import DangerConfirmModal from "./DangerConfirmModal";

function formatDate(unixSeconds: number): string {
  return new Date(unixSeconds * 1000).toLocaleString("fr-CH");
}

export default function LicenseTab() {
  const license = usePinLLMStore((s) => s.license);
  const setLicense = usePinLLMStore((s) => s.setLicense);
  const [key, setKey] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [confirmingDeactivate, setConfirmingDeactivate] = useState(false);

  async function activate() {
    if (!key.trim()) return;
    setBusy(true);
    setError(null);
    try {
      const status = await api.activateLicense(key.trim());
      setLicense(status);
      setKey("");
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  async function deactivate() {
    setConfirmingDeactivate(false);
    setBusy(true);
    setError(null);
    try {
      await api.deactivateLicense();
      setLicense({ state: "none" });
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  const badgeClass =
    license.state === "valid"
      ? "badge-success"
      : license.state === "invalid"
        ? "badge-danger"
        : "badge-warning";
  const label = license.state === "valid" ? "Active" : license.state === "invalid" ? "Invalide" : "Aucune";

  return (
    <div>
      <h4 className="settings-section-title">Licence</h4>
      <p className="settings-section-desc">
        Vérifiée en ligne auprès de LicenseGate (licensegate.io) ; signature de la réponse contrôlée
        localement.
      </p>

      <div className="license-status-card">
        <div>
          <span className={`badge ${badgeClass}`}>{label}</span>
          {(license.reason || license.lastVerifiedAt !== undefined) && (
            <dl>
              {license.state === "invalid" && license.reason && (
                <>
                  <dt>Raison</dt>
                  <dd>{license.reason}</dd>
                </>
              )}
              {license.lastVerifiedAt !== undefined && (
                <>
                  <dt>Dernière vérification</dt>
                  <dd>
                    {formatDate(license.lastVerifiedAt)}
                    {license.offlineGrace ? " — hors-ligne depuis, en attente de reconnexion" : " (en ligne)"}
                  </dd>
                </>
              )}
            </dl>
          )}
        </div>
        {license.state === "valid" && (
          <button
            className="btn btn-danger btn-sm"
            onClick={() => setConfirmingDeactivate(true)}
            disabled={busy}
          >
            Désactiver
          </button>
        )}
      </div>

      <div className="field">
        <label htmlFor="license-key">Activer une nouvelle clé</label>
        <textarea
          id="license-key"
          className="license-key-input"
          rows={2}
          placeholder="Colle ici une nouvelle clé de licence…"
          value={key}
          onChange={(e) => setKey(e.target.value)}
          spellCheck={false}
        />
        <button
          className="btn btn-primary btn-sm"
          onClick={() => void activate()}
          disabled={busy || !key.trim()}
        >
          Activer
        </button>
        {error && (
          <div className="field-hint" style={{ color: "var(--danger)" }}>
            {error}
          </div>
        )}
      </div>

      {confirmingDeactivate && (
        <DangerConfirmModal
          title="Désactiver la licence ?"
          message="L'appli redemandera une clé de licence valide au prochain lancement."
          confirmLabel="Désactiver"
          onConfirm={() => void deactivate()}
          onCancel={() => setConfirmingDeactivate(false)}
        />
      )}
    </div>
  );
}
