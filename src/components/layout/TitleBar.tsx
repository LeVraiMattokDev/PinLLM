import { useEffect, useRef } from "react";

import { api } from "@/lib/tauri";
import { usePinLLMStore, useCurrentProviderReady } from "@/lib/store";
import { errorMessage } from "@/types";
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

  useEffect(() => {
    if (!provider || !ready) return;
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
    // eslint-disable-next-line react-hooks/exhaustive-deps -- ne dépend que du provider + de sa disponibilité, pas du modèle déjà sélectionné
  }, [provider, ready]);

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

  async function changeWorkspace() {
    const path = await api.pickWorkspaceDialog();
    if (!path) return;
    const info = await api.setWorkspace(path);
    setWorkspace(info);
    clearConversation();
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

      <select
        className="select-inline"
        value={model}
        disabled={agentRunning || !ready || modelsLoading || models.length === 0}
        onChange={(e) => setModel(e.target.value)}
        title={modelsError ?? undefined}
      >
        {!ready ? (
          <option>Clé API requise</option>
        ) : modelsLoading ? (
          <option>Chargement des modèles…</option>
        ) : modelsError ? (
          <option>Impossible de charger les modèles</option>
        ) : models.length === 0 ? (
          <option>Aucun modèle disponible</option>
        ) : (
          models.map((m) => (
            <option key={m.id} value={m.id}>
              {m.label}
            </option>
          ))
        )}
      </select>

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
