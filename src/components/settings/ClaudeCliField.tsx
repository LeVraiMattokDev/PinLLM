import { useState } from "react";

import { api } from "@/lib/tauri";
import { errorMessage, type ProviderInfo } from "@/types";

/**
 * Rangée dédiée pour "Claude Code (claude -p)" — volontairement distincte
 * d'ApiKeyField : ce fournisseur n'a pas de clé API à gérer (authentification
 * déjà assurée par la CLI elle-même, via `claude login`), donc afficher le
 * champ "clé" habituel serait trompeur (l'utilisateur pourrait y coller sa
 * clé Anthropic en pensant qu'elle sert à quelque chose ici).
 */
export default function ClaudeCliField({ provider }: { provider: ProviderInfo }) {
  const [path, setPath] = useState(provider.baseUrl);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);

  async function savePath() {
    setBusy(true);
    setError(null);
    setSaved(false);
    try {
      await api.setProviderBaseUrl(provider.id, path);
      setSaved(true);
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="field provider-field">
      <label htmlFor="claude-cli-path">{provider.name}</label>
      <div className="field-hint">
        Utilise ta CLI Claude Code déjà installée sur cette machine — authentification gérée par elle (lance{" "}
        <code>claude login</code> dans un terminal si ce n'est pas déjà fait), aucune clé à saisir ici.
      </div>

      <div className="field-row" style={{ marginTop: 8 }}>
        <input
          id="claude-cli-path"
          type="text"
          placeholder="claude"
          value={path}
          onChange={(e) => {
            setPath(e.target.value);
            setSaved(false);
          }}
        />
        <button className="btn btn-sm" onClick={() => void savePath()} disabled={busy}>
          Enregistrer
        </button>
      </div>
      <div className="field-hint">
        Nom ou chemin de l'exécutable <code>claude</code> — laisse "claude" si la CLI est accessible depuis le
        PATH (cas normal après une installation standard).
      </div>
      {saved && (
        <div className="field-hint" style={{ color: "var(--success)" }}>
          Enregistré.
        </div>
      )}
      {error && (
        <div className="field-hint" style={{ color: "var(--danger)" }}>
          {error}
        </div>
      )}

      <div className="field-hint" style={{ marginTop: 10 }}>
        <strong>Mode Work.</strong> Claude Code agit directement dans le dossier de travail — lecture,
        écriture et commandes shell exécutées par lui-même, sans passer par les confirmations habituelles de
        PinLLM (limitation de sa CLI : elle ne peut pas renvoyer ses actions pour confirmation individuelle).
        Le journal d'actions reste vide pour ce fournisseur — ce n'est pas un signe de blocage.
      </div>
    </div>
  );
}
