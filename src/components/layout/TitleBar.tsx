import { useEffect, useRef, useState } from "react";

import { api } from "@/lib/tauri";
import { usePinLLMStore, useCurrentProviderReady } from "@/lib/store";
import { errorMessage } from "@/types";
import BudgetIndicator from "./BudgetIndicator";
import {
  IconChat,
  IconFolder,
  IconHistory,
  IconPin,
  IconSettings,
  IconStats,
  IconWork,
} from "@/components/icons";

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

  const setSettingsOpen = usePinLLMStore((s) => s.setSettingsOpen);
  const setStatsOpen = usePinLLMStore((s) => s.setStatsOpen);
  const setHistoryOpen = usePinLLMStore((s) => s.setHistoryOpen);
  const clearConversation = usePinLLMStore((s) => s.clearConversation);
  const agentRunning = usePinLLMStore((s) => s.agentRunning);
  const pendingConfirmation = usePinLLMStore((s) => s.pendingConfirmation);

  const ready = useCurrentProviderReady();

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
        if (list.length && !list.some((m) => m.id === model)) setModel(list[0].id);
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
        <IconPin style={{ color: "var(--accent)" }} />
        PinLLM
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
              <span className="titlebar-workspace-error" title={workspaceError}>
                ⚠
              </span>
            )}
          </div>
        </>
      )}

      <div className="titlebar-divider" />

      <div className="mode-toggle">
        <button
          className={mode === "chat" ? "active" : ""}
          onClick={() => setMode("chat")}
          disabled={agentRunning}
        >
          <IconChat width={13} height={13} />
          Chat
        </button>
        <button
          className={mode === "work" ? "active" : ""}
          onClick={() => setMode("work")}
          disabled={agentRunning}
        >
          <IconWork width={13} height={13} />
          Work
        </button>
      </div>

      <div className="titlebar-spacer" />

      <select
        className="select-inline"
        value={provider}
        disabled={agentRunning || providers.length === 0}
        onChange={(e) => setProvider(e.target.value)}
      >
        {providers.map((p) => (
          <option key={p.id} value={p.id}>
            {p.name}
          </option>
        ))}
      </select>

      {/*
        Combobox plutôt que <select> : quand le listing des modèles échoue
        (Ollama non lancé, endpoint personnalisé sans /models, proxy
        d'entreprise…) un <select> figé sur une option non sélectionnable
        rendait le fournisseur totalement inutilisable — aucun moyen de
        taper un id de modèle à la main. La <datalist> garde l'auto-
        complétion quand le listing fonctionne ; la saisie libre reste
        toujours possible sinon.
      */}
      <input
        className={`select-inline${modelsError ? " select-inline-error" : ""}`}
        list="titlebar-models"
        value={model}
        disabled={agentRunning || !ready}
        onChange={(e) => setModel(e.target.value)}
        placeholder={!ready ? "Clé API requise" : modelsLoading ? "Chargement…" : "id du modèle…"}
        title={modelsError ?? undefined}
        spellCheck={false}
        autoComplete="off"
      />
      <datalist id="titlebar-models">
        {models.map((m) => (
          <option key={m.id} value={m.id}>
            {m.label}
          </option>
        ))}
      </datalist>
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
        Historique
      </button>
      <button
        className="icon-btn icon-btn-labeled"
        onClick={() => setStatsOpen(true)}
        title={pendingConfirmation ? "Une confirmation est en attente" : "Statistiques"}
        disabled={!!pendingConfirmation}
      >
        <IconStats width={15} height={15} />
        Stats
      </button>
      <button
        className="icon-btn icon-btn-labeled"
        onClick={() => setSettingsOpen(true)}
        title={pendingConfirmation ? "Une confirmation est en attente" : "Paramètres"}
        disabled={!!pendingConfirmation}
      >
        <IconSettings width={15} height={15} />
        Paramètres
      </button>
    </div>
  );
}
