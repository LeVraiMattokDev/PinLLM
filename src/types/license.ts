// Miroir TypeScript de `src-tauri/src/commands/license_cmds.rs::LicenseStatus`.

export type LicenseState = "none" | "valid" | "invalid";

export interface LicenseStatus {
  state: LicenseState;
  /** Edition commerciale resolue par le service de licence quand disponible. */
  edition?: "free" | "pro" | "team";
  /** Motif lisible quand `state === "invalid"` (ex. "Licence expirée"). */
  reason?: string;
  /** Unix seconds, dernière vérification en ligne réussie auprès de LicenseGate. */
  lastVerifiedAt?: number;
  /** `true` si valide uniquement grâce au cache — le serveur n'a pas pu être recontacté. */
  offlineGrace?: boolean;
}
