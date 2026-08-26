import { useState } from "react";

import { api } from "@/lib/tauri";
import { errorMessage, type AppSettings } from "@/types";

interface Props {
  settings: AppSettings;
  onChange: (patch: Partial<AppSettings>) => void;
}

export default function BudgetTab({ settings, onChange }: Props) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [done, setDone] = useState(false);

  async function resetStats() {
    const confirmed = window.confirm(
      "Effacer définitivement tout l'historique de statistiques (tokens, coûts, actions) ? Cette action est irréversible."
    );
    if (!confirmed) return;
    setBusy(true);
    setError(null);
    setDone(false);
    try {
      await api.resetUsageStats();
      setDone(true);
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div>
      <h4 className="settings-section-title">Statistiques & budget</h4>
      <p className="settings-section-desc">Alerte de dépense et gestion de l'historique d'usage.</p>

      <div className="field">
        <label htmlFor="budget">Alerte budget mensuel (USD)</label>
        <input
          id="budget"
          type="number"
          min={0}
          step={1}
          placeholder="aucune alerte"
          value={settings.monthlyBudgetUsd ?? ""}
          onChange={(e) => {
            const raw = e.target.value;
            onChange({ monthlyBudgetUsd: raw === "" ? null : Number(raw) });
          }}
        />
        <div className="field-hint">
          Un bandeau d'avertissement s'affiche dans le panneau Statistiques une fois ce seuil dépassé ce
          mois-ci.
        </div>
      </div>

      <div className="setting-row">
        <div className="setting-row-text">
          <div className="setting-row-label">Réinitialiser les statistiques</div>
          <div className="setting-row-hint">
            Efface tout l'historique de tokens, coûts et actions. Irréversible.
            {done && <span style={{ color: "var(--success)" }}> Statistiques réinitialisées.</span>}
            {error && <span style={{ color: "var(--danger)" }}> {error}</span>}
          </div>
        </div>
        <button className="btn btn-danger btn-sm" onClick={() => void resetStats()} disabled={busy}>
          Réinitialiser
        </button>
      </div>
    </div>
  );
}
