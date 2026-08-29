import { useMemo } from "react";

import { usePinLLMStore } from "@/lib/store";
import { TOOL_SPECS } from "@/llm/tools";
import type { ContextCategory } from "@/types";

function tokens(value: string): number {
  return Math.ceil(value.length / 4);
}

function redact(value: string): string {
  return value
    .replace(/\b(sk-[A-Za-z0-9_-]{12,}|AIza[A-Za-z0-9_-]{16,})\b/g, "[SECRET REDACTED]")
    .replace(/(authorization|api[_ -]?key|token|password)\s*[:=]\s*[^\s,;]+/gi, "$1: [SECRET REDACTED]");
}

export default function ContextDebugger({ onClose }: { onClose: () => void }) {
  const messages = usePinLLMStore((state) => state.messages);
  const soul = usePinLLMStore((state) => state.soul);
  const memory = usePinLLMStore((state) => state.memory);
  const mode = usePinLLMStore((state) => state.mode);
  const workspace = usePinLLMStore((state) => state.workspace);
  const productData = usePinLLMStore((state) => state.productData);
  const model = usePinLLMStore((state) => state.model);
  const provider = usePinLLMStore((state) => state.provider);
  const availableModels = usePinLLMStore((state) => state.availableModels);
  const disabled = usePinLLMStore((state) => state.disabledContextCategories);
  const lastContextCompression = usePinLLMStore((state) => state.lastContextCompression);
  const setEnabled = usePinLLMStore((state) => state.setContextCategoryEnabled);

  const categories = useMemo<ContextCategory[]>(() => {
    const currentPrompt = [...messages].reverse().find((message) => message.role === "user")?.content ?? "";
    const previousMessages = messages.slice(0, Math.max(0, messages.length - 1));
    const workspaceItems = productData.contextItems.filter(
      (item) =>
        item.enabled &&
        (item.workspaceIds.length === 0 || (!!workspace && item.workspaceIds.includes(workspace.root)))
    );
    const system = mode === "work" ? soul.work : soul.chat;
    return [
      {
        id: "system",
        label: "System instructions",
        tokens: tokens(system),
        enabled: !disabled.includes("system"),
        preview: system,
      },
      {
        id: "memory",
        label: "Memory",
        tokens: tokens(memory),
        enabled: !disabled.includes("memory"),
        preview: memory,
      },
      {
        id: "conversation",
        label: "Conversation",
        tokens: tokens(JSON.stringify(previousMessages)),
        enabled: !disabled.includes("conversation"),
        preview: previousMessages
          .map((message) => `${message.role}: ${message.content ?? "[attachment/tool]"}`)
          .join("\n\n"),
      },
      {
        id: "workspace",
        label: "Workspace knowledge",
        tokens: tokens(workspaceItems.map((item) => item.content).join("\n")),
        enabled: !disabled.includes("workspace"),
        preview: workspaceItems
          .map((item) => `[${item.sourceTrust}] ${item.title}\n${item.content}`)
          .join("\n\n"),
      },
      {
        id: "tools",
        label: "Tools / MCP",
        tokens: tokens(JSON.stringify(TOOL_SPECS)),
        enabled: !disabled.includes("tools"),
        preview: TOOL_SPECS.map((tool) => `${tool.name}: ${tool.description}`).join("\n"),
      },
      ...(lastContextCompression
        ? [
            {
              id: "compression",
              label: "Smart compression summary",
              tokens: tokens(lastContextCompression.summary),
              enabled: true,
              preview: lastContextCompression.summary,
            },
          ]
        : []),
      {
        id: "prompt",
        label: "Current prompt",
        tokens: tokens(currentPrompt),
        enabled: true,
        preview: currentPrompt,
      },
    ];
  }, [
    disabled,
    lastContextCompression,
    memory,
    messages,
    mode,
    productData.contextItems,
    soul.chat,
    soul.work,
    workspace,
  ]);

  const total = categories
    .filter((category) => category.enabled)
    .reduce((sum, category) => sum + category.tokens, 0);
  const metadata = availableModels.find((item) => item.provider === provider && item.id === model);
  const contextLimit = metadata?.contextWindow;
  const usedPct = contextLimit ? Math.min(100, (total / contextLimit) * 100) : undefined;

  return (
    <div className="modal-overlay context-debugger-overlay" onClick={onClose}>
      <div className="modal modal-lg context-debugger" onClick={(event) => event.stopPropagation()}>
        <div className="modal-header">
          <div>
            <span className="product-eyebrow">Context Debugger</span>
            <h3>Ce qui sera envoye au modele</h3>
          </div>
        </div>
        <div className="context-total">
          <div>
            <strong>{total.toLocaleString()} tokens</strong>
            <span>
              {contextLimit
                ? `${usedPct?.toFixed(0)}% de ${contextLimit.toLocaleString()}`
                : "Limite de contexte inconnue"}
            </span>
          </div>
          <div className="budget-progress">
            <span style={{ width: `${usedPct ?? 0}%` }} />
          </div>
        </div>
        <div className="context-category-list">
          {categories.map((category) => (
            <details key={category.id} className={category.enabled ? "" : "disabled"}>
              <summary>
                <span>{category.label}</span>
                <strong>{category.tokens.toLocaleString()} tokens</strong>
                {category.id !== "prompt" &&
                  category.id !== "compression" &&
                  !(mode === "work" && category.id === "system") && (
                    <button
                      type="button"
                      onClick={(event) => {
                        event.preventDefault();
                        setEnabled(category.id, !category.enabled);
                      }}
                    >
                      {category.enabled ? "Desactiver" : "Activer"}
                    </button>
                  )}
              </summary>
              <pre>{redact(category.preview || "Aucun contenu")}</pre>
            </details>
          ))}
        </div>
        <div className="security-note">
          Les motifs de secrets courants sont masques dans cette vue. Les credentials du trousseau OS ne sont
          jamais charges par le debugger.
        </div>
        <div className="modal-footer">
          <button type="button" className="btn btn-primary" onClick={onClose}>
            Fermer
          </button>
        </div>
      </div>
    </div>
  );
}
