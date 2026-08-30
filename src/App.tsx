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
import UpdateBanner from "@/components/layout/UpdateBanner";
import AppSidebar from "@/components/layout/AppSidebar";
import ProductWorkspace from "@/components/product/ProductWorkspace";
import pinLlmLogo from "@/assets/pinllm-logo.png";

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
  const setProductArea = usePinLLMStore((s) => s.setProductArea);
  const settings = usePinLLMStore((s) => s.settings);
  const setSettings = usePinLLMStore((s) => s.setSettings);
  const setSoul = usePinLLMStore((s) => s.setSoul);
  const setMemory = usePinLLMStore((s) => s.setMemory);
  const setPluginTools = usePinLLMStore((s) => s.setPluginTools);
  const setProductData = usePinLLMStore((s) => s.setProductData);
  const setProductDataLoading = usePinLLMStore((s) => s.setProductDataLoading);
  const setAvailableModels = usePinLLMStore((s) => s.setAvailableModels);
  const setAvailableModelsLoading = usePinLLMStore((s) => s.setAvailableModelsLoading);
  const setTokRouterEntitlements = usePinLLMStore((s) => s.setTokRouterEntitlements);
  const mode = usePinLLMStore((s) => s.mode);
  const productArea = usePinLLMStore((s) => s.productArea);
  const tokRouterConfigured = usePinLLMStore(
    (s) => s.apiKeyStatus.find((item) => item.provider === "tokrouter")?.configured ?? false
  );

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
      .then((status) => {
        setLicense(status);
        if (status.state === "valid") {
          setAvailableModelsLoading(true);
          void api
            .listAvailableModels()
            .then(setAvailableModels)
            .catch(() => {})
            .finally(() => setAvailableModelsLoading(false));
        }
      })
      .catch(() => {})
      .finally(() => setLicenseLoading(false));
    void api
      .getProductData()
      .then(setProductData)
      .catch(() => {})
      .finally(() => setProductDataLoading(false));
    void api
      .getSoul()
      .then(setSoul)
      .catch(() => {});
    void api
      .getMemory()
      .then(setMemory)
      .catch(() => {});
    void api
      .listPluginTools()
      .then(setPluginTools)
      .catch(() => {});
    // eslint-disable-next-line react-hooks/exhaustive-deps -- ne doit se déclencher qu'au montage
  }, []);

  useEffect(() => {
    if (!tokRouterConfigured) return;
    let cancelled = false;
    const refresh = () => {
      void api
        .getTokRouterEntitlements()
        .then((result) => {
          if (cancelled) return;
          const current = usePinLLMStore.getState().tokRouterEntitlements;
          const keepCurrent =
            result.status === "unavailable" &&
            current?.status === "active" &&
            !!current.expiresAt &&
            current.expiresAt > Date.now();
          if (!keepCurrent) setTokRouterEntitlements(result);
        })
        .catch(() => {});
    };
    refresh();
    const interval = window.setInterval(refresh, 5 * 60 * 1000);
    return () => {
      cancelled = true;
      window.clearInterval(interval);
    };
  }, [setTokRouterEntitlements, tokRouterConfigured]);

  useEffect(() => {
    void (async () => {
      try {
        const settings = await api.getSettings();
        setSettings(settings);
        const defaultMode = settings.defaultMode;
        const initialMode =
          defaultMode === "chat" || defaultMode === "compare" || defaultMode === "work"
            ? defaultMode
            : "work";
        setMode(initialMode);
        setProductArea(initialMode === "work" ? "pincode" : "chat");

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
          .then((statuses) => {
            setApiKeyStatus(statuses);
            if (!statuses.some((item) => item.provider === "tokrouter" && item.configured)) {
              setTokRouterEntitlements({
                status: "missingKey",
                featureCodes: [],
                checkedAt: Date.now(),
                message: "Connecte une clé TokRouter pour synchroniser les droits.",
              });
            }
          })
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
  const needsWorkspace = productArea === "pincode" && !workspace;
  const conversationArea = productArea === "chat" || productArea === "pincode";

  if (licenseLoading) {
    return (
      <div className="app-shell">
        <div className="app-loading" role="status" aria-live="polite">
          <img src={pinLlmLogo} alt="" aria-hidden="true" />
          <span className="spinner" />
          <span>Ouverture de PinLLM…</span>
        </div>
      </div>
    );
  }

  // Aucune licence valide : seul l'écran d'activation est accessible — pas
  // de barre du haut tant qu'il n'y a rien d'autre à y faire.
  if (license.state !== "valid") {
    return (
      <div className="app-shell">
        <LicenseGate />
      </div>
    );
  }

  if (!workspaceLoading && !settings.onboardingSeen) {
    return (
      <div className="app-shell onboarding-shell">
        <OnboardingTour />
      </div>
    );
  }

  return (
    <div className="app-shell app-product-shell">
      <AppSidebar />
      <div className="app-product-content">
        <TitleBar />
        <UpdateBanner />
        {bootError && (
          <div className="boot-error-banner" role="alert">
            {bootError}
            <button type="button" className="btn btn-sm btn-ghost" onClick={() => setBootError(null)}>
              Fermer
            </button>
          </div>
        )}
        {workspaceLoading ? null : needsWorkspace ? (
          <WorkspacePicker />
        ) : conversationArea ? (
          <div className={`main-layout ${mode !== "work" ? "chat-only" : ""}`}>
            <ChatView />
            {mode === "work" && <ActionLog />}
          </div>
        ) : (
          <ProductWorkspace />
        )}
        <ConfirmDialog />
        <SettingsPanel />
        <StatsPanel />
        <HistoryPanel />
      </div>
    </div>
  );
}
