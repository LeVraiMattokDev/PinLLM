import { useEffect, useRef, useState } from "react";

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
  const [confirmingClearData, setConfirmingClearData] = useState(false);
  const importRef = useRef<HTMLInputElement>(null);

  async function exportData() {
    setBusy(true);
    setError(null);
    try {
      const payload = await api.exportUserData();
      const url = URL.createObjectURL(new Blob([payload], { type: "application/json" }));
      const link = document.createElement("a");
      link.href = url;
      link.download = `pinllm-backup-${new Date().toISOString().slice(0, 10)}.json`;
      link.click();
      URL.revokeObjectURL(url);
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  async function importData(file: File | undefined) {
    if (!file) return;
    setBusy(true);
    setError(null);
    try {
      await api.importUserData(await file.text());
      setDone(true);
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
      if (importRef.current) importRef.current.value = "";
    }
  }

  async function clearUserData() {
    setConfirmingClearData(false);
    setBusy(true);
    setError(null);
    try {
      await api.clearUserData();
      window.location.reload();
    } catch (e) {
      setError(errorMessage(e));
      setBusy(false);
    }
  }

  useEffect(() => {
    void api
      .getAppVersion()
      .then(setVersion)
      .catch(() => setVersion("?"));
  }, []);

  async function clearAllKeys() {
    setConfirmingClear(false);
    setBusy(true);
    setError(null);
    setDone(false);
    // `Promise.allSettled` plutôt que `Promise.all` : ce dernier court-
    // circuite sur le premier échec et rapporte une seule erreur globale,
    // sans dire quelles clés ont malgré tout été supprimées — l'utilisateur
    // ne pouvait pas savoir dans quel état il se retrouvait.
    const results = await Promise.allSettled(providers.map((p) => api.deleteApiKey(p.id)));
    const failures = results
      .map((r, i) => (r.status === "rejected" ? { provider: providers[i], reason: r.reason } : null))
      .filter((f): f is { provider: (typeof providers)[number]; reason: unknown } => f !== null);

    if (failures.length === 0) {
      setDone(true);
    } else {
      const names = failures.map((f) => f.provider.name).join(", ");
      const succeeded = providers.length - failures.length;
      setError(
        `${succeeded}/${providers.length} clé(s) supprimée(s) — échec pour : ${names} (${errorMessage(failures[0].reason)})`
      );
    }
    void api
      .listApiKeyStatus()
      .then(setApiKeyStatus)
      .catch(() => {});
    setBusy(false);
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

      <input
        ref={importRef}
        type="file"
        accept="application/json,.json"
        hidden
        onChange={(event) => void importData(event.target.files?.[0])}
      />
      <div className="setting-row">
        <div className="setting-row-text">
          <div className="setting-row-label">Sauvegarder ou restaurer les données</div>
          <div className="setting-row-hint">
            Exporte les réglages, statistiques, personnalités et conversations. Les clés API et la licence
            sont exclues.
          </div>
        </div>
        <div style={{ display: "flex", gap: 6 }}>
          <button className="btn btn-sm" onClick={() => void exportData()} disabled={busy}>
            Exporter
          </button>
          <button className="btn btn-sm" onClick={() => importRef.current?.click()} disabled={busy}>
            Importer
          </button>
        </div>
      </div>

      <div className="setting-row setting-row-danger">
        <div className="setting-row-text">
          <div className="setting-row-label">Effacer les données locales</div>
          <div className="setting-row-hint">
            Supprime conversations, statistiques, réglages et personnalités. La licence et les clés API
            restent intactes.
          </div>
        </div>
        <button
          className="btn btn-danger btn-sm"
          onClick={() => setConfirmingClearData(true)}
          disabled={busy}
        >
          Effacer les données
        </button>
      </div>

      <div className="field-hint" style={{ marginTop: 24, textAlign: "center" }}>
        PinLLM · Bêta privée · v{version ?? "…"}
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
      {confirmingClearData && (
        <DangerConfirmModal
          title="Effacer toutes les données locales ?"
          message="Les conversations, statistiques, réglages et personnalités seront supprimés. Exporte une sauvegarde avant de continuer si tu souhaites les conserver."
          confirmLabel="Effacer définitivement"
          onConfirm={() => void clearUserData()}
          onCancel={() => setConfirmingClearData(false)}
        />
      )}
    </div>
  );
}
