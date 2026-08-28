import { useEffect, useState } from "react";

import { api } from "@/lib/tauri";
import { usePinLLMStore } from "@/lib/store";
import { errorMessage } from "@/types";
import TitleBar from "@/components/layout/TitleBar";
import WorkspacePicker from "@/components/workspace/WorkspacePicker";
import ChatView from "@/components/chat/ChatView";
import ActionLog from "@/components/actions/ActionLog";
import ConfirmDialog from "@/components/confirm/ConfirmDialog";
import SettingsPanel from "@/components/settings/SettingsPanel";
import StatsPanel from "@/components/stats/StatsPanel";
import HistoryPanel from "@/components/history/HistoryPanel";
import LicenseGate from "@/components/license/LicenseGate";
import OnboardingTour from "@/components/onboarding/OnboardingTour";

export default function App() {
  const workspace = usePinLLMStore((s) => s.workspace);
  const workspaceLoading = usePinLLMStore((s) => s.workspaceLoading);
  const setWorkspace = usePinLLMStore((s) => s.setWorkspace);
  const setWorkspaceLoading = usePinLLMStore((s) => s.setWorkspaceLoading);
  const setApiKeyStatus = usePinLLMStore((s) => s.setApiKeyStatus);
  const setProviders = usePinLLMStore((s) => s.setProviders);
  const setProvider = usePinLLMStore((s) => s.setProvider);
  const setModel = usePinLLMStore((s) => s.setModel);
  const setMode = usePinLLMStore((s) => s.setMode);
  const settings = usePinLLMStore((s) => s.settings);
  const setSettings = usePinLLMStore((s) => s.setSettings);
  const setSoul = usePinLLMStore((s) => s.setSoul);
  const mode = usePinLLMStore((s) => s.mode);

  const license = usePinLLMStore((s) => s.license);
  const licenseLoading = usePinLLMStore((s) => s.licenseLoading);
  const setLicense = usePinLLMStore((s) => s.setLicense);
  const setLicenseLoading = usePinLLMStore((s) => s.setLicenseLoading);

  // Erreur de démarrage non bloquante (chargement des paramètres/du
  // workspace/des fournisseurs) — affichée en bannière plutôt que silencieuse :
  // avant ce correctif, un échec de `getSettings()` (hors du try/finally qui
  // lève `workspaceLoading`) figeait l'appli sur un écran vide indéfiniment,
  // et un échec de `listProviders()` laissait le sélecteur de fournisseur
  // vide avec le message trompeur "Ajoute ta clé API" — qui n'a rien à voir
  // avec une vraie panne backend.
  const [bootError, setBootError] = useState<string | null>(null);

  useEffect(() => {
    void api
      .getLicenseStatus()
      .then(setLicense)
      .catch(() => {})
      .finally(() => setLicenseLoading(false));
    void api
      .getSoul()
      .then(setSoul)
      .catch(() => {});
    // eslint-disable-next-line react-hooks/exhaustive-deps -- ne doit se déclencher qu'au montage
  }, []);

  useEffect(() => {
    void (async () => {
      try {
        const settings = await api.getSettings();
        setSettings(settings);
        if (settings.defaultMode) setMode(settings.defaultMode);

        if (settings.reopenLastWorkspace) {
          const existing = await api.getWorkspace();
          if (existing) {
            setWorkspace(existing);
          } else {
            const lastPath = await api.getLastWorkspacePath();
            if (lastPath) {
              try {
                setWorkspace(await api.setWorkspace(lastPath));
              } catch {
                // le dossier a pu être déplacé/supprimé depuis la dernière session : on laisse l'utilisateur en choisir un autre
              }
            }
          }
        }

        void api
          .listApiKeyStatus()
          .then(setApiKeyStatus)
          .catch(() => {});
        void api
          .listProviders()
          .then((list) => {
            setProviders(list);
            // setProviders() retombe sur list[0] par défaut — on restaure le
            // dernier fournisseur/modèle utilisés s'ils sont encore valides.
            if (settings.lastProvider && list.some((p) => p.id === settings.lastProvider)) {
              setProvider(settings.lastProvider);
            }
            if (settings.lastModel) setModel(settings.lastModel);
          })
          .catch((e) => setBootError(`Impossible de charger la liste des fournisseurs : ${errorMessage(e)}`));
      } catch (e) {
        setBootError(errorMessage(e));
      } finally {
        setWorkspaceLoading(false);
      }
    })();
    // eslint-disable-next-line react-hooks/exhaustive-deps -- ne doit se déclencher qu'au montage
  }, []);

  // Le mode "chat" n'a besoin d'aucun dossier de travail — seul "work" (accès
  // fichiers/commandes) impose de choisir un workspace avant de continuer.
  const needsWorkspace = mode === "work" && !workspace;

  if (licenseLoading) return null;

  // Aucune licence valide : seul l'écran d'activation est accessible — pas
  // de barre du haut tant qu'il n'y a rien d'autre à y faire.
  if (license.state !== "valid") {
    return (
      <div className="app-shell">
        <LicenseGate />
      </div>
    );
  }

  return (
    <div className="app-shell">
      <TitleBar />
      {bootError && (
        <div className="boot-error-banner" role="alert">
          {bootError}
          <button type="button" className="btn btn-sm btn-ghost" onClick={() => setBootError(null)}>
            Fermer
          </button>
        </div>
      )}
      {workspaceLoading ? null : !settings.onboardingSeen ? (
        <OnboardingTour />
      ) : needsWorkspace ? (
        <WorkspacePicker />
      ) : (
        <div className={`main-layout ${mode === "chat" ? "chat-only" : ""}`}>
          <ChatView />
          {mode === "work" && <ActionLog />}
        </div>
      )}
      <ConfirmDialog />
      <SettingsPanel />
      <StatsPanel />
      <HistoryPanel />
    </div>
  );
}
