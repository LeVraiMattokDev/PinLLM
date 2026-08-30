import type { AppSettings } from "@/types";
import Switch from "./Switch";

interface Props {
  settings: AppSettings;
  onChange: (patch: Partial<AppSettings>) => void;
  onReplayOnboarding: () => void;
}

export default function GeneralTab({ settings, onChange, onReplayOnboarding }: Props) {
  return (
    <div>
      <h4 className="settings-section-title">Général</h4>
      <p className="settings-section-desc">Comportement de l'appli au lancement.</p>

      <div className="setting-row">
        <div className="setting-row-text">
          <div className="setting-row-label">Rouvrir le dernier dossier de travail au démarrage</div>
          <div className="setting-row-hint">
            Si désactivé, l'écran de sélection de dossier s'affiche à chaque lancement en mode Work.
          </div>
        </div>
        <Switch
          label="Rouvrir le dernier dossier de travail au démarrage"
          checked={settings.reopenLastWorkspace}
          onChange={(checked) => onChange({ reopenLastWorkspace: checked })}
        />
      </div>

      <div className="setting-row">
        <div className="setting-row-text">
          <div className="setting-row-label">Mode par défaut au lancement</div>
          <div className="setting-row-hint">Chat, Work ou Comparer plusieurs modèles en parallèle.</div>
        </div>
        <select
          aria-label="Mode par défaut au lancement"
          className="select-inline"
          value={settings.defaultMode ?? "work"}
          onChange={(e) => onChange({ defaultMode: e.target.value as AppSettings["defaultMode"] })}
        >
          <option value="work">Work</option>
          <option value="chat">Chat</option>
          <option value="compare">Comparer</option>
        </select>
      </div>

      <div className="setting-row">
        <div className="setting-row-text">
          <div className="setting-row-label">Présentation de PinLLM</div>
          <div className="setting-row-hint">Revoir le tutoriel affiché au tout premier lancement.</div>
        </div>
        <button className="btn btn-sm" onClick={onReplayOnboarding}>
          Revoir la présentation
        </button>
      </div>
    </div>
  );
}
