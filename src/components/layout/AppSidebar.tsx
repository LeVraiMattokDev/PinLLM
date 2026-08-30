import { usePinLLMStore } from "@/lib/store";
import type { ProductArea } from "@/types";
import { featuresForEntitlements, type ProductFeature } from "@/lib/features";
import pinLlmLogo from "@/assets/pinllm-logo.png";

const NAV: Array<{ id: ProductArea; label: string; hint: string; feature?: ProductFeature }> = [
  { id: "chat", label: "Chat", hint: "Conversation universelle" },
  { id: "tokrouter", label: "TokRouter", hint: "Une clé, tous les modèles" },
  { id: "pincode", label: "PinCode", hint: "Agent de développement", feature: "pinCode" },
  { id: "workspaces", label: "Espaces de travail", hint: "Projets et accès" },
  { id: "contextVault", label: "Contexte", hint: "Contexte permanent", feature: "advancedVault" },
  { id: "skills", label: "Compétences", hint: "Assistants portables", feature: "skills" },
  { id: "integrations", label: "Intégrations", hint: "MCP et outils", feature: "mcp" },
  { id: "usage", label: "Utilisation", hint: "Budget et économies" },
];

export default function AppSidebar() {
  const area = usePinLLMStore((state) => state.productArea);
  const setArea = usePinLLMStore((state) => state.setProductArea);
  const setMode = usePinLLMStore((state) => state.setMode);
  const clearConversation = usePinLLMStore((state) => state.clearConversation);
  const setHistoryOpen = usePinLLMStore((state) => state.setHistoryOpen);
  const setSettingsOpen = usePinLLMStore((state) => state.setSettingsOpen);
  const agentRunning = usePinLLMStore((state) => state.agentRunning);
  const license = usePinLLMStore((state) => state.license);
  const tokRouterEntitlements = usePinLLMStore((state) => state.tokRouterEntitlements);
  const features = featuresForEntitlements(license, tokRouterEntitlements);

  function navigate(next: ProductArea) {
    setArea(next);
    if (next !== "pincode") setMode("chat");
    if (next === "pincode") setMode("work");
  }

  return (
    <aside className="app-sidebar" aria-label="Navigation principale">
      <div className="sidebar-brand">
        <img src={pinLlmLogo} alt="" aria-hidden="true" />
        <div>
          <strong>PinLLM</strong>
          <span>Powered by TokRouter</span>
        </div>
      </div>

      <button
        type="button"
        className="sidebar-new-chat"
        disabled={agentRunning}
        onClick={() => {
          clearConversation();
          navigate("chat");
        }}
      >
        <span aria-hidden="true">+</span>
        Nouvelle conversation
      </button>

      <button type="button" className="sidebar-history" onClick={() => setHistoryOpen(true)}>
        Historique
      </button>

      <nav className="sidebar-nav">
        {NAV.map((item) => {
          const locked = item.feature ? !features.has(item.feature) : false;
          return (
            <button
              type="button"
              key={item.id}
              className={area === item.id ? "active" : ""}
              onClick={() => !locked && navigate(item.id)}
              disabled={locked || agentRunning}
              title={locked ? "Disponible dans PinLLM Pro" : undefined}
              aria-current={area === item.id ? "page" : undefined}
            >
              <span>{item.label}</span>
              <small>{locked ? "Pro" : item.hint}</small>
            </button>
          );
        })}
      </nav>

      <div className="sidebar-footer">
        <button type="button" onClick={() => setArea("tokrouter")} disabled={agentRunning}>
          Modèles
        </button>
        <button type="button" onClick={() => setSettingsOpen(true)} disabled={agentRunning}>
          Paramètres
        </button>
      </div>
    </aside>
  );
}
