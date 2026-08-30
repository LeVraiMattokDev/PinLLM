import { useEffect, useRef, useState } from "react";

import { api } from "@/lib/tauri";
import { usePinLLMStore } from "@/lib/store";
import type { ModelInfo } from "@/types";
import MessageBubble from "./MessageBubble";
import ChatInput from "./ChatInput";
import ContextDebugger from "./ContextDebugger";
import { featuresForEntitlements } from "@/lib/features";

export default function ChatView() {
  const messages = usePinLLMStore((state) => state.messages);
  const agentRunning = usePinLLMStore((state) => state.agentRunning);
  const mode = usePinLLMStore((state) => state.mode);
  const streamingContent = usePinLLMStore((state) => state.streamingContent);
  const autoApproveWork = usePinLLMStore((state) => state.settings.autoApproveWork);
  const provider = usePinLLMStore((state) => state.provider);
  const model = usePinLLMStore((state) => state.model);
  const actionLog = usePinLLMStore((state) => state.actionLog);
  const pendingConfirmation = usePinLLMStore((state) => state.pendingConfirmation);
  const settings = usePinLLMStore((state) => state.settings);
  const availableModels = usePinLLMStore((state) => state.availableModels);
  const setSettings = usePinLLMStore((state) => state.setSettings);
  const setProvider = usePinLLMStore((state) => state.setProvider);
  const setModel = usePinLLMStore((state) => state.setModel);
  const setRoutingProfile = usePinLLMStore((state) => state.setRoutingProfile);
  const qualityTarget = usePinLLMStore((state) => state.productData.budgetPolicy.minimumQualityTarget);
  const lastContextCompression = usePinLLMStore((state) => state.lastContextCompression);
  const license = usePinLLMStore((state) => state.license);
  const tokRouterEntitlements = usePinLLMStore((state) => state.tokRouterEntitlements);
  const canDebugContext = featuresForEntitlements(license, tokRouterEntitlements).has("contextDebugger");
  const endRef = useRef<HTMLDivElement>(null);
  const [elapsedSeconds, setElapsedSeconds] = useState(0);
  const [contextOpen, setContextOpen] = useState(false);

  const visible = messages.filter(
    (message) =>
      (message.role === "user" || message.role === "assistant") &&
      (!!message.content?.trim() || !!message.reasoning?.trim() || !!message.attachments?.length)
  );

  useEffect(() => {
    const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    endRef.current?.scrollIntoView({ behavior: reducedMotion ? "auto" : "smooth" });
  }, [visible.length, agentRunning]);

  useEffect(() => {
    if (!agentRunning) return;
    const startedAt = Date.now();
    const resetTimer = window.setTimeout(() => setElapsedSeconds(0), 0);
    const timer = window.setInterval(
      () => setElapsedSeconds(Math.floor((Date.now() - startedAt) / 1000)),
      1_000
    );
    return () => {
      window.clearTimeout(resetTimer);
      window.clearInterval(timer);
    };
  }, [agentRunning]);

  const currentAction = [...actionLog]
    .reverse()
    .find((entry) => entry.status === "running" || entry.status === "pending-confirmation");
  const statusLabel = pendingConfirmation
    ? "En attente de ta confirmation"
    : currentAction
      ? currentAction.summary
      : mode === "chat"
        ? "Réflexion du modèle"
        : mode === "compare"
          ? "Council en cours"
          : "Analyse du dépôt et préparation de la prochaine étape";

  function applyCouncilPreset(preset: "quick" | "expert" | "code") {
    const eligible = availableModels.filter((item) => (item.qualityScore ?? 0) >= qualityTarget);
    const priced = (candidate: ModelInfo) =>
      candidate.isLocal ? 0 : (candidate.inputCostPer1m ?? 1_000) + (candidate.outputCostPer1m ?? 1_000);
    const sorted = [...(eligible.length >= 3 ? eligible : availableModels)].sort((left, right) => {
      if (preset === "quick") {
        return priced(left) - priced(right) || (right.speedScore ?? 0) - (left.speedScore ?? 0);
      }
      if (preset === "code") {
        const leftCode = /code|coder|codestral|codex/i.test(left.id) ? 1 : 0;
        const rightCode = /code|coder|codestral|codex/i.test(right.id) ? 1 : 0;
        return rightCode - leftCode || (right.qualityScore ?? 0) - (left.qualityScore ?? 0);
      }
      return (right.qualityScore ?? 0) - (left.qualityScore ?? 0);
    });
    const selected = sorted.slice(0, 3);
    if (!selected.length) return;
    const primary = selected[0];
    setRoutingProfile("manual");
    setProvider(primary.provider ?? "");
    setModel(primary.id);
    const next = {
      ...settings,
      comparisonTargets: selected.slice(1).map((item) => ({ provider: item.provider ?? "", model: item.id })),
    };
    setSettings(next);
    void api.saveSettings(next).catch(() => {});
  }

  const councilTargets = [{ provider, model }, ...settings.comparisonTargets].filter(
    (target, index, all) =>
      !!target.provider &&
      !!target.model &&
      all.findIndex((item) => item.provider === target.provider && item.model === target.model) === index
  );
  const contextEstimate = Math.ceil(
    messages.reduce((sum, message) => sum + (message.content?.length ?? 0), 0) / 4
  );
  const councilEstimate = councilTargets.reduce((sum, target) => {
    const metadata = availableModels.find(
      (item) => item.provider === target.provider && item.id === target.model
    );
    if (metadata?.isLocal) return sum;
    if (metadata?.inputCostPer1m === undefined || metadata.outputCostPer1m === undefined) return sum;
    return (
      sum +
      (contextEstimate / 1_000_000) * metadata.inputCostPer1m +
      (1_200 / 1_000_000) * metadata.outputCostPer1m
    );
  }, 0);

  return (
    <div className="chat-panel">
      <div className="chat-context-bar">
        <div>
          {canDebugContext && (
            <button type="button" onClick={() => setContextOpen(true)}>
              Voir le contexte
            </button>
          )}
          <span>
            {mode === "work"
              ? "Environnement PinCode"
              : mode === "compare"
                ? "Mode Council"
                : "Chat universel"}
          </span>
          {canDebugContext && lastContextCompression && lastContextCompression.savedTokens > 0 && (
            <button type="button" className="context-optimized" onClick={() => setContextOpen(true)}>
              Contexte optimisé · {lastContextCompression.savedTokens.toLocaleString()} tokens économisés
            </button>
          )}
        </div>
        {mode === "compare" && (
          <div className="council-presets">
            <button type="button" onClick={() => applyCouncilPreset("quick")}>
              Council rapide
            </button>
            <button type="button" onClick={() => applyCouncilPreset("expert")}>
              Council expert
            </button>
            <button type="button" onClick={() => applyCouncilPreset("code")}>
              Revue de code
            </button>
            <span>
              {councilTargets.length} modèles · estimation{" "}
              {councilEstimate > 0 ? `$${councilEstimate.toFixed(3)}` : "coût inconnu"}
            </span>
          </div>
        )}
      </div>

      <div
        className={`chat-messages ${mode === "compare" ? "council-messages" : ""}`}
        role="log"
        aria-live="polite"
        aria-relevant="additions text"
        aria-busy={agentRunning}
      >
        {visible.length === 0 ? (
          <div className="chat-empty">
            <h2>
              {mode === "compare"
                ? "Démarrer un Council"
                : mode === "work"
                  ? "Demander à PinCode"
                  : "Comment PinLLM peut-il vous aider ?"}
            </h2>
            <p>
              {mode === "compare"
                ? "Choisis un préréglage, vérifie le coût estimé, puis envoie la même question à plusieurs modèles indépendants."
                : mode === "chat"
                  ? "Auto Model analyse la tâche, le contexte, les capacités et ton budget avant chaque réponse."
                  : autoApproveWork
                    ? "Décris le résultat attendu. Les actions fichier sont automatiques, les commandes shell gardent leur politique séparée."
                    : "Décris le résultat attendu. PinCode explorera le dépôt et présentera les actions sensibles avant exécution."}
            </p>
            {mode === "work" && autoApproveWork && (
              <p className="field-hint auto-approve-banner">
                Mode automatique des fichiers actif dans les paramètres.
              </p>
            )}
          </div>
        ) : (
          visible.map((message, index) => <MessageBubble key={index} message={message} />)
        )}
        {streamingContent && <MessageBubble message={{ role: "assistant", content: streamingContent }} />}
        <div ref={endRef} />
      </div>

      {agentRunning && (
        <div className="agent-status" role="status" aria-live="polite">
          <span className="spinner" />
          <span className="agent-status-copy">
            <strong>{statusLabel}</strong>
            <span className="agent-status-meta">
              {provider} / {model} · {elapsedSeconds} s
              {elapsedSeconds >= 30 ? " · requête toujours active" : ""}
            </span>
          </span>
        </div>
      )}
      <ChatInput />
      {contextOpen && canDebugContext && <ContextDebugger onClose={() => setContextOpen(false)} />}
    </div>
  );
}
