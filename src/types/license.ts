// Miroir TypeScript de `src-tauri/src/commands/license_cmds.rs::LicenseStatus`.

export type LicenseState = "none" | "valid" | "invalid";

/**
 * Note de contrat : il n'y a **pas** de champ `edition` ici, et il ne faut pas
 * en réintroduire un « au cas où ». Le miroir Rust
 * (`license_cmds.rs::LicenseStatus`) sérialise exactement `state`, `reason`,
 * `lastVerifiedAt` et `offlineGrace` — rien d'autre. Le champ optionnel
 * `edition?` qui figurait ici décrivait une donnée que le backend n'a jamais
 * envoyée : `editionFromLicense` le lisait, le trouvait toujours `undefined`,
 * et retombait donc systématiquement sur « pro » pour toute licence valide.
 * Comme il était déclaré optionnel, TypeScript ne pouvait pas le signaler.
 *
 * L'édition commerciale vient des droits signés par TokRouter
 * (`TokRouterEntitlements.edition`), qui est un autre objet — c'est lui qui
 * fait autorité, et lui seul.
 */
export interface LicenseStatus {
  state: LicenseState;
  /** Motif lisible quand `state === "invalid"` (ex. "Licence expirée"). */
  reason?: string;
  /** Unix seconds, dernière vérification en ligne réussie auprès de LicenseGate. */
  lastVerifiedAt?: number;
  /** `true` si valide uniquement grâce au cache — le serveur n'a pas pu être recontacté. */
  offlineGrace?: boolean;
}
