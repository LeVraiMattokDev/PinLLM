import { describe, expect, it } from "vitest";

import { editionFromLicense, hasFeature } from "./features";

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
});
