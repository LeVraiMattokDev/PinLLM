import type { AppSettings } from "@/types";
import Switch from "./Switch";

interface Props {
  settings: AppSettings;
  onChange: (patch: Partial<AppSettings>) => void;
}

export default function AgentTab({ settings, onChange }: Props) {
  return (
    <div>
      <h4 className="settings-section-title">Agent</h4>
      <p className="settings-section-desc">Réglages de la boucle agentique (mode Work) et des appels LLM.</p>

      <div className="field">
        <label htmlFor="max-iterations">Nombre max d'itérations d'outils</label>
        <input
          id="max-iterations"
          type="number"
          min={5}
          max={50}
          value={settings.maxToolIterations}
          onChange={(e) => {
            const n = Number(e.target.value);
            if (Number.isFinite(n)) {
              onChange({ maxToolIterations: Math.min(50, Math.max(5, Math.round(n))) });
            }
          }}
        />
        <div className="field-hint">
          Plafond de sécurité contre les boucles infinies — l'agent s'arrête et te rend la main au-delà.
        </div>
      </div>

      <div className="field">
        <label htmlFor="temperature">Température</label>
        <input
          id="temperature"
          type="number"
          min={0}
          max={2}
          step={0.1}
          placeholder="laisser le fournisseur décider"
          value={settings.temperature ?? ""}
          onChange={(e) => {
            const raw = e.target.value;
            onChange({ temperature: raw === "" ? null : Number(raw) });
          }}
        />
        <div className="field-hint">
          0–2 selon le fournisseur ; Anthropic limite à 0–1 (une valeur trop élevée sera refusée par l'API
          avec un message d'erreur explicite, jamais corrigée silencieusement ici).
        </div>
      </div>

      <div className="setting-row">
        <div className="setting-row-text">
          <div className="setting-row-label">Aussi demander confirmation pour les lectures</div>
          <div className="setting-row-hint">
            Étend la confirmation — déjà obligatoire pour créer/modifier un fichier ou exécuter une commande —
            aux lectures de fichier et listages de dossier. Purement additif : ce réglage ne peut pas
            désactiver les confirmations déjà obligatoires.
          </div>
        </div>
        <Switch
          label="Aussi demander confirmation pour les lectures"
          checked={settings.confirmReads}
          onChange={(checked) => onChange({ confirmReads: checked })}
        />
      </div>
    </div>
  );
}
