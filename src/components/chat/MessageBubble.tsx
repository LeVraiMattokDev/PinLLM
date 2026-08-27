import type { ChatMessage } from "@/types";

export default function MessageBubble({ message }: { message: ChatMessage }) {
  const isUser = message.role === "user";
  const reasoning = message.reasoning?.trim();
  return (
    <div className={`message ${isUser ? "message-user" : "message-assistant"}`}>
      {reasoning && (
        <details className="message-reasoning">
          <summary>Réflexion du modèle</summary>
          <div className="message-reasoning-body">{reasoning}</div>
        </details>
      )}
      {message.content}
    </div>
  );
}
