import { describe, expect, it } from "vitest";

import { editionFromLicense, featuresForEntitlements, hasFeature } from "./features";

describe("centralized product entitlements", () => {
  it("maps a valid legacy license to Pro without component-specific checks", () => {
    expect(editionFromLicense({ state: "valid" })).toBe("pro");
  });

  it("keeps Team-only capabilities out of Pro", () => {
    expect(hasFeature("pro", "pinCode")).toBe(true);
    expect(hasFeature("pro", "sharedWorkspaces")).toBe(false);
    expect(hasFeature("team", "sharedWorkspaces")).toBe(true);
  });

  it("keeps manual BYOK and local models available in Free", () => {
    expect(hasFeature("free", "manualModels")).toBe(true);
    expect(hasFeature("free", "localModels")).toBe(true);
    expect(hasFeature("free", "council")).toBe(false);
  });

  it("activates and deactivates features from signed TokRouter entitlements", () => {
    const active = featuresForEntitlements(
      { state: "valid" },
      {
        status: "active",
        edition: "pro",
        featureCodes: ["tokRouterAuto", "pinCode"],
        checkedAt: Date.now(),
      }
    );
    expect(active.has("tokRouterAuto")).toBe(true);
    expect(active.has("council")).toBe(false);

    const inactive = featuresForEntitlements(
      { state: "valid" },
      { status: "inactive", featureCodes: [], checkedAt: Date.now() }
    );
    expect(inactive.has("pinCode")).toBe(false);
    expect(inactive.has("manualModels")).toBe(true);
  });
});
