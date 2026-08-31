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

/**
 * Édition déduite de la seule licence locale, utilisée quand aucun droit signé
 * par TokRouter n'est disponible.
 *
 * La licence locale ne porte aucune notion d'édition : `LicenseStatus` ne
 * contient que `state`/`reason`/`lastVerifiedAt`/`offlineGrace` (voir la note
 * de contrat sur le type). Elle répond donc à « cette installation est-elle
 * activée ? », jamais à « à quel palier ? ». Une version précédente lisait un
 * `license.edition` que le backend n'envoie pas : la branche « free » était
 * morte et toute licence valide donnait « pro ». Le comportement est inchangé,
 * il est simplement écrit tel qu'il est.
 *
 * Le palier réel vient de `featuresForEntitlements`, à partir du contrat signé.
 */
export function editionFromLicense(license: LicenseStatus): Edition {
  return license.state === "valid" ? "pro" : "free";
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
