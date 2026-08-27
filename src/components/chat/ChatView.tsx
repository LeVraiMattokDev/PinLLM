import { useEffect, useRef } from "react";

import { usePinLLMStore } from "@/lib/store";
import MessageBubble from "./MessageBubble";
import ChatInput from "./ChatInput";

export default function ChatView() {
  const messages = usePinLLMStore((s) => s.messages);
  const agentRunning = usePinLLMStore((s) => s.agentRunning);
  const mode = usePinLLMStore((s) => s.mode);
  const autoApproveWork = usePinLLMStore((s) => s.settings.autoApproveWork);
  const endRef = useRef<HTMLDivElement>(null);

  const visible = messages.filter(
    (m) => (m.role === "user" || m.role === "assistant") && (!!m.content?.trim() || !!m.reasoning?.trim())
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
                : autoApproveWork
                  ? "Décris ce que tu veux que l'agent fasse dans ton dossier de travail. Mode automatique activé : chaque lecture, écriture et commande s'exécute sans confirmation préalable."
                  : "Décris ce que tu veux que l'agent fasse dans ton dossier de travail. Chaque lecture est automatique, chaque écriture ou commande te sera d'abord présentée pour confirmation."}
            </p>
            {mode === "work" && autoApproveWork && (
              <p className="field-hint auto-approve-banner" style={{ marginTop: 10 }}>
                ⚠️ Mode automatique actif — désactivable dans Paramètres &gt; Agent.
              </p>
            )}
            <p className="field-hint" style={{ marginTop: 10 }}>
              PinLLM fonctionne avec ta propre clé API, chez le fournisseur de ton choix (14 au choix —
              OpenAI, Anthropic, Google, Mistral, Ollama en local…, dont plusieurs avec un vrai quota gratuit)
              — rien ne transite par un serveur intermédiaire. Configurable dans Paramètres &gt; Fournisseurs.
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
