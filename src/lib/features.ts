import type { LicenseStatus, TokRouterEntitlements } from "@/types";

export type Edition = "free" | "pro" | "team";

/**
 * Vocabulaire de droits partagé avec TokRouter (`PINLLM_FEATURE_CODES` côté
 * serveur). Source unique : le type `ProductFeature` en est dérivé, et
 * `featuresForEntitlements` filtre les codes reçus contre cette même liste —
 * une seconde liste écrite à la main divergerait au premier code ajouté, et
 * un droit pourtant signé serait alors silencieusement ignoré.
 */
export const PRODUCT_FEATURES = [
  "manualModels",
  "tokRouterAuto",
  "pinCode",
  "council",
  "advancedVault",
  "smartCompression",
  "contextDebugger",
  "replayCompareMerge",
  "mcp",
  "skills",
  "localModels",
  "advancedAnalytics",
  "sharedWorkspaces",
  "roles",
  "sharedBudgets",
  "auditLogs",
] as const;

export type ProductFeature = (typeof PRODUCT_FEATURES)[number];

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
const TEAM = new Set<ProductFeature>([...PRO, "sharedWorkspaces", "roles", "sharedBudgets", "auditLogs"]);

export function editionFromLicense(license: LicenseStatus): Edition {
  if (license.edition === "team") return "team";
  if (license.state === "valid") return license.edition === "free" ? "free" : "pro";
  return "free";
}

export function hasFeature(edition: Edition, feature: ProductFeature): boolean {
  return (edition === "team" ? TEAM : edition === "pro" ? PRO : FREE).has(feature);
}

export function featuresForLicense(license: LicenseStatus): ReadonlySet<ProductFeature> {
  return featuresForEntitlements(license, null);
}

export function featuresForEntitlements(
  license: LicenseStatus,
  tokRouterEntitlements: TokRouterEntitlements | null
): ReadonlySet<ProductFeature> {
  if (
    tokRouterEntitlements?.status === "active" &&
    (!tokRouterEntitlements.expiresAt || tokRouterEntitlements.expiresAt > Date.now())
  ) {
    const requested = tokRouterEntitlements.featureCodes.filter((feature): feature is ProductFeature =>
      (PRODUCT_FEATURES as readonly string[]).includes(feature)
    );
    // Le contrat signé est autoritaire. Une liste vide signifie qu'aucune
    // fonction commerciale n'est accordée, pas qu'il faut reconstruire un
    // baseline implicite à partir du nom de l'édition.
    return new Set(requested);
  }
  if (tokRouterEntitlements?.status === "active") return FREE;
  if (tokRouterEntitlements?.status === "inactive") return FREE;
  const edition = editionFromLicense(license);
  return edition === "team" ? TEAM : edition === "pro" ? PRO : FREE;
}
