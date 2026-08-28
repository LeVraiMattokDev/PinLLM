import type { ChatMessage } from "@/types";
import { usePinLLMStore } from "@/lib/store";
import { useClipboardCopy } from "@/lib/useClipboardCopy";
import CopyableError from "@/components/common/CopyableError";
import MessageContent from "./MessageContent";

export default function MessageBubble({ message }: { message: ChatMessage }) {
  const isUser = message.role === "user";
  const reasoning = message.reasoning?.trim();
  const provider = usePinLLMStore((s) => s.provider);
  const model = usePinLLMStore((s) => s.model);
  const mode = usePinLLMStore((s) => s.mode);
  const [copied, copy] = useClipboardCopy();

  if (message.isError && message.content) {
    return (
      <div className="message message-assistant">
        <CopyableError
          message={message.content}
          context={`Fournisseur: ${provider} · Modèle: ${model} · Mode: ${mode} · ${new Date().toISOString()}`}
        />
      </div>
    );
  }

  return (
    <div className={`message ${isUser ? "message-user" : "message-assistant"}`}>
      {reasoning && (
        <details className="message-reasoning">
          <summary>Réflexion du modèle</summary>
          <div className="message-reasoning-body">{reasoning}</div>
        </details>
      )}
      {message.content && <MessageContent content={message.content} />}
      {!isUser && message.content && (
        <button type="button" className="message-copy-btn" onClick={() => copy(message.content ?? "")}>
          {copied ? "Copié !" : "Copier"}
        </button>
      )}
    </div>
  );
}
