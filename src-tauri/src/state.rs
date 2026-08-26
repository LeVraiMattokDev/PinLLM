use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

/// État partagé de l'application, injecté dans chaque commande via `State<AppState>`.
pub struct AppState {
    /// Racine canonique du dossier de travail actuellement sélectionné.
    /// `None` tant que l'utilisateur n'a rien choisi : aucune commande fs/shell
    /// ne peut s'exécuter dans cet état (voir `commands::require_workspace`).
    pub workspace_root: Mutex<Option<PathBuf>>,
    /// Client HTTP unique, réutilisé pour tous les appels aux providers LLM
    /// et à l'API de vérification LicenseGate.
    pub http_client: reqwest::Client,
    /// Compteur pour générer des ids d'entrées d'historique uniques.
    pub id_counter: AtomicU64,
    /// Licence active en cache — vrai si `commands::license_cmds` a
    /// confirmé une licence valide (en ligne, ou dans sa période de grâce
    /// hors-ligne) lors du dernier appel à `get_license_status`/
    /// `activate_license` (voir `commands::require_license`).
    pub license: Mutex<bool>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            workspace_root: Mutex::new(None),
            http_client: reqwest::Client::builder().build().expect("impossible de construire le client HTTP"),
            id_counter: AtomicU64::new(0),
            license: Mutex::new(false),
        }
    }

    pub fn next_id(&self) -> u64 {
        self.id_counter.fetch_add(1, Ordering::Relaxed)
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
