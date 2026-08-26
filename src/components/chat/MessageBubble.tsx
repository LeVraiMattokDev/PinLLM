import type { ChatMessage } from "@/types";

export default function MessageBubble({ message }: { message: ChatMessage }) {
  const isUser = message.role === "user";
  return <div className={`message ${isUser ? "message-user" : "message-assistant"}`}>{message.content}</div>;
}
