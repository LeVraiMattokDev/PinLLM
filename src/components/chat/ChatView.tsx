import { useEffect, useRef } from "react";

import { usePinLLMStore } from "@/lib/store";
import MessageBubble from "./MessageBubble";
import ChatInput from "./ChatInput";

export default function ChatView() {
  const messages = usePinLLMStore((s) => s.messages);
  const agentRunning = usePinLLMStore((s) => s.agentRunning);
  const mode = usePinLLMStore((s) => s.mode);
  const endRef = useRef<HTMLDivElement>(null);

  const visible = messages.filter(
    (m) => (m.role === "user" || m.role === "assistant") && !!m.content?.trim()
  );

  useEffect(() => {
    endRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [visible.length, agentRunning]);

  return (
    <div className="chat-panel">
      <div className="chat-messages">
        {visible.length === 0 ? (
          <div className="chat-empty">
            <h2>Nouvelle session</h2>
            <p>
              {mode === "chat"
                ? "Pose une question — aucun fichier n'est lu ni modifié en mode Chat, juste une réponse directe du modèle."
                : "Décris ce que tu veux que l'agent fasse dans ton dossier de travail. Chaque lecture est automatique, chaque écriture ou commande te sera d'abord présentée pour confirmation."}
            </p>
          </div>
        ) : (
          visible.map((m, i) => <MessageBubble key={i} message={m} />)
        )}
        <div ref={endRef} />
      </div>
      {agentRunning && (
        <div className="agent-status">
          <span className="spinner" />
          {mode === "chat" ? "Réflexion…" : "L'agent travaille…"}
        </div>
      )}
      <ChatInput />
    </div>
  );
}
