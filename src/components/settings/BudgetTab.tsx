import { useState } from "react";

import { api } from "@/lib/tauri";
import { errorMessage, type AppSettings } from "@/types";
import DangerConfirmModal from "./DangerConfirmModal";

interface Props {
  settings: AppSettings;
  onChange: (patch: Partial<AppSettings>) => void;
}

export default function BudgetTab({ settings, onChange }: Props) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [done, setDone] = useState(false);
  const [confirmingReset, setConfirmingReset] = useState(false);

  async function resetStats() {
    setConfirmingReset(false);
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
            const n = raw === "" ? null : Number(raw);
            // 0 (ou négatif, ex. collé/tapé malgré min=0) traité comme
            // "aucune alerte" plutôt que comme un seuil valide : sinon
            // `monthCostUsd >= 0` est toujours vrai, épinglant la bannière
            // en permanence dès le premier centime dépensé.
            onChange({ monthlyBudgetUsd: n != null && n > 0 ? n : null });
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
        <button className="btn btn-danger btn-sm" onClick={() => setConfirmingReset(true)} disabled={busy}>
          Réinitialiser
        </button>
      </div>

      {confirmingReset && (
        <DangerConfirmModal
          title="Réinitialiser les statistiques ?"
          message="Efface définitivement tout l'historique de statistiques (tokens, coûts, actions). Cette action est irréversible."
          confirmLabel="Réinitialiser"
          onConfirm={() => void resetStats()}
          onCancel={() => setConfirmingReset(false)}
        />
      )}
    </div>
  );
}
