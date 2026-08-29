use serde::Serialize;

/// Single error type for every Tauri command. Serialized to the frontend as
/// `{ "kind": "...", "message": "..." }` so the UI can branch on `kind`
/// (e.g. show a specific hint for `NoWorkspace`) without parsing strings.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("aucun dossier de travail sélectionné")]
    NoWorkspace,

    #[error("chemin en dehors du dossier de travail : {0}")]
    PathEscapesWorkspace(String),

    #[error("chemin invalide : {0}")]
    InvalidPath(String),

    /// Erreur de validation d'entrée utilisateur générique — distincte
    /// d'`InvalidPath`, qui ne devrait servir qu'à de vraies erreurs de
    /// chemin de fichier (le `kind` sérialisé existe justement pour que le
    /// frontend puisse brancher dessus sans parser le message).
    #[error("{0}")]
    Validation(String),

    #[error("erreur d'entrée/sortie : {0}")]
    Io(#[from] std::io::Error),

    #[error("aucune clé API configurée pour le fournisseur '{0}'")]
    MissingApiKey(String),

    #[error("erreur de stockage sécurisé des identifiants : {0}")]
    Keyring(#[from] keyring::Error),

    #[error("fournisseur LLM inconnu : {0}")]
    UnknownProvider(String),

    /// Pas seulement les fournisseurs LLM : LicenseGate et le flux OAuth
    /// passent aussi par ce variant (via `?`/`#[from]`) — message
    /// volontairement générique plutôt que de mentionner "fournisseur LLM"
    /// pour une erreur de licence ou d'OAuth.
    #[error("erreur réseau : {0}")]
    Network(#[from] reqwest::Error),

    #[error("réponse invalide : {0}")]
    ProviderResponse(String),

    #[error("erreur de sérialisation : {0}")]
    Serde(#[from] serde_json::Error),

    #[error("entrée d'historique introuvable : {0}")]
    HistoryEntryNotFound(String),

    #[error("action déjà annulée")]
    AlreadyUndone,

    #[error("aucune licence active")]
    NoLicense,

    #[error("licence invalide : {0}")]
    LicenseInvalid(String),

    #[error("requete annulee par l'utilisateur")]
    Cancelled,
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let kind = match self {
            AppError::NoWorkspace => "NoWorkspace",
            AppError::PathEscapesWorkspace(_) => "PathEscapesWorkspace",
            AppError::InvalidPath(_) => "InvalidPath",
            AppError::Validation(_) => "Validation",
            AppError::Io(_) => "Io",
            AppError::MissingApiKey(_) => "MissingApiKey",
            AppError::Keyring(_) => "Keyring",
            AppError::UnknownProvider(_) => "UnknownProvider",
            AppError::Network(_) => "Network",
            AppError::ProviderResponse(_) => "ProviderResponse",
            AppError::Serde(_) => "Serde",
            AppError::HistoryEntryNotFound(_) => "HistoryEntryNotFound",
            AppError::AlreadyUndone => "AlreadyUndone",
            AppError::NoLicense => "NoLicense",
            AppError::LicenseInvalid(_) => "LicenseInvalid",
            AppError::Cancelled => "Cancelled",
        };
        let mut state = serializer.serialize_struct("AppError", 2)?;
        state.serialize_field("kind", kind)?;
        state.serialize_field("message", &self.to_string())?;
        state.end()
    }
}

pub type AppResult<T> = Result<T, AppError>;
