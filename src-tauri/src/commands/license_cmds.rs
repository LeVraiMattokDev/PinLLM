//! Commandes Tauri pour l'activation/désactivation de licence via
//! LicenseGate (licensegate.io) — voir `license.rs` pour l'appel API et la
//! vérification de signature. Ce fichier gère la persistance locale (clé +
//! horodatage de dernière vérification réussie, dans
//! `<app_data_dir>/license.json` — pas un secret, pas de trousseau OS,
//! même logique que `provider_overrides.rs`) et la politique de
//! revérification périodique choisie pour l'appli : une vérification en
//! ligne réussie est mise en cache pendant `RECHECK_INTERVAL_SECS` avant
//! de recontacter le serveur ; si la revérification échoue pour une raison
//! réseau (pas de connexion), la dernière validation en cache continue
//! d'être honorée pendant `OFFLINE_GRACE_SECS`, puis la licence retombe en
//! `invalid` faute de confirmation. Un verdict explicite du serveur (clé
//! introuvable/inactive/expirée/etc.) l'invalide immédiatement, sans attendre
//! la fin de cette fenêtre.

use std::path::PathBuf;

use keyring::Entry;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};

use crate::error::{AppError, AppResult};
use crate::license::{self, LicenseCheckResult};
use crate::state::AppState;

/// Revérifie en ligne au plus une fois par semaine ; entre-temps, la
/// dernière validation réussie est honorée sans appel réseau.
const RECHECK_INTERVAL_SECS: i64 = 7 * 24 * 3600;

/// Durée maximale pendant laquelle une licence reste valide sans qu'une seule
/// vérification en ligne n'ait abouti.
///
/// La tolérance hors ligne était auparavant illimitée : passé le premier
/// enregistrement, il suffisait que le serveur reste injoignable — coupure
/// réseau, entrée `hosts`, machine hors ligne — pour que la licence soit
/// honorée indéfiniment. Seul un verdict explicite du serveur pouvait
/// l'invalider, verdict qu'il suffisait d'empêcher d'arriver. Une résiliation
/// ou un remboursement n'était donc jamais constaté.
///
/// Trente jours laissent largement de quoi travailler hors connexion, tout en
/// garantissant qu'une licence révoquée finit par cesser de fonctionner.
///
/// Portée réelle de ce contrôle : `license.json` n'est pas signé (voir le
/// commentaire de module), donc `last_verified_at` reste réinscriptible à la
/// main. Cette borne ferme la dérive accidentelle et l'usage prolongé après
/// résiliation ; elle n'arrête pas quelqu'un qui édite délibérément le fichier.
/// La garantie cryptographique, elle, vit dans les droits signés par TokRouter
/// (`tokrouter.rs`), vérifiés contre des clés épinglées dans le binaire.
const OFFLINE_GRACE_SECS: i64 = 30 * 24 * 3600;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredLicense {
    /// Champ de migration uniquement. Les nouvelles sauvegardes n'ecrivent
    /// jamais la cle dans ce fichier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    license_key: Option<String>,
    /// Unix seconds, dernière fois où le serveur a confirmé "valide".
    last_verified_at: i64,
}

const LICENSE_KEYRING_SERVICE: &str = "ch.mattok.pinllm";
const LICENSE_KEYRING_ACCOUNT: &str = "license";

fn license_entry() -> AppResult<Entry> {
    Ok(Entry::new(LICENSE_KEYRING_SERVICE, LICENSE_KEYRING_ACCOUNT)?)
}

