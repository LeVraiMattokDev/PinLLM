import { useRef, useState } from "react";

import { usePinLLMStore, useCurrentProviderReady } from "@/lib/store";
import { sendUserMessage } from "@/llm/agentLoop";

export default function ChatInput() {
  const [value, setValue] = useState("");
  const agentRunning = usePinLLMStore((s) => s.agentRunning);
  const mode = usePinLLMStore((s) => s.mode);
  const hasWorkspace = usePinLLMStore((s) => !!s.workspace);
  const taRef = useRef<HTMLTextAreaElement>(null);

  const providerReady = useCurrentProviderReady();
  const needsWorkspace = mode === "work" && !hasWorkspace;
  const disabled = agentRunning || needsWorkspace || !providerReady;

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
      <button className="btn btn-primary" onClick={() => void submit()} disabled={disabled || !value.trim()}>
        Envoyer
      </button>
    </div>
  );
}
