import { useState } from "react";

import type { ChatMessage } from "@/types";
import { usePinLLMStore } from "@/lib/store";
import { useClipboardCopy } from "@/lib/useClipboardCopy";
import { replayAssistantMessage } from "@/llm/agentLoop";
import CopyableError from "@/components/common/CopyableError";
import MessageContent from "./MessageContent";
import { featuresForEntitlements } from "@/lib/features";

export default function MessageBubble({ message }: { message: ChatMessage }) {
  const isUser = message.role === "user";
  const reasoning = message.reasoning?.trim();
  const provider = usePinLLMStore((state) => state.provider);
  const model = usePinLLMStore((state) => state.model);
  const mode = usePinLLMStore((state) => state.mode);
  const availableModels = usePinLLMStore((state) => state.availableModels);
  const agentRunning = usePinLLMStore((state) => state.agentRunning);
  const license = usePinLLMStore((state) => state.license);
  const tokRouterEntitlements = usePinLLMStore((state) => state.tokRouterEntitlements);
  const canReplay = featuresForEntitlements(license, tokRouterEntitlements).has("replayCompareMerge");
  const [copied, copy] = useClipboardCopy();
  const [replayTarget, setReplayTarget] = useState("");
  const [replayError, setReplayError] = useState<string | null>(null);

  if (message.isError && message.content) {
    return (
      <article className="message message-assistant" aria-label="Erreur de l'assistant">
        <CopyableError
          message={message.content}
          context={`Fournisseur: ${provider} · Modele: ${model} · Mode: ${mode} · ${new Date().toISOString()}`}
        />
      </article>
    );
  }

  const selectedMetadata = replayTarget
    ? availableModels.find((candidate) => `${candidate.provider}\n${candidate.id}` === replayTarget)
    : undefined;
  const replayEstimate = selectedMetadata?.isLocal
    ? 0
    : selectedMetadata?.inputCostPer1m !== undefined && selectedMetadata.outputCostPer1m !== undefined
      ? (32_000 / 1_000_000) * selectedMetadata.inputCostPer1m +
        (1_200 / 1_000_000) * selectedMetadata.outputCostPer1m
      : undefined;

  return (
    <article
      className={`message ${isUser ? "message-user" : "message-assistant"}`}
      aria-label={isUser ? "Message utilisateur" : "Réponse de l'assistant"}
    >
      {message.sourceLabel && <div className="message-source-label">{message.sourceLabel}</div>}
      {reasoning && (
        <details className="message-reasoning">
          <summary>Réflexion du modèle</summary>
          <div className="message-reasoning-body">{reasoning}</div>
        </details>
      )}
      {message.content && <MessageContent content={message.content} />}
      {!isUser && message.provenance && (
        <details className="message-provenance">
          <summary>
            <span>{message.provenance.routed ? "Auto Model" : "Modèle"}</span>
            <strong>
              {message.provenance.provider} / {message.provenance.model}
            </strong>
            {message.provenance.actualCostUsd !== undefined && (
              <span>${message.provenance.actualCostUsd.toFixed(4)}</span>
            )}
          </summary>
          <div className="provenance-grid">
            <span>
              Fournisseur<strong>{message.provenance.provider}</strong>
            </span>
            <span>
              Modèle<strong>{message.provenance.model}</strong>
            </span>
            <span>
              Tokens
              <strong>
                {(message.provenance.inputTokens ?? 0) + (message.provenance.outputTokens ?? 0)}
              </strong>
            </span>
            <span>
              Confiance
              <strong>
                {message.provenance.confidence !== undefined ? `${message.provenance.confidence}%` : "Manuel"}
              </strong>
            </span>
          </div>
          {!!message.provenance.reasons?.length && (
            <ul>
              {message.provenance.reasons.map((reason) => (
                <li key={reason}>{reason}</li>
              ))}
            </ul>
          )}
          {!!message.provenance.alternatives?.length && (
            <p>Alternatives : {message.provenance.alternatives.join(", ")}</p>
          )}
        </details>
      )}
      {!!message.attachments?.length && (
        <div className="message-attachments">
          {message.attachments.map((attachment) => (
            <span className="attachment-chip" key={attachment.id} title={attachment.mimeType}>
              {attachment.name} ({Math.max(1, Math.round(attachment.size / 1024))} Ko)
            </span>
          ))}
        </div>
      )}
      {!isUser && message.content && (
        <div className="message-actions">
          <button type="button" className="message-copy-btn" onClick={() => copy(message.content ?? "")}>
            {copied ? "Copie !" : "Copier"}
          </button>
          {canReplay && availableModels.length > 0 && (
            <details className="replay-menu">
              <summary>Rejouer avec…</summary>
              <select
                aria-label="Modèle pour rejouer la réponse"
                value={replayTarget}
                onChange={(event) => setReplayTarget(event.target.value)}
              >
                <option value="">Choisir un modèle</option>
                {availableModels.map((candidate) => (
                  <option
                    key={`${candidate.provider}:${candidate.id}`}
                    value={`${candidate.provider}\n${candidate.id}`}
                  >
                    {candidate.provider} / {candidate.label}
                  </option>
                ))}
              </select>
              <span className="replay-estimate">
                Coût supplémentaire estimé :{" "}
                {replayEstimate !== undefined ? `$${replayEstimate.toFixed(3)}` : "inconnu"}
              </span>
              <button
                type="button"
                disabled={!replayTarget || agentRunning}
                onClick={() => {
                  const [targetProvider, targetModel] = replayTarget.split("\n", 2);
                  setReplayError(null);
                  void replayAssistantMessage(message, {
                    provider: targetProvider,
                    model: targetModel,
                  }).catch((error) => setReplayError(String(error)));
                }}
              >
                Rejouer
              </button>
              {replayError && <span className="replay-error">{replayError}</span>}
            </details>
          )}
        </div>
      )}
    </article>
  );
}
