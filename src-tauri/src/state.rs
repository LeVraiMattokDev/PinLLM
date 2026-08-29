use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tokio_util::sync::CancellationToken;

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
    /// Sérialise les accès lire-modifier-écrire à `usage.json` (voir
    /// `usage.rs`) : `record_model_usage` (appelé depuis `chat_completion`,
    /// async) et `record_action` (tir-et-oublie côté frontend) peuvent
    /// s'exécuter en parallèle et se marchaient dessus — mises à jour
    /// perdues dans le meilleur cas, fichier déchiré entre deux écritures
    /// concurrentes dans le pire. Ne protège aucune donnée en mémoire (le
    /// journal est relu à chaque fois depuis le disque), juste l'exclusion
    /// mutuelle de la séquence lire-modifier-écrire elle-même.
    pub usage_lock: Mutex<()>,
    pub chat_cancellations: Mutex<HashMap<String, CancellationToken>>,
    pub task_lock: Mutex<()>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            workspace_root: Mutex::new(None),
            // `reqwest::Client` sans configuration explicite n'a AUCUN timeout
            // par défaut — un fournisseur qui accepte la connexion et ne
            // répond jamais bloquait l'appli indéfiniment (aucun bouton
            // d'arrêt n'existant côté frontend, voir agentLoop.ts). Généreux
            // mais fini : un tour agentique avec un modèle qui "réfléchit"
            // longtemps doit rester possible.
            http_client: reqwest::Client::builder()
                .timeout(Duration::from_secs(180))
                .connect_timeout(Duration::from_secs(15))
                // Les endpoints provider ne doivent pas pouvoir rediriger
                // silencieusement une requete authentifiee vers un autre
                // hote. Une redirection est traitee comme une erreur.
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .expect("impossible de construire le client HTTP"),
            id_counter: AtomicU64::new(0),
            license: Mutex::new(false),
            usage_lock: Mutex::new(()),
            chat_cancellations: Mutex::new(HashMap::new()),
            task_lock: Mutex::new(()),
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