fn load_license_key() -> AppResult<Option<String>> {
    match license_entry()?.get_password() {
        Ok(value) => Ok(Some(value)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn save_license_key(value: &str) -> AppResult<()> {
    license_entry()?.set_password(value)?;
    Ok(())
}

fn now() -> i64 {
    time::OffsetDateTime::now_utc().unix_timestamp()
}

fn license_store_path(app: &AppHandle) -> AppResult<PathBuf> {
    let dir = app.path().app_data_dir().map_err(|e| AppError::InvalidPath(e.to_string()))?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join("license.json"))
}

fn load_stored(app: &AppHandle) -> AppResult<Option<StoredLicense>> {
    let path = license_store_path(app)?;
    if !path.exists() {
        return Ok(None);
    }
    let raw = std::fs::read_to_string(path)?;
    if raw.trim().is_empty() {
        return Ok(None);
    }
    Ok(Some(serde_json::from_str(&raw)?))
}

/// Écriture atomique (fichier temporaire puis renommage) — même raison que
/// `settings::save`/`provider_overrides::save` : une écriture interrompue ne
/// doit jamais laisser un `license.json` tronqué. Un fichier corrompu quand
/// même produit (autre cause) est déjà toléré côté lecture : `get_license_status`
/// traite toute erreur de `load_stored` comme "aucune licence" plutôt que de planter.
fn save_stored(app: &AppHandle, stored: &StoredLicense) -> AppResult<()> {
    let path = license_store_path(app)?;
    let tmp_path = path.with_extension("json.tmp");
    std::fs::write(&tmp_path, serde_json::to_string_pretty(stored)?)?;
    std::fs::rename(&tmp_path, &path)?;
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LicenseStatus {
    /// "none" | "valid" | "invalid"
    pub state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_verified_at: Option<i64>,
    /// `true` si la licence n'est considérée valide que grâce au cache — le
    /// serveur n'a pas pu être recontacté lors de la dernière tentative.
    pub offline_grace: bool,
}

fn valid_status(last_verified_at: i64, offline_grace: bool) -> LicenseStatus {
    LicenseStatus {
        state: "valid".to_string(),
        reason: None,
        last_verified_at: Some(last_verified_at),
        offline_grace,
    }
}

fn invalid_status(reason: Option<&str>, last_verified_at: Option<i64>) -> LicenseStatus {
    LicenseStatus {
        state: "invalid".to_string(),
        reason: reason.map(|s| s.to_string()),
        last_verified_at,
        offline_grace: false,
    }
}

fn none_status() -> LicenseStatus {
    LicenseStatus { state: "none".to_string(), reason: None, last_verified_at: None, offline_grace: false }
}

/// Recharge l'état stocké, revérifie en ligne si la période de grâce est
/// écoulée, et met à jour `AppState.license` (le booléen synchrone
/// consulté par `require_license`) et le fichier local en conséquence.
/// Ne renvoie jamais `Err` en pratique : un problème de lecture locale est
/// traité comme "aucune licence" plutôt que de faire planter le montage du
/// frontend. Le retour est quand même enveloppé dans `AppResult` — pas par
/// choix, mais parce que Tauri v2 l'exige pour toute commande async qui
/// prend un `State<'_, T>` en paramètre (type par référence, non
/// convertible en type possédé — voir la doc "Calling Rust" de Tauri,
/// section limitations des commandes async).
#[tauri::command]
pub async fn get_license_status(app: AppHandle, state: State<'_, AppState>) -> AppResult<LicenseStatus> {
    let stored = load_stored(&app).ok().flatten();

    let Some(mut stored) = stored else {
        *state.license.lock().unwrap_or_else(|e| e.into_inner()) = false;
        return Ok(none_status());
    };
    let license_key = match load_license_key()? {
        Some(value) => value,
        None => match stored.license_key.take() {
            Some(legacy) => {
                save_license_key(&legacy)?;
                let _ = save_stored(&app, &stored);
                legacy
            }
            None => {
                *state.license.lock().unwrap_or_else(|e| e.into_inner()) = false;
                return Ok(none_status());
            }
        },
    };

    // `license.json` n'est pas signé (voir son commentaire de module) : rien
    // n'empêche un `last_verified_at` fabriqué/dans le futur (édition
    // manuelle, horloge système avancée puis reculée). `elapsed` négatif
    // serait toujours `< RECHECK_INTERVAL_SECS`, ce qui désactiverait
    // silencieusement toute revérification en ligne pour toujours — on
    // force donc une revérification si le timestamp stocké n'est pas
    // strictement dans le passé, pas seulement s'il est "trop vieux".
    let elapsed = now() - stored.last_verified_at;
    if (0..RECHECK_INTERVAL_SECS).contains(&elapsed) {
        *state.license.lock().unwrap_or_else(|e| e.into_inner()) = true;
        return Ok(valid_status(stored.last_verified_at, false));
    }

    let status = match license::verify_online(&state.http_client, &license_key).await {
        Ok(LicenseCheckResult::Valid) => {
            let refreshed = StoredLicense { license_key: None, last_verified_at: now() };
            let _ = save_stored(&app, &refreshed);
            *state.license.lock().unwrap_or_else(|e| e.into_inner()) = true;
            valid_status(refreshed.last_verified_at, false)
        }
        Ok(result) => {
            *state.license.lock().unwrap_or_else(|e| e.into_inner()) = false;
            invalid_status(result.reason(), Some(stored.last_verified_at))
        }
        Err(_) => {
            // Serveur injoignable : on honore la dernière validation réussie,
            // mais seulement à l'intérieur de la fenêtre de grâce. Au-delà,
            // l'absence de confirmation devient elle-même le verdict — sinon
            // il suffit d'empêcher le serveur de répondre pour qu'une licence
            // résiliée ne le soit jamais (voir `OFFLINE_GRACE_SECS`).
            let offline_for = now() - stored.last_verified_at;
            if (0..OFFLINE_GRACE_SECS).contains(&offline_for) {
                *state.license.lock().unwrap_or_else(|e| e.into_inner()) = true;
                valid_status(stored.last_verified_at, true)
            } else {
                *state.license.lock().unwrap_or_else(|e| e.into_inner()) = false;
                invalid_status(
                    Some("Licence non revérifiée depuis plus de 30 jours — reconnecte-toi pour la confirmer."),
                    Some(stored.last_verified_at),
                )
            }
        }
    };
    Ok(status)
}

/// Vérifie la clé fournie en ligne (obligatoire — pas de période de grâce
/// possible pour une première activation, il n'y a rien en cache) et, si
/// valide, la persiste. Toute autre issue (clé refusée par LicenseGate, ou
/// serveur injoignable) est une vraie erreur propagée au frontend.
#[tauri::command]
pub async fn activate_license(
    app: AppHandle,
    state: State<'_, AppState>,
    key: String,
) -> AppResult<LicenseStatus> {
    let key = key.trim().to_string();
    if key.is_empty() {
        return Err(AppError::LicenseInvalid("clé vide".to_string()));
    }

    match license::verify_online(&state.http_client, &key).await? {
        LicenseCheckResult::Valid => {
            save_license_key(&key)?;
            let stored = StoredLicense { license_key: None, last_verified_at: now() };
            save_stored(&app, &stored)?;
            *state.license.lock().unwrap_or_else(|e| e.into_inner()) = true;
            Ok(valid_status(stored.last_verified_at, false))
        }
        result => {
            *state.license.lock().unwrap_or_else(|e| e.into_inner()) = false;
            Err(AppError::LicenseInvalid(result.reason().unwrap_or("licence invalide").to_string()))
        }
    }
}

#[tauri::command]
pub fn deactivate_license(app: AppHandle, state: State<'_, AppState>) -> AppResult<()> {
    let path = license_store_path(&app)?;
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    match license_entry()?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => {}
        Err(error) => return Err(error.into()),
    }
    *state.license.lock().unwrap_or_else(|e| e.into_inner()) = false;
    Ok(())
}
