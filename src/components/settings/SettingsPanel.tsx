import { useCallback, useState, type CSSProperties } from "react";

import { api } from "@/lib/tauri";
import { usePinLLMStore } from "@/lib/store";
import { errorMessage, type AppSettings } from "@/types";
import GeneralTab from "./GeneralTab";
import ProvidersTab from "./ProvidersTab";
import AgentTab from "./AgentTab";
import PersonalityTab from "./PersonalityTab";
import BudgetTab from "./BudgetTab";
import LicenseTab from "./LicenseTab";
import PrivacyTab from "./PrivacyTab";
import MemoryTab from "./MemoryTab";
import PluginsTab from "./PluginsTab";
import TasksTab from "./TasksTab";
import DangerConfirmModal from "./DangerConfirmModal";
import { useDialogFocus } from "@/lib/useDialogFocus";

type TabId =
  | "general"
  | "providers"
  | "agent"
  | "memory"
  | "plugins"
  | "tasks"
  | "personality"
  | "budget"
  | "license"
  | "privacy";

/** Champs ambiants (écrits par TitleBar.tsx, jamais par un onglet) — voir leur usage plus bas. */
function withoutAmbientFields(s: AppSettings): Omit<AppSettings, "lastProvider" | "lastModel"> {
  const rest = { ...s };
  delete (rest as Partial<AppSettings>).lastProvider;
  delete (rest as Partial<AppSettings>).lastModel;
  return rest;
}

const TABS: Array<{ id: TabId; label: string }> = [
  { id: "general", label: "Général" },
  { id: "providers", label: "Fournisseurs" },
  { id: "agent", label: "Agent" },
  { id: "memory", label: "Mémoire" },
  { id: "plugins", label: "Plugins" },
  { id: "tasks", label: "Tâches" },
  { id: "personality", label: "Personnalité" },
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
  const [personalityDirty, setPersonalityDirty] = useState(false);
  const [confirmingClose, setConfirmingClose] = useState(false);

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
      setConfirmingClose(false);
    }
  }

  const patchDraft = useCallback((patch: Partial<AppSettings>) => {
    setDraft((d) => ({ ...d, ...patch }));
  }, []);

  // Bypass volontaire du brouillon/bouton Enregistrer : "Revoir la
  // présentation" doit reprendre effet immédiatement (fermer ce panneau
  // pour laisser place à OnboardingTour), pas rester en attente d'un clic
  // sur Enregistrer comme le reste de cet onglet.
  function replayOnboarding() {
    const next = { ...storedSettings, onboardingSeen: false };
    setStoredSettings(next);
    void api.saveSettings(next).catch(() => {});
    setOpen(false);
  }

  // lastProvider/lastModel ne sont édités par aucun onglet — TitleBar.tsx
  // les écrit directement sur `settings` en tâche de fond, y compris
  // pendant que ce panneau reste ouvert. Les exclure de la comparaison
  // "dirty" et toujours reprendre leur toute dernière valeur à
  // l'enregistrement évite qu'un Save déclenché pour un tout autre champ
  // n'écrase silencieusement un changement ambiant survenu entre-temps.
  const dirty =
    JSON.stringify(withoutAmbientFields(draft)) !== JSON.stringify(withoutAmbientFields(storedSettings));
  const anyDirty = dirty || personalityDirty;

  // Overlay et "Fermer" passent tous deux par ici : avec des modifications
  // non enregistrées (brouillon général OU personnalité — deux sauvegardes
  // indépendantes, voir plus haut), on demande confirmation avant de tout
  // abandonner plutôt que de fermer silencieusement (retour utilisateur :
  // un clic légèrement à côté de la modale perdait le travail sans prévenir).
  function requestClose() {
    if (anyDirty) {
      setConfirmingClose(true);
    } else {
      setOpen(false);
    }
  }

  const dialogRef = useDialogFocus(open, requestClose);

  if (!open) return null;

  async function save() {
    setSaving(true);
    setSaveError(null);
    try {
      const payload: AppSettings = {
        ...draft,
        lastProvider: storedSettings.lastProvider,
        lastModel: storedSettings.lastModel,
      };
      await api.saveSettings(payload);
      setStoredSettings(payload);
    } catch (e) {
      setSaveError(errorMessage(e));
    } finally {
      setSaving(false);
    }
  }

  return (
    <div className="modal-overlay" onClick={requestClose}>
      <div
        ref={dialogRef}
        className="modal modal-xl"
        role="dialog"
        aria-modal="true"
        aria-labelledby="settings-dialog-title"
        tabIndex={-1}
        onClick={(e) => e.stopPropagation()}
      >
        <div className="modal-header">
          <h3 id="settings-dialog-title">Paramètres</h3>
        </div>
        <div className="settings-body">
          <div
            className="settings-nav"
            style={{ "--tab-index": TABS.findIndex((item) => item.id === tab) } as CSSProperties}
          >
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
            {tab === "general" && (
              <GeneralTab settings={draft} onChange={patchDraft} onReplayOnboarding={replayOnboarding} />
            )}
            {/* Reste monté (juste masqué) plutôt que démonté comme les autres onglets :
                ApiKeyField garde sa saisie en cours dans un état local non lifté — un
                démontage la perdrait silencieusement en changeant d'onglet. */}
            <div style={{ display: tab === "providers" ? "block" : "none" }}>
              <ProvidersTab />
            </div>
            {tab === "agent" && <AgentTab settings={draft} onChange={patchDraft} />}
            {tab === "memory" && <MemoryTab />}
            {tab === "plugins" && <PluginsTab />}
            {tab === "tasks" && <TasksTab />}
            <div style={{ display: tab === "personality" ? "block" : "none" }}>
              <PersonalityTab onDirtyChange={setPersonalityDirty} />
            </div>
            {tab === "budget" && <BudgetTab settings={draft} onChange={patchDraft} />}
            {tab === "license" && <LicenseTab />}
            {tab === "privacy" && <PrivacyTab />}
          </div>
        </div>
        <div className="modal-footer">
          {saveError && (
            <span style={{ color: "var(--danger)", fontSize: 12.5, marginRight: "auto" }}>{saveError}</span>
          )}
          <button className="btn btn-ghost" onClick={requestClose}>
            Fermer
          </button>
          <button className="btn btn-primary" onClick={() => void save()} disabled={!dirty || saving}>
            {saving ? "Enregistrement…" : "Enregistrer"}
          </button>
        </div>
      </div>

      {confirmingClose && (
        <DangerConfirmModal
          title="Fermer sans enregistrer ?"
          message="Des modifications ne sont pas enregistrées — elles seront perdues."
          confirmLabel="Fermer sans enregistrer"
          onConfirm={() => {
            setConfirmingClose(false);
            setOpen(false);
          }}
          onCancel={() => setConfirmingClose(false)}
        />
      )}
    </div>
  );
}
