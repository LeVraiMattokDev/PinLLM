import { useEffect, useState } from "react";

import { api } from "@/lib/tauri";
import { usePinLLMStore } from "@/lib/store";
import { errorMessage } from "@/types";

interface Props {
  /**
   * Reporte l'état "modifications non enregistrées" de cet onglet au panneau
   * parent — sinon fermer Paramètres (overlay ou "Fermer") abandonnait
   * silencieusement tout texte de personnalité tapé mais pas encore
   * enregistré via SON PROPRE bouton "Enregistrer" (cet onglet a son état et
   * sa sauvegarde indépendants du brouillon `AppSettings` du reste du panneau).
   */
  onDirtyChange: (dirty: boolean) => void;
}

/**
 * Onglet autonome (pas branché sur le draft `AppSettings` partagé du reste
 * des onglets) : `soul.md` est un fichier séparé, avec ses propres commandes
 * `get_soul`/`save_soul` (voir soul.rs) — même raisonnement que ProvidersTab,
 * qui gère aussi son propre état plutôt que de forcer ces données dans le
 * même objet que "Général"/"Agent".
 */
export default function PersonalityTab({ onDirtyChange }: Props) {
  const soul = usePinLLMStore((s) => s.soul);
  const setSoul = usePinLLMStore((s) => s.setSoul);

  const [chat, setChat] = useState(soul.chat);
  const [work, setWork] = useState(soul.work);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);

  const dirty = chat !== soul.chat || work !== soul.work;
  useEffect(() => onDirtyChange(dirty), [dirty, onDirtyChange]);

  async function save() {
    setSaving(true);
    setError(null);
    setSaved(false);
    try {
      await api.saveSoul(chat, work);
      setSoul({ chat, work });
      setSaved(true);
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setSaving(false);
    }
  }

  return (
    <div>
      <h4 className="settings-section-title">Personnalité</h4>
      <p className="settings-section-desc">
        Instructions système personnalisées, ajoutées après les règles obligatoires de l'agent (sandboxing,
        confirmation avant action — jamais désactivables via ce réglage). Stocké dans un fichier{" "}
        <code>soul.md</code> éditable aussi hors de l'app.
      </p>

      <div className="field">
        <label htmlFor="soul-chat">Mode Chat</label>
        <textarea
          id="soul-chat"
          className="soul-textarea"
          placeholder="Ex. : Réponds toujours en tutoyant, avec des exemples concrets."
          value={chat}
          onChange={(e) => setChat(e.target.value)}
        />
        <div className="field-hint">
          Le mode Chat n'a aucun prompt système par défaut — ce texte, si non vide, en devient un.
        </div>
      </div>

      <div className="field">
        <label htmlFor="soul-work">Mode Work</label>
        <textarea
          id="soul-work"
          className="soul-textarea"
          placeholder="Ex. : Priorise toujours l'ajout de tests avant de conclure une tâche."
          value={work}
          onChange={(e) => setWork(e.target.value)}
        />
        <div className="field-hint">Ajouté à la suite du prompt système existant du mode Work.</div>
      </div>

      <div className="field-row">
        <button className="btn btn-primary" onClick={() => void save()} disabled={!dirty || saving}>
          {saving ? "Enregistrement…" : "Enregistrer"}
        </button>
        {saved && !dirty && <span className="field-hint">Enregistré.</span>}
      </div>
      {error && (
        <div className="field-hint" style={{ color: "var(--danger)" }}>
          {error}
        </div>
      )}
    </div>
  );
}
