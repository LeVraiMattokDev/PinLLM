import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { usePinLLMStore } from "@/lib/store";
import type { ModelInfo, ProviderInfo } from "@/types";
import { DEFAULT_APP_SETTINGS } from "@/types";
import TitleBar from "./TitleBar";

const apiMock = vi.hoisted(() => ({
  listModels: vi.fn(),
  saveSettings: vi.fn(),
}));

vi.mock("@/lib/tauri", () => ({ api: apiMock }));

const PROVIDERS: ProviderInfo[] = [
  {
    id: "openai",
    name: "OpenAI",
    kind: "openAiCompatible",
    baseUrl: "https://api.openai.com/v1",
    baseUrlConfigurable: false,
    apiKeyRequired: true,
    oauthAvailable: false,
    docsUrl: "https://example.test/openai",
    hasSignupUrl: true,
  },
  {
    id: "ollama",
    name: "Ollama (local)",
    kind: "openAiCompatible",
    baseUrl: "http://localhost:11434/v1",
    baseUrlConfigurable: true,
    apiKeyRequired: false,
    oauthAvailable: false,
    docsUrl: "https://example.test/ollama",
    hasSignupUrl: false,
  },
];

const MODELS: Record<string, ModelInfo[]> = {
  openai: [
    { id: "gpt-4o-mini", label: "GPT-4o mini" },
    { id: "gpt-4.1", label: "GPT-4.1" },
  ],
  ollama: [{ id: "llama3.2", label: "Llama 3.2" }],
};

function seedStore(overrides: Partial<ReturnType<typeof usePinLLMStore.getState>> = {}) {
  usePinLLMStore.setState({
    workspace: null,
    providers: PROVIDERS,
    apiKeyStatus: [{ provider: "openai", configured: true }],
    tokRouterEntitlements: null,
    license: { state: "valid" },
    provider: "openai",
    models: MODELS.openai,
    modelsLoading: false,
    modelsError: null,
    model: "gpt-4o-mini",
    mode: "work",
    agentRunning: false,
    pendingConfirmation: null,
    settings: { ...DEFAULT_APP_SETTINGS },
    ...overrides,
  });
}

describe("TitleBar provider and model selectors", () => {
  beforeEach(() => {
    apiMock.listModels.mockReset();
    apiMock.saveSettings.mockReset();
    apiMock.listModels.mockImplementation(async (provider: string) => MODELS[provider] ?? []);
    apiMock.saveSettings.mockResolvedValue(undefined);
    seedStore();
  });

  afterEach(() => cleanup());

  it("ouvre la liste des fournisseurs et change le fournisseur actif", async () => {
    render(<TitleBar />);

    fireEvent.click(screen.getByRole("button", { name: "OpenAI" }));
    const menu = screen.getByRole("listbox", { name: "Fournisseur LLM" });
    fireEvent.click(within(menu).getByRole("option", { name: "Ollama (local)" }));

    expect(usePinLLMStore.getState().provider).toBe("ollama");
    expect(screen.queryByRole("listbox", { name: "Fournisseur LLM" })).not.toBeInTheDocument();
    await waitFor(() => expect(apiMock.listModels).toHaveBeenCalledWith("ollama"));
  });

  it("ouvre la liste des modèles et sélectionne un modèle", async () => {
    render(<TitleBar />);
    await waitFor(() => expect(apiMock.listModels).toHaveBeenCalledWith("openai"));

    fireEvent.click(screen.getByRole("button", { name: "Afficher les modèles" }));
    const menu = screen.getByRole("listbox", { name: "Modèle LLM" });
    fireEvent.click(within(menu).getByRole("option", { name: /GPT-4\.1/ }));

    expect(usePinLLMStore.getState().model).toBe("gpt-4.1");
    expect(screen.getByRole("combobox")).toHaveValue("gpt-4.1");
    expect(screen.queryByRole("listbox", { name: "Modèle LLM" })).not.toBeInTheDocument();
  });

  it("autorise la saisie manuelle d'un modèle quand le fournisseur n'est pas prêt", () => {
    seedStore({ apiKeyStatus: [], models: [], model: "" });
    render(<TitleBar />);

    const input = screen.getByRole("combobox");
    expect(input).toBeEnabled();
    fireEvent.change(input, { target: { value: "custom-model-v1" } });

    expect(usePinLLMStore.getState().model).toBe("custom-model-v1");
    expect(input).toHaveValue("custom-model-v1");
    expect(apiMock.listModels).not.toHaveBeenCalled();
  });

  it("ferme le menu fournisseur avec Échap ou un clic extérieur", () => {
    render(<TitleBar />);
    const trigger = screen.getByRole("button", { name: "OpenAI" });

    fireEvent.click(trigger);
    fireEvent.keyDown(document, { key: "Escape" });
    expect(screen.queryByRole("listbox", { name: "Fournisseur LLM" })).not.toBeInTheDocument();

    fireEvent.click(trigger);
    fireEvent.pointerDown(document.body);
    expect(screen.queryByRole("listbox", { name: "Fournisseur LLM" })).not.toBeInTheDocument();
  });

  it("affiche un menu de routing personnalisé et sélectionne un profil", () => {
    render(<TitleBar />);

    fireEvent.click(screen.getByRole("button", { name: "Profil de routing" }));
    const menu = screen.getByRole("listbox", { name: "Profil de routing" });
    fireEvent.click(within(menu).getByRole("option", { name: /Rapide Réponse rapide/ }));

    expect(usePinLLMStore.getState().routingProfile).toBe("fast");
    expect(screen.queryByRole("listbox", { name: "Profil de routing" })).not.toBeInTheDocument();
  });

  it("désactive PinCode, Council et Auto quand le droit signé ne les accorde pas", async () => {
    seedStore({
      mode: "work",
      routingProfile: "auto",
      tokRouterEntitlements: {
        status: "active",
        edition: "free",
        featureCodes: ["manualModels"],
        checkedAt: Date.now(),
        expiresAt: Date.now() + 60_000,
      },
    });
    render(<TitleBar />);

    await waitFor(() => expect(usePinLLMStore.getState().mode).toBe("chat"));
    expect(usePinLLMStore.getState().routingProfile).toBe("manual");
    expect(screen.getByRole("button", { name: "PinCode" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Council" })).toBeDisabled();
  });
});
