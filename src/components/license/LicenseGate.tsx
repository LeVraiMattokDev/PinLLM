import { useState } from "react";

import { api } from "@/lib/tauri";
import { usePinLLMStore } from "@/lib/store";
import { errorMessage } from "@/types";
import { IconLock } from "@/components/icons";
import pinLlmLogo from "@/assets/pinllm-logo.png";

export default function LicenseGate() {
  const setLicense = usePinLLMStore((s) => s.setLicense);
  const [value, setValue] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function activate() {
    if (!value.trim()) return;
    setError(null);
    setBusy(true);
    try {
      const status = await api.activateLicense(value.trim());
      setLicense(status);
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="workspace-picker license-gate">
      <div className="picker-icon">
        <img className="picker-logo" src={pinLlmLogo} alt="" aria-hidden="true" />
      </div>
      <h1>Activer PinLLM</h1>
      <p className="field-hint" style={{ marginBottom: 4 }}>
        Agent IA de bureau multi-fournisseur (BYOK) — ta propre clé API, chez le fournisseur de ton choix,
        jamais routée par un serveur tiers.
      </p>
      <p>
        Colle ta clé de licence ci-dessous — elle est vérifiée en ligne auprès de LicenseGate. Une fois
        activée, l'appli reste utilisable hors-ligne (revérification périodique quand une connexion est
        disponible).
      </p>
      <textarea
        aria-label="Clé de licence PinLLM"
        className="license-key-input"
        rows={2}
        placeholder="Colle ici ta clé de licence…"
        value={value}
        onChange={(e) => setValue(e.target.value)}
        autoComplete="off"
        spellCheck={false}
      />
      <button className="btn btn-primary" onClick={() => void activate()} disabled={busy || !value.trim()}>
        {busy ? "Vérification…" : "Activer"}
      </button>
      {error && (
        <p style={{ color: "var(--danger)", marginTop: 12, fontSize: 13 }} role="alert">
          {error}
        </p>
      )}
      <div className="security-note">
        <IconLock width={16} height={16} style={{ flexShrink: 0, marginTop: 2 }} />
        <div>
          <strong>Vérification LicenseGate.</strong> La clé est validée auprès de l'API de LicenseGate
          (licensegate.io) ; la signature de sa réponse est en plus contrôlée localement pour détecter toute
          altération. Une connexion internet est nécessaire pour cette première activation.
        </div>
      </div>
    </div>
  );
}
