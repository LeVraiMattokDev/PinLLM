import { useCallback, useState } from "react";

import { api } from "@/lib/tauri";
import { usePinLLMStore } from "@/lib/store";
import { errorMessage, type AppSettings } from "@/types";
import GeneralTab from "./GeneralTab";
import ProvidersTab from "./ProvidersTab";
import AgentTab from "./AgentTab";
import BudgetTab from "./BudgetTab";
import LicenseTab from "./LicenseTab";
import PrivacyTab from "./PrivacyTab";

type TabId = "general" | "providers" | "agent" | "budget" | "license" | "privacy";

const TABS: Array<{ id: TabId; label: string }> = [
  { id: "general", label: "Général" },
  { id: "providers", label: "Fournisseurs" },
  { id: "agent", label: "Agent" },
  { id: "budget", label: "Statistiques & budget" },
  { id: "license", label: "Licence" },
  { id: "privacy", label: "Confidentialité" },
];

export default function SettingsPanel() {
  const open = usePinLLMStore((s) => s.settingsOpen);
  const setOpen = usePinLLMStore((s) => s.setSettingsOpen);
  const storedSettings = usePinLLMStore((s) => s.settings);
  const setStoredSettings = usePinLLMStore((s) => s.setSettings);

  const [tab, setTab] = useState<TabId>("general");
  const [draft, setDraft] = useState<AppSettings>(storedSettings);
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);

  // Re-seed le brouillon à l'ouverture — ajusté pendant le rendu plutôt que
  // dans un effect (voir la doc React "adjusting state when a prop changes")
  // pour éviter un rendu intermédiaire avec les anciennes valeurs.
  const [prevOpen, setPrevOpen] = useState(open);
  if (open !== prevOpen) {
    setPrevOpen(open);
    if (open) {
      setDraft(storedSettings);
      setTab("general");
      setSaveError(null);
    }
  }

  const patchDraft = useCallback((patch: Partial<AppSettings>) => {
    setDraft((d) => ({ ...d, ...patch }));
  }, []);

  if (!open) return null;

  const dirty = JSON.stringify(draft) !== JSON.stringify(storedSettings);

  async function save() {
    setSaving(true);
    setSaveError(null);
    try {
      await api.saveSettings(draft);
      setStoredSettings(draft);
    } catch (e) {
      setSaveError(errorMessage(e));
    } finally {
      setSaving(false);
    }
  }

  return (
    <div className="modal-overlay" onClick={() => setOpen(false)}>
      <div className="modal modal-xl" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h3>Paramètres</h3>
        </div>
        <div className="settings-body">
          <div className="settings-nav">
            {TABS.map((t) => (
              <button
                key={t.id}
                className={`settings-nav-btn ${tab === t.id ? "active" : ""}`}
                onClick={() => setTab(t.id)}
              >
                {t.label}
              </button>
            ))}
          </div>
          <div className="settings-content">
            {tab === "general" && <GeneralTab settings={draft} onChange={patchDraft} />}
            {tab === "providers" && <ProvidersTab />}
            {tab === "agent" && <AgentTab settings={draft} onChange={patchDraft} />}
            {tab === "budget" && <BudgetTab settings={draft} onChange={patchDraft} />}
            {tab === "license" && <LicenseTab />}
            {tab === "privacy" && <PrivacyTab />}
          </div>
        </div>
        <div className="modal-footer">
          {saveError && (
            <span style={{ color: "var(--danger)", fontSize: 12.5, marginRight: "auto" }}>{saveError}</span>
          )}
          <button className="btn btn-ghost" onClick={() => setOpen(false)}>
            Fermer
          </button>
          <button className="btn btn-primary" onClick={() => void save()} disabled={!dirty || saving}>
            {saving ? "Enregistrement…" : "Enregistrer"}
          </button>
        </div>
      </div>
    </div>
  );
}
