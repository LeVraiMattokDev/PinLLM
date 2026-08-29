import { beforeEach, describe, expect, it } from "vitest";

import { usePinLLMStore } from "./store";

describe("store agent", () => {
  beforeEach(() => {
    usePinLLMStore.setState({ stopRequested: false, agentRunning: false, streamingContent: "" });
  });

  it("réinitialise une ancienne demande d'arrêt au lancement suivant", () => {
    usePinLLMStore.getState().requestStop();
    expect(usePinLLMStore.getState().stopRequested).toBe(true);
    usePinLLMStore.getState().setAgentRunning(true);
    expect(usePinLLMStore.getState().stopRequested).toBe(false);
  });

  it("conserve le contenu reçu en streaming", () => {
    usePinLLMStore.getState().setStreamingContent("Bon");
    usePinLLMStore.getState().setStreamingContent(usePinLLMStore.getState().streamingContent + "jour");
    expect(usePinLLMStore.getState().streamingContent).toBe("Bonjour");
  });
});
