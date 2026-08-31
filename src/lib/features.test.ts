import { describe, expect, it } from "vitest";

import { PRODUCT_FEATURES, editionFromLicense, featuresForEntitlements, hasFeature } from "./features";

describe("centralized product entitlements", () => {
  it("maps a valid legacy license to Pro without component-specific checks", () => {
    expect(editionFromLicense({ state: "valid" })).toBe("pro");
  });

  /**
   * `LicenseStatus` ne porte pas d'édition — le backend Rust n'en sérialise
   * aucune. Ce test fige le contrat réel : seuls `state`/`reason`/
   * `lastVerifiedAt`/`offlineGrace` circulent, et l'édition vient des droits
   * signés par TokRouter. Ré-ajouter un `edition?` sur `LicenseStatus` ferait
   * échouer la compilation ici, ce qui est exactement le but : c'est ce champ
   * fantôme qui rendait la branche « free » morte et promouvait en « pro »
   * toute licence valide sans que personne ne le voie.
   */
  it("derives the tier from the licence state alone, never from a phantom edition field", () => {
    expect(editionFromLicense({ state: "valid", offlineGrace: true })).toBe("pro");
    expect(editionFromLicense({ state: "invalid", reason: "Licence expirée" })).toBe("free");
    expect(editionFromLicense({ state: "none" })).toBe("free");
    // @ts-expect-error `edition` n'existe pas sur LicenseStatus — voir la note de contrat sur le type.
    expect(editionFromLicense({ state: "valid", edition: "free" })).toBe("pro");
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

  it("honours every code of the shared vocabulary, so a new feature is never silently dropped", () => {
    // Régression : la liste filtrant les codes reçus était écrite une seconde
    // fois à la main. Un code ajouté au vocabulaire mais oublié dans ce filtre
    // aurait été ignoré alors même que TokRouter l'a signé.
    const granted = featuresForEntitlements(
      { state: "valid" },
      { status: "active", edition: "team", featureCodes: [...PRODUCT_FEATURES], checkedAt: Date.now() }
    );
    expect(granted.size).toBe(PRODUCT_FEATURES.length);
  });

  it("treats expired or empty signed grants as Free instead of inferring Pro rights", () => {
    const expired = featuresForEntitlements(
      { state: "valid" },
      {
        status: "active",
        edition: "pro",
        featureCodes: ["pinCode"],
        checkedAt: Date.now() - 10_000,
        expiresAt: Date.now() - 1,
      }
    );
    expect(expired.has("pinCode")).toBe(false);

    const empty = featuresForEntitlements(
      { state: "valid" },
      { status: "active", edition: "pro", featureCodes: [], checkedAt: Date.now() }
    );
    expect(empty.has("pinCode")).toBe(false);
  });
});
