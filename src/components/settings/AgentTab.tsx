import { useState } from "react";

import type { AppSettings } from "@/types";
import { usePinLLMStore } from "@/lib/store";
import Switch from "./Switch";
import DangerConfirmModal from "./DangerConfirmModal";

interface Props {
  settings: AppSettings;
  onChange: (patch: Partial<AppSettings>) => void;
}

export default function AgentTab({ settings, onChange }: Props) {
  const [confirmingAutoApprove, setConfirmingAutoApprove] = useState(false);
  const [confirmingShell, setConfirmingShell] = useState(false);
  const [routeKeywords, setRouteKeywords] = useState("");
  const provider = usePinLLMStore((state) => state.provider);
  const model = usePinLLMStore((state) => state.model);

  return (
    <div>
      <h4 className="settings-section-title">Agent</h4>
      <p className="settings-section-desc">Réglages de la boucle agentique et des appels LLM.</p>

      <div className="field">
        <label htmlFor="agent-profile">Profil de réponse</label>
        <select
          id="agent-profile"
          value={settings.agentProfile}
          onChange={(event) => onChange({ agentProfile: event.target.value as AppSettings["agentProfile"] })}
        >
          <option value="balanced">Équilibré</option>
          <option value="concise">Concis</option>
          <option value="deep">Analyse approfondie</option>
          <option value="coding">Développement logiciel</option>
        </select>
      </div>

      <div className="field">
        <label>Modèles de comparaison</label>
        <div className="field-hint">Le modèle actif est toujours inclus. Ajoute ici les autres cibles.</div>
        <button
          type="button"
          className="btn btn-sm"
          disabled={
            !provider ||
            !model ||
            settings.comparisonTargets.some(
              (target) => target.provider === provider && target.model === model
            )
          }
          onClick={() =>
            onChange({ comparisonTargets: [...settings.comparisonTargets, { provider, model }] })
          }
        >
          Ajouter le modèle actif
        </button>
        <div className="pending-attachments">
          {settings.comparisonTargets.map((target) => (
            <button
              type="button"
              className="attachment-chip"
              key={`${target.provider}:${target.model}`}
              onClick={() =>
                onChange({
                  comparisonTargets: settings.comparisonTargets.filter(
                    (item) => item.provider !== target.provider || item.model !== target.model
                  ),
                })
              }
            >
              {target.provider} / {target.model} ×
            </button>
          ))}
        </div>
      </div>

      <div className="field">
        <label htmlFor="route-keywords">Routing par mots-clés vers le modèle actif</label>
        <input
          id="route-keywords"
          value={routeKeywords}
          placeholder="code, bug, TypeScript"
          onChange={(event) => setRouteKeywords(event.target.value)}
        />
        <button
          type="button"
          className="btn btn-sm"
          disabled={!provider || !model || !routeKeywords.trim()}
          onClick={() => {
            const keywords = routeKeywords
              .split(",")
              .map((item) => item.trim())
              .filter(Boolean);
            onChange({ routingRules: [...settings.routingRules, { provider, model, keywords }] });
            setRouteKeywords("");
          }}
        >
          Ajouter la règle
        </button>
        {settings.routingRules.map((rule, index) => (
          <div className="setting-row" key={`${rule.provider}:${rule.model}:${index}`}>
            <div className="setting-row-text">
              <div className="setting-row-label">{rule.keywords.join(", ")}</div>
              <div className="setting-row-hint">
                {rule.provider} / {rule.model}
              </div>
            </div>
            <button
              type="button"
              className="btn btn-sm btn-ghost"
              onClick={() =>
                onChange({
                  routingRules: settings.routingRules.filter((_, itemIndex) => itemIndex !== index),
                })
              }
            >
              Retirer
            </button>
          </div>
        ))}
      </div>

      <div className="setting-row setting-row-danger">
        <div className="setting-row-text">
          <div className="setting-row-label">
            Mode automatique <span className="badge badge-danger">Work</span>
          </div>
          <div className="setting-row-hint">
            Supprime les confirmations pour les outils fichier. Les commandes shell ont une autorisation
            séparée.
          </div>
        </div>
        <Switch
          label="Mode automatique"
          checked={settings.autoApproveWork}
          onChange={(checked) => {
            if (checked) setConfirmingAutoApprove(true);
            else onChange({ autoApproveWork: false });
          }}
        />
      </div>

      <div className="setting-row setting-row-danger">
        <div className="setting-row-text">
          <div className="setting-row-label">Auto-approuver les commandes shell</div>
          <div className="setting-row-hint">
            Une commande shell peut agir hors du dossier de travail. Cette option est indépendante du mode
            automatique des fichiers.
          </div>
        </div>
        <Switch
          label="Auto-approuver les commandes shell"
          checked={settings.autoApproveShell}
          onChange={(checked) => {
            if (checked) setConfirmingShell(true);
            else onChange({ autoApproveShell: false });
          }}
        />
      </div>

      <div className="field">
        <label htmlFor="max-iterations">Nombre maximal d'itérations d'outils</label>
        <input
          id="max-iterations"
          type="number"
          min={5}
          max={50}
          value={settings.maxToolIterations}
          onChange={(e) => {
            const n = Number(e.target.value);
            if (Number.isFinite(n)) onChange({ maxToolIterations: Math.min(50, Math.max(5, Math.round(n))) });
          }}
        />
      </div>

      <div className="setting-row">
        <div className="setting-row-text">
          <div className="setting-row-label">Réessayer automatiquement après un échec</div>
          <div className="setting-row-hint">
            Effectue jusqu'à deux nouvelles tentatives avec un délai progressif. Une réponse déjà commencée n'est
            jamais rejouée afin d'éviter les doublons.
          </div>
        </div>
        <Switch
          label="Réessayer automatiquement après un échec"
          checked={settings.autoRetryOnFailure}
          onChange={(checked) => onChange({ autoRetryOnFailure: checked })}
        />
      </div>

      <div className="field">
        <label htmlFor="context-budget">Budget de contexte approximatif</label>
        <input
          id="context-budget"
          type="number"
          min={4000}
          max={1000000}
          step={1000}
          value={settings.contextBudgetTokens}
          onChange={(e) => onChange({ contextBudgetTokens: Math.max(4000, Number(e.target.value) || 32000) })}
        />
        <div className="field-hint">Les anciens tours sont retirés automatiquement au-delà de ce budget.</div>
      </div>

      <div className="field">
        <label htmlFor="tool-output-limit">Sortie maximale d'un outil dans le contexte</label>
        <input
          id="tool-output-limit"
          type="number"
          min={1000}
          max={200000}
          step={1000}
          value={settings.maxToolOutputChars}
          onChange={(e) => onChange({ maxToolOutputChars: Math.max(1000, Number(e.target.value) || 20000) })}
        />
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
          onChange={(e) => onChange({ temperature: e.target.value === "" ? null : Number(e.target.value) })}
        />
      </div>

      <div className="setting-row" style={settings.autoApproveWork ? { opacity: 0.5 } : undefined}>
        <div className="setting-row-text">
          <div className="setting-row-label">Demander confirmation pour les lectures</div>
          <div className="setting-row-hint">
            {settings.autoApproveWork
              ? "Sans effet tant que le mode automatique des fichiers est actif."
              : "Demande une confirmation avant de lire un fichier ou de lister un dossier."}
          </div>
        </div>
        <Switch
          label="Demander confirmation pour les lectures"
          checked={settings.confirmReads}
          onChange={(checked) => onChange({ confirmReads: checked })}
          disabled={settings.autoApproveWork}
        />
      </div>

      {confirmingAutoApprove && (
        <DangerConfirmModal
          title="Activer le mode automatique ?"
          message="L'agent pourra lire, créer et modifier des fichiers sans confirmation. Les commandes shell restent régies par leur option séparée."
          confirmLabel="Activer"
          onConfirm={() => {
            setConfirmingAutoApprove(false);
            onChange({ autoApproveWork: true });
          }}
          onCancel={() => setConfirmingAutoApprove(false)}
        />
      )}
      {confirmingShell && (
        <DangerConfirmModal
          title="Auto-approuver le shell ?"
          message="Une commande shell peut lire, modifier ou supprimer des données hors du dossier de travail. Active uniquement cette option si tu acceptes que l'agent exécute ces commandes sans revue."
          confirmLabel="Activer pour le shell"
          onConfirm={() => {
            setConfirmingShell(false);
            onChange({ autoApproveShell: true });
          }}
          onCancel={() => setConfirmingShell(false)}
        />
      )}
    </div>
  );
}
