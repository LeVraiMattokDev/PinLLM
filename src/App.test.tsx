import { cleanup, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import App from "./App";
import { usePinLLMStore } from "@/lib/store";
import { DEFAULT_APP_SETTINGS, DEFAULT_PRODUCT_DATA, type AppSettings } from "@/types";

const apiMocks = vi.hoisted(() => ({
  getLicenseStatus: vi.fn(),
  getSoul: vi.fn(),
  getMemory: vi.fn(),
  listPluginTools: vi.fn(),
  getSettings: vi.fn(),
  getWorkspace: vi.fn(),
  getLastWorkspacePath: vi.fn(),
  setWorkspace: vi.fn(),
  listApiKeyStatus: vi.fn(),
  listProviders: vi.fn(),
  getProductData: vi.fn(),
  listAvailableModels: vi.fn(),
}));

vi.mock("@/lib/tauri", () => ({ api: apiMocks }));

vi.mock("@/components/layout/TitleBar", () => ({ default: () => null }));
vi.mock("@/components/workspace/WorkspacePicker", () => ({ default: () => null }));
vi.mock("@/components/chat/ChatView", () => ({ default: () => null }));
vi.mock("@/components/actions/ActionLog", () => ({ default: () => null }));
vi.mock("@/components/confirm/ConfirmDialog", () => ({ default: () => null }));
vi.mock("@/components/settings/SettingsPanel", () => ({ default: () => null }));
vi.mock("@/components/stats/StatsPanel", () => ({ default: () => null }));
vi.mock("@/components/history/HistoryPanel", () => ({ default: () => null }));
vi.mock("@/components/license/LicenseGate", () => ({ default: () => null }));
vi.mock("@/components/onboarding/OnboardingTour", () => ({ default: () => null }));
vi.mock("@/components/layout/UpdateBanner", () => ({ default: () => null }));
vi.mock("@/components/layout/AppSidebar", () => ({ default: () => null }));
vi.mock("@/components/product/ProductWorkspace", () => ({ default: () => null }));

function settingsWith(defaultMode: AppSettings["defaultMode"]): AppSettings {
  return {
    ...DEFAULT_APP_SETTINGS,
    defaultMode,
    reopenLastWorkspace: false,
    onboardingSeen: true,
  };
}

async function bootWith(defaultMode: AppSettings["defaultMode"], initialMode: "chat" | "work" | "compare") {
  usePinLLMStore.setState({ mode: initialMode, productArea: initialMode === "work" ? "pincode" : "chat" });
  apiMocks.getSettings.mockResolvedValueOnce(settingsWith(defaultMode));

  render(<App />);

  await waitFor(() => {
    expect(usePinLLMStore.getState().workspaceLoading).toBe(false);
  });
}

describe("App startup mode", () => {
  beforeEach(() => {
    usePinLLMStore.setState({
      workspace: null,
      workspaceLoading: true,
      providers: [],
      provider: "",
      models: [],
      model: "",
      mode: "work",
      productArea: "chat",
      productData: DEFAULT_PRODUCT_DATA,
      license: { state: "none" },
      licenseLoading: true,
      settings: DEFAULT_APP_SETTINGS,
    });

    apiMocks.getLicenseStatus.mockResolvedValue({ state: "valid" });
    apiMocks.getSoul.mockResolvedValue({ name: "", description: "", instructions: "" });
    apiMocks.getMemory.mockResolvedValue("");
    apiMocks.listPluginTools.mockResolvedValue([]);
    apiMocks.listApiKeyStatus.mockResolvedValue([]);
    apiMocks.listProviders.mockResolvedValue([]);
    apiMocks.getProductData.mockResolvedValue(DEFAULT_PRODUCT_DATA);
    apiMocks.listAvailableModels.mockResolvedValue([]);
    apiMocks.getWorkspace.mockResolvedValue(null);
    apiMocks.getLastWorkspacePath.mockResolvedValue(null);
  });

  afterEach(() => {
    cleanup();
    vi.clearAllMocks();
  });

  it.each([
    ["chat", "work", "chat"],
    ["work", "compare", "pincode"],
    ["compare", "chat", "chat"],
  ] as const)(
    "applique le mode %s sauvegardé au lancement",
    async (defaultMode, initialMode, expectedArea) => {
      await bootWith(defaultMode, initialMode);

      expect(usePinLLMStore.getState().mode).toBe(defaultMode);
      expect(usePinLLMStore.getState().productArea).toBe(expectedArea);
    }
  );

  it("retombe sur Work lorsque aucun mode par défaut n'est sauvegardé", async () => {
    await bootWith(null, "compare");

    expect(usePinLLMStore.getState().mode).toBe("work");
    expect(usePinLLMStore.getState().productArea).toBe("pincode");
  });
});
