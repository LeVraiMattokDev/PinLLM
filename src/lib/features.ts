import type { LicenseStatus } from "@/types";

export type Edition = "free" | "pro" | "team";
export type ProductFeature =
  | "manualModels"
  | "tokRouterAuto"
  | "pinCode"
  | "council"
  | "advancedVault"
  | "smartCompression"
  | "contextDebugger"
  | "replayCompareMerge"
  | "mcp"
  | "skills"
  | "localModels"
  | "advancedAnalytics"
  | "sharedWorkspaces"
  | "roles"
  | "sharedBudgets"
  | "auditLogs";

const FREE = new Set<ProductFeature>(["manualModels", "localModels"]);
const PRO = new Set<ProductFeature>([
  ...FREE,
  "tokRouterAuto",
  "pinCode",
  "council",
  "advancedVault",
  "smartCompression",
  "contextDebugger",
  "replayCompareMerge",
  "mcp",
  "skills",
  "advancedAnalytics",
]);
const TEAM = new Set<ProductFeature>([
  ...PRO,
  "sharedWorkspaces",
  "roles",
  "sharedBudgets",
  "auditLogs",
]);

export function editionFromLicense(license: LicenseStatus): Edition {
  if (license.edition === "team") return "team";
  if (license.state === "valid") return license.edition === "free" ? "free" : "pro";
  return "free";
}

export function hasFeature(edition: Edition, feature: ProductFeature): boolean {
  return (edition === "team" ? TEAM : edition === "pro" ? PRO : FREE).has(feature);
}

export function featuresForLicense(license: LicenseStatus): ReadonlySet<ProductFeature> {
  const edition = editionFromLicense(license);
  return edition === "team" ? TEAM : edition === "pro" ? PRO : FREE;
}
