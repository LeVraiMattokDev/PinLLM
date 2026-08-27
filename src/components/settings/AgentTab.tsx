import { useState } from "react";

import type { AppSettings } from "@/types";
import Switch from "./Switch";
import DangerConfirmModal from "./DangerConfirmModal";

interface Props {
  settings: AppSettings;
  onChange: (patch: Partial<AppSettings>) => void;
}

export default function AgentTab({ settings, onChange }: Props) {
  const [confirmingAutoApprove, setConfirmingAutoApprove] = useState(false);

  function handleAutoApproveChange(checked: boolean) {
    // Désactiver ne demande pas confirmation — seule l'activation, qui
    // affaiblit une garantie de sécurité, en a besoin (voir DangerConfirmModal).
    if (checked) {
      setConfirmingAutoApprove(true);
      return;
    }
    onChange({ autoApproveWork: false });
  }

  return (
    <div>
      <h4 className="settings-section-title">Agent</h4>
      <p className="settings-section-desc">Réglages de la boucle agentique (mode Work) et des appels LLM.</p>

      <div className="setting-row setting-row-danger">
        <div className="setting-row-text">
          <div className="setting-row-label">
            Mode automatique <span className="badge badge-danger">Work</span>
          </div>
          <div className="setting-row-hint">
            Supprime la confirmation avant création/modification de fichier et exécution de commande shell —
            l'agent agit seul dans le dossier de travail. Le sandboxing au dossier reste actif ; la
            confirmation, elle, disparaît entièrement tant que ce réglage est activé.
          </div>
        </div>
        <Switch
          label="Mode automatique"
          checked={settings.autoApproveWork}
          onChange={handleAutoApproveChange}
        />
      </div>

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

      <div className="setting-row" style={settings.autoApproveWork ? { opacity: 0.5 } : undefined}>
        <div className="setting-row-text">
          <div className="setting-row-label">Aussi demander confirmation pour les lectures</div>
          <div className="setting-row-hint">
            {settings.autoApproveWork
              ? "Sans effet tant que le mode automatique est activé ci-dessus : plus aucune confirmation n'est demandée, lectures comprises."
              : "Étend la confirmation — déjà obligatoire pour créer/modifier un fichier ou exécuter une commande — aux lectures de fichier et listages de dossier. Purement additif : ce réglage seul ne peut pas désactiver les confirmations déjà obligatoires."}
          </div>
        </div>
        <Switch
          label="Aussi demander confirmation pour les lectures"
          checked={settings.confirmReads}
          onChange={(checked) => onChange({ confirmReads: checked })}
          disabled={settings.autoApproveWork}
        />
      </div>

      {confirmingAutoApprove && (
        <DangerConfirmModal
          title="Activer le mode automatique ?"
          message={
            "En mode Work, l'agent créera/modifiera des fichiers et exécutera des commandes shell dans ton " +
            "dossier de travail SANS te demander confirmation au préalable — y compris si tu as aussi activé " +
            "la confirmation pour les lectures.\n\n" +
            "Le sandboxing au dossier de travail reste actif (l'agent ne peut toujours pas sortir du dossier " +
            "choisi), mais plus aucune revue humaine n'a lieu avant qu'une action ne s'exécute.\n\n" +
            "Ce réglage n'est pas encore enregistré tant que tu n'as pas cliqué \"Enregistrer\" en bas du panneau."
          }
          confirmLabel="Activer"
          onConfirm={() => {
            setConfirmingAutoApprove(false);
            onChange({ autoApproveWork: true });
          }}
          onCancel={() => setConfirmingAutoApprove(false)}
        />
      )}
    </div>
  );
}
