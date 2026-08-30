import { useEffect, useRef, useState } from "react";

import { api } from "@/lib/tauri";
import { usePinLLMStore, useCurrentProviderReady } from "@/lib/store";
import { errorMessage } from "@/types";
import BudgetIndicator from "./BudgetIndicator";
import pinLlmLogo from "@/assets/pinllm-logo.png";
import { IconChat, IconFolder, IconHistory, IconSettings, IconStats, IconWork } from "@/components/icons";
import { featuresForEntitlements } from "@/lib/features";

const ROUTING_OPTIONS = [
  { id: "auto", label: "Auto", hint: "TokRouter choisit" },
  { id: "fast", label: "Rapide", hint: "Réponse rapide" },
  { id: "balanced", label: "Équilibré", hint: "Qualité et coût" },
  { id: "best", label: "Meilleur", hint: "Qualité maximale" },
  { id: "cheap", label: "Économique", hint: "Coût minimal" },
  { id: "code", label: "Code", hint: "Développement" },
  { id: "research", label: "Recherche", hint: "Analyse longue" },
  { id: "manual", label: "Manuel", hint: "Modèle imposé" },
] as const;

export default function TitleBar() {
  const workspace = usePinLLMStore((s) => s.workspace);
  const setWorkspace = usePinLLMStore((s) => s.setWorkspace);

  const providers = usePinLLMStore((s) => s.providers);
  const provider = usePinLLMStore((s) => s.provider);
  const setProvider = usePinLLMStore((s) => s.setProvider);

  const models = usePinLLMStore((s) => s.models);
  const modelsLoading = usePinLLMStore((s) => s.modelsLoading);
  const modelsError = usePinLLMStore((s) => s.modelsError);
  const model = usePinLLMStore((s) => s.model);
  const setModels = usePinLLMStore((s) => s.setModels);
  const setModelsLoading = usePinLLMStore((s) => s.setModelsLoading);
  const setModelsError = usePinLLMStore((s) => s.setModelsError);
  const setModel = usePinLLMStore((s) => s.setModel);

  const mode = usePinLLMStore((s) => s.mode);
  const setMode = usePinLLMStore((s) => s.setMode);
  const setProductArea = usePinLLMStore((s) => s.setProductArea);
  const routingProfile = usePinLLMStore((s) => s.routingProfile);
  const setRoutingProfile = usePinLLMStore((s) => s.setRoutingProfile);
  const lastRoutingDecision = usePinLLMStore((s) => s.lastRoutingDecision);
  const availableModelsLoading = usePinLLMStore((s) => s.availableModelsLoading);
  const tokRouterConfigured = usePinLLMStore(
    (s) => s.apiKeyStatus.find((item) => item.provider === "tokrouter")?.configured ?? false
  );
  const tokRouterEntitlements = usePinLLMStore((s) => s.tokRouterEntitlements);
  const license = usePinLLMStore((s) => s.license);
  const features = featuresForEntitlements(license, tokRouterEntitlements);
  const canUsePinCode = features.has("pinCode");
  const canUseCouncil = features.has("council");
  const canUseAutoRouting = features.has("tokRouterAuto");
  const routingOptions = canUseAutoRouting
    ? ROUTING_OPTIONS
    : ROUTING_OPTIONS.filter((option) => option.id === "manual");

  const setSettingsOpen = usePinLLMStore((s) => s.setSettingsOpen);
  const setStatsOpen = usePinLLMStore((s) => s.setStatsOpen);
  const setHistoryOpen = usePinLLMStore((s) => s.setHistoryOpen);
  const clearConversation = usePinLLMStore((s) => s.clearConversation);
  const agentRunning = usePinLLMStore((s) => s.agentRunning);
  const pendingConfirmation = usePinLLMStore((s) => s.pendingConfirmation);
  const settings = usePinLLMStore((s) => s.settings);

  const ready = useCurrentProviderReady();
  const [providerMenuOpen, setProviderMenuOpen] = useState(false);
  const providerMenuRef = useRef<HTMLDivElement>(null);
  const [modelMenuOpen, setModelMenuOpen] = useState(false);
  const modelMenuRef = useRef<HTMLDivElement>(null);
  const [routingMenuOpen, setRoutingMenuOpen] = useState(false);
  const routingMenuRef = useRef<HTMLDivElement>(null);
  const selectedProvider = providers.find((item) => item.id === provider);
  const sortedModels = [...models].sort((a, b) => {
    const aFav = settings.favoriteModels.includes(`${provider}:${a.id}`) ? 1 : 0;
    const bFav = settings.favoriteModels.includes(`${provider}:${b.id}`) ? 1 : 0;
    return bFav - aFav || a.label.localeCompare(b.label);
  });

  useEffect(() => {
    if (!providerMenuOpen && !modelMenuOpen && !routingMenuOpen) return;

    function closeMenus(event: PointerEvent) {
      const target = event.target as Node;
      if (!providerMenuRef.current?.contains(target)) setProviderMenuOpen(false);
      if (!modelMenuRef.current?.contains(target)) setModelMenuOpen(false);
      if (!routingMenuRef.current?.contains(target)) setRoutingMenuOpen(false);
    }

    function closeOnEscape(event: KeyboardEvent) {
      if (event.key === "Escape") {
        setProviderMenuOpen(false);
        setModelMenuOpen(false);
        setRoutingMenuOpen(false);
      }
    }

    document.addEventListener("pointerdown", closeMenus);
    document.addEventListener("keydown", closeOnEscape);
    return () => {
      document.removeEventListener("pointerdown", closeMenus);
      document.removeEventListener("keydown", closeOnEscape);
    };
  }, [providerMenuOpen, modelMenuOpen, routingMenuOpen]);

  useEffect(() => {
    if (mode === "work" && !canUsePinCode) {
      setMode("chat");
      setProductArea("chat");
    } else if (mode === "compare" && !canUseCouncil) {
      setMode("chat");
      setProductArea("chat");
    }
    if (!canUseAutoRouting && routingProfile !== "manual") setRoutingProfile("manual");
  }, [
    canUseAutoRouting,
    canUseCouncil,
    canUsePinCode,
    mode,
    routingProfile,
    setMode,
    setProductArea,
    setRoutingProfile,
  ]);

  // Extrait de l'effet pour être ré-appelable depuis le bouton "Réessayer"
  // (voir le champ modèle plus bas) sans dupliquer la logique.
  function fetchModels() {
    if (!provider || !ready) return () => {};
    let cancelled = false;
    setModelsLoading(true);
    setModelsError(null);
    api
      .listModels(provider)
      .then((list) => {
        if (cancelled) return;
        setModels(list);
        if (list.length && !usePinLLMStore.getState().model) setModel(list[0].id);
      })
      .catch((e) => !cancelled && setModelsError(errorMessage(e)))
      .finally(() => !cancelled && setModelsLoading(false));
    return () => {
      cancelled = true;
    };
  }

  useEffect(
    fetchModels,
    // eslint-disable-next-line react-hooks/exhaustive-deps -- ne dépend que du provider + de sa disponibilité, pas du modèle déjà sélectionné
    [provider, ready]
  );

  // Mémorise le dernier fournisseur/modèle utilisés pour les restaurer au
  // prochain lancement (voir App.tsx) — état ambiant plutôt que préférence
  // explicite, donc pas de bouton "Enregistrer" : même logique que la
  // persistance silencieuse du dernier workspace côté Rust. On ignore le
  // tout premier rendu pour ne pas ré-écrire les valeurs qui viennent
  // justement d'être restaurées.
  const hasMounted = useRef(false);
  useEffect(() => {
    if (!hasMounted.current) {
      hasMounted.current = true;
      return;
    }
    if (!provider) return;
    const next = { ...usePinLLMStore.getState().settings, lastProvider: provider, lastModel: model || null };
    usePinLLMStore.getState().setSettings(next);
    void api.saveSettings(next).catch(() => {});
  }, [provider, model]);

  const [workspaceError, setWorkspaceError] = useState<string | null>(null);

  async function changeWorkspace() {
    setWorkspaceError(null);
    try {
      const path = await api.pickWorkspaceDialog();
      if (!path) return;
      const info = await api.setWorkspace(path);
      setWorkspace(info);
      clearConversation();
    } catch (e) {
      // Sans ce try/catch, choisir un dossier supprimé/inaccessible entre le
      // dialogue et l'appel `setWorkspace` ne faisait littéralement rien de
      // visible — voir WorkspacePicker.tsx, qui gérait déjà correctement ce cas.
      setWorkspaceError(errorMessage(e));
    }
  }

  return (
    <div className="titlebar">
      <div className="titlebar-brand">
        <img className="brand-logo" src={pinLlmLogo} alt="" aria-hidden="true" />
        <span>PinLLM</span>
        <span className="titlebar-beta" title="Bêta privée">
          Bêta
        </span>
      </div>

      {workspace && (
        <>
          <div className="titlebar-divider" />
          <div className="titlebar-workspace">
            <IconFolder />
            <strong>{workspace.name}</strong>
            <button onClick={() => void changeWorkspace()} disabled={agentRunning}>
              Changer
            </button>
            {workspaceError && (
              <span className="titlebar-workspace-error" role="alert">
                Impossible de changer de dossier : {workspaceError}
              </span>
            )}
          </div>
        </>
      )}

      <div className="titlebar-divider" />

      <div className="mode-toggle">
        <button
          className={mode === "chat" ? "active" : ""}
          aria-pressed={mode === "chat"}
          onClick={() => {
            setMode("chat");
            setProductArea("chat");
          }}
          disabled={agentRunning}
        >
          <IconChat width={13} height={13} />
          Chat
        </button>
        <button
          className={mode === "work" ? "active" : ""}
          aria-pressed={mode === "work"}
          onClick={() => {
            setMode("work");
            setProductArea("pincode");
          }}
          disabled={agentRunning || !canUsePinCode}
          title={!canUsePinCode ? "Disponible avec le droit PinCode" : undefined}
        >
          <IconWork width={13} height={13} />
          PinCode
        </button>
        <button
          className={mode === "compare" ? "active" : ""}
          aria-pressed={mode === "compare"}
          onClick={() => {
            setMode("compare");
            setProductArea("chat");
          }}
          disabled={agentRunning || !canUseCouncil}
          title={!canUseCouncil ? "Disponible avec le droit Council" : undefined}
        >
          <IconChat width={13} height={13} />
          Council
        </button>
      </div>

      <div className="titlebar-spacer" />

      <div className="routing-profile-select" ref={routingMenuRef}>
        <button
          type="button"
          className="routing-profile-trigger"
          aria-haspopup="listbox"
          aria-expanded={routingMenuOpen}
          aria-label="Profil de routing"
          disabled={agentRunning}
          onClick={() => setRoutingMenuOpen((open) => !open)}
        >
          <span className="routing-profile-kicker">MODÈLE</span>
          <strong>{routingOptions.find((option) => option.id === routingProfile)?.label ?? "Manuel"}</strong>
          <span className="routing-profile-chevron" aria-hidden="true" />
        </button>
        {routingMenuOpen && (
          <div className="routing-profile-menu" role="listbox" aria-label="Profil de routing">
            {routingOptions.map((option) => (
              <button
                type="button"
                key={option.id}
                role="option"
                aria-selected={option.id === routingProfile}
                aria-label={`${option.label} ${option.hint}`}
                className={option.id === routingProfile ? "active" : ""}
                onClick={() => {
                  setRoutingProfile(option.id);
                  setRoutingMenuOpen(false);
                }}
              >
                <strong>{option.label}</strong>
                <span>{option.hint}</span>
              </button>
            ))}
          </div>
        )}
      </div>

      {routingProfile !== "manual" && (
        <div className="auto-model-status" title={lastRoutingDecision?.reasons.join(" · ")}>
          <span className="auto-dot" />
          <span>
            {availableModelsLoading
              ? "Détection des modèles"
              : lastRoutingDecision
                ? `${lastRoutingDecision.label} · ${lastRoutingDecision.confidence}%`
                : tokRouterConfigured
                  ? `TokRouter ${tokRouterEntitlements?.edition ?? "API connectée"}`
                  : "Auto local · connecter TokRouter"}
          </span>
        </div>
      )}

      <div
        className={`provider-select ${routingProfile === "manual" ? "" : "advanced-model-control"}`}
        ref={providerMenuRef}
      >
        <button
          type="button"
          className="provider-select-trigger"
          aria-haspopup="listbox"
          aria-expanded={providerMenuOpen}
          disabled={agentRunning || providers.length === 0}
          onClick={() => setProviderMenuOpen((open) => !open)}
        >
          <span>{selectedProvider?.name ?? "Choisir un fournisseur"}</span>
          <span className="provider-select-chevron" aria-hidden="true" />
        </button>
        {providerMenuOpen && (
          <div className="provider-select-menu" role="listbox" aria-label="Fournisseur LLM">
            {providers.map((item) => (
              <button
                key={item.id}
                type="button"
                role="option"
                aria-selected={item.id === provider}
                className={item.id === provider ? "active" : ""}
                onClick={() => {
                  setProvider(item.id);
                  setProviderMenuOpen(false);
                  setModelMenuOpen(false);
                }}
              >
                {item.name}
              </button>
            ))}
          </div>
        )}
      </div>

      <div
        className={`model-select ${routingProfile === "manual" ? "" : "advanced-model-control"}`}
        ref={modelMenuRef}
      >
        <input
          className={`select-inline${modelsError ? " select-inline-error" : ""}`}
          role="combobox"
          aria-expanded={modelMenuOpen}
          aria-controls="titlebar-model-menu"
          aria-autocomplete="list"
          value={model}
          disabled={agentRunning}
          onFocus={() => sortedModels.length > 0 && setModelMenuOpen(true)}
          onChange={(e) => {
            setModel(e.target.value);
            if (sortedModels.length > 0) setModelMenuOpen(true);
          }}
          placeholder={!ready ? "Clé API requise" : modelsLoading ? "Chargement…" : "id du modèle…"}
          title={modelsError ?? undefined}
          spellCheck={false}
          autoComplete="off"
        />
        <button
          type="button"
          className="model-select-toggle"
          aria-label="Afficher les modèles"
          aria-expanded={modelMenuOpen}
          disabled={agentRunning || sortedModels.length === 0}
          onClick={() => setModelMenuOpen((open) => !open)}
        >
          <span className="provider-select-chevron" aria-hidden="true" />
        </button>
        {modelMenuOpen && sortedModels.length > 0 && (
          <div id="titlebar-model-menu" className="model-select-menu" role="listbox" aria-label="Modèle LLM">
            {sortedModels.map((item) => (
              <button
                key={item.id}
                type="button"
                role="option"
                aria-selected={item.id === model}
                className={item.id === model ? "active" : ""}
                onClick={() => {
                  setModel(item.id);
                  setModelMenuOpen(false);
                }}
              >
                <span>{item.label}</span>
                {settings.favoriteModels.includes(`${provider}:${item.id}`) && (
                  <span aria-hidden="true">★</span>
                )}
              </button>
            ))}
          </div>
        )}
      </div>
      <button
        type="button"
        className="icon-btn"
        disabled={!provider || !model}
        title="Ajouter ou retirer ce modèle des favoris"
        onClick={() => {
          const key = `${provider}:${model}`;
          const favoriteModels = settings.favoriteModels.includes(key)
            ? settings.favoriteModels.filter((item) => item !== key)
            : [...settings.favoriteModels, key];
          const next = { ...settings, favoriteModels };
          usePinLLMStore.getState().setSettings(next);
          void api.saveSettings(next).catch(() => {});
        }}
      >
        {settings.favoriteModels.includes(`${provider}:${model}`) ? "★" : "☆"}
      </button>
      {modelsError && (
        <button
          type="button"
          className="icon-btn"
          onClick={() => fetchModels()}
          title={`Impossible de charger les modèles — ${modelsError}. Réessayer.`}
        >
          ↻
        </button>
      )}

      <BudgetIndicator />

      <button
        className="icon-btn icon-btn-labeled"
        onClick={() => setHistoryOpen(true)}
        title={pendingConfirmation ? "Une confirmation est en attente" : "Historique des conversations"}
        disabled={!!pendingConfirmation}
      >
        <IconHistory width={15} height={15} />
        <span className="icon-btn-label">Historique</span>
      </button>
      <button
        className="icon-btn icon-btn-labeled"
        onClick={() => setStatsOpen(true)}
        title={pendingConfirmation ? "Une confirmation est en attente" : "Statistiques"}
        disabled={!!pendingConfirmation}
      >
        <IconStats width={15} height={15} />
        <span className="icon-btn-label">Stats</span>
      </button>
      <button
        className="icon-btn icon-btn-labeled"
        onClick={() => setSettingsOpen(true)}
        title={pendingConfirmation ? "Une confirmation est en attente" : "Paramètres"}
        disabled={!!pendingConfirmation}
      >
        <IconSettings width={15} height={15} />
        <span className="icon-btn-label">Paramètres</span>
      </button>
    </div>
  );
}
