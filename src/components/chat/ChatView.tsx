import { useEffect, useRef } from "react";

import { usePinLLMStore } from "@/lib/store";
import MessageBubble from "./MessageBubble";
import ChatInput from "./ChatInput";

export default function ChatView() {
  const messages = usePinLLMStore((s) => s.messages);
  const agentRunning = usePinLLMStore((s) => s.agentRunning);
  const mode = usePinLLMStore((s) => s.mode);
  const provider = usePinLLMStore((s) => s.provider);
  const endRef = useRef<HTMLDivElement>(null);

  const visible = messages.filter(
    (m) => (m.role === "user" || m.role === "assistant") && !!m.content?.trim()
  );

  useEffect(() => {
    endRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [visible.length, agentRunning]);

  // "Claude Code (claude -p)" exécute lui-même ses actions en mode Work,
  // sans passer par la confirmation PinLLM habituelle (voir README, section
  // Fournisseurs) — le message d'accueil ne doit pas promettre une garantie
  // qui ne s'applique pas à ce fournisseur précis.
  const isClaudeCli = provider === "claude-code";
  const workModeCopy = isClaudeCli
    ? "Claude Code exécute lui-même ses lectures, écritures et commandes dans ton dossier de travail — sans confirmation préalable de PinLLM (limitation de sa CLI, voir Paramètres > Fournisseurs)."
    : "Décris ce que tu veux que l'agent fasse dans ton dossier de travail. Chaque lecture est automatique, chaque écriture ou commande te sera d'abord présentée pour confirmation.";

  return (
    <div className="chat-panel">
      <div className="chat-messages">
        {visible.length === 0 ? (
          <div className="chat-empty">
            <h2>Nouvelle session</h2>
            <p>
              {mode === "chat"
                ? "Pose une question — aucun fichier n'est lu ni modifié en mode Chat, juste une réponse directe du modèle."
                : workModeCopy}
            </p>
            <p className="field-hint" style={{ marginTop: 10 }}>
              PinLLM fonctionne avec ta propre clé API, chez le fournisseur de ton choix (11 au choix —
              OpenAI, Anthropic, Google, Mistral, Ollama en local…) — rien ne transite par un serveur
              intermédiaire. Configurable dans Paramètres &gt; Fournisseurs.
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
