import { useRef, useState } from "react";

import { usePinLLMStore, useCurrentProviderReady } from "@/lib/store";
import { sendUserMessage, stopAgent } from "@/llm/agentLoop";

export default function ChatInput() {
  const [value, setValue] = useState("");
  const agentRunning = usePinLLMStore((s) => s.agentRunning);
  const mode = usePinLLMStore((s) => s.mode);
  const hasWorkspace = usePinLLMStore((s) => !!s.workspace);
  const model = usePinLLMStore((s) => s.model);
  const taRef = useRef<HTMLTextAreaElement>(null);

  const providerReady = useCurrentProviderReady();
  const needsWorkspace = mode === "work" && !hasWorkspace;
  // `!model` : un fournisseur dont le listing de modèles a échoué laissait
  // `model` vide tout en gardant l'envoi actif — un message partait alors
  // avec `"model": ""`, échouant côté fournisseur avec une erreur opaque.
  const disabled = agentRunning || needsWorkspace || !providerReady || !model;

  async function submit() {
    const text = value.trim();
    if (!text || disabled) return;
    setValue("");
    await sendUserMessage(text);
    taRef.current?.focus();
  }

  return (
    <div className="chat-input-bar">
      <textarea
        ref={taRef}
        rows={1}
        placeholder={
          needsWorkspace
            ? "Choisis d'abord un dossier de travail (mode Work)…"
            : !providerReady
              ? "Ajoute ta clé API du fournisseur choisi dans Paramètres > Fournisseurs pour commencer…"
              : !model
                ? "Choisis ou tape un modèle en haut à droite pour commencer…"
                : mode === "chat"
                  ? "Pose une question…"
                  : "Demande quelque chose à l'agent…"
        }
        value={value}
        disabled={disabled}
        onChange={(e) => setValue(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter" && !e.shiftKey) {
            e.preventDefault();
            void submit();
          }
        }}
      />
      {agentRunning ? (
        <button
          className="btn btn-danger"
          onClick={stopAgent}
          title="Arrêter l'agent dès le prochain point de contrôle (pas immédiat — la requête en cours va à son terme)"
        >
          Arrêter
        </button>
      ) : (
        <button
          className="btn btn-primary"
          onClick={() => void submit()}
          disabled={disabled || !value.trim()}
        >
          Envoyer
        </button>
      )}
    </div>
  );
}
