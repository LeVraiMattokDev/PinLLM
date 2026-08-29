import { describe, expect, it } from "vitest";

import { DEFAULT_APP_SETTINGS, type ChatMessage } from "@/types";
import { needsConfirmation, prepareContext } from "./agentLoop";

describe("sécurité de la boucle agentique", () => {
  it("sépare l'auto-approbation des fichiers et du shell", () => {
    const settings = { ...DEFAULT_APP_SETTINGS, autoApproveWork: true, autoApproveShell: false };
    expect(needsConfirmation("edit_file", settings)).toBe(false);
    expect(needsConfirmation("execute_command", settings)).toBe(true);
    expect(needsConfirmation("git_commit", settings)).toBe(true);
    expect(needsConfirmation("remember_memory", settings)).toBe(true);
  });

  it("borne les sorties d'outils sans modifier l'historique original", () => {
    const longOutput = "x".repeat(12_000);
    const messages: ChatMessage[] = [
      { role: "user", content: "Analyse le projet" },
      { role: "assistant", toolCalls: [{ id: "1", name: "read_file", arguments: {} }] },
      { role: "tool", toolCallId: "1", toolName: "read_file", content: longOutput },
      { role: "user", content: "Continue" },
    ];
    const prepared = prepareContext(messages, {
      ...DEFAULT_APP_SETTINGS,
      maxToolOutputChars: 2_000,
      contextBudgetTokens: 4_000,
    });
    const tool = prepared.find((message) => message.role === "tool");
    expect(tool?.content).toContain("sortie d'outil reduite");
    expect(tool?.content?.length).toBeLessThan(2_200);
    expect(messages[2].content).toHaveLength(12_000);
  });
});
