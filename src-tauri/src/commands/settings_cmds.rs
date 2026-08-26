use tauri::AppHandle;

use crate::error::AppResult;
use crate::settings::{self, AppSettings};

#[tauri::command]
pub fn get_settings(app: AppHandle) -> AppResult<AppSettings> {
    settings::load(&app)
}

/// Remplacement intégral (pas de fusion partielle) — le frontend envoie
/// toujours l'objet complet, même logique que `set_provider_base_url`.
#[tauri::command]
pub fn save_settings(app: AppHandle, settings: AppSettings) -> AppResult<()> {
    // `settings` (le module importé) et `settings` (le paramètre) vivent
    // dans des espaces de noms distincts (type/module vs valeur) — pas
    // d'ambiguïté réelle malgré le nom identique.
    self::settings::save(&app, &settings)
}
