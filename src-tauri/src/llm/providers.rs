//! Registre statique des fournisseurs LLM supportés — source unique de vérité,
//! consommée à la fois par le dispatch des appels (llm/mod.rs) et par la
//! commande `list_providers` qui alimente l'écran de configuration côté
//! frontend. Ajouter un fournisseur compatible OpenAI se résume à une entrée
//! ici ; seuls Anthropic et Gemini ont un client dédié (formats différents).

use crate::error::AppResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ProviderKind {
    OpenAiCompatible,
    Anthropic,
    Gemini,
    /// "Claude Code (claude -p)" — pas un appel HTTP mais l'invocation locale
    /// du binaire `claude` (voir `llm::claude_cli`). Réutilise volontairement
    /// `default_base_url`/`base_url_configurable` pour représenter le nom ou
    /// chemin de l'exécutable plutôt qu'une URL — la résolution de surcharge
    /// utilisateur (`provider_overrides`) marche alors sans code dédié.
    ClaudeCli,
}

/// Paramètres du flux OAuth PKCE d'un fournisseur qui délivre une clé API en
/// échange d'une autorisation navigateur (voir `crate::oauth`). Aucun des
/// fournisseurs de ce registre ne propose de refresh token pour ce flux :
/// le résultat est stocké tel quel comme une clé API classique.
#[derive(Debug, Clone, Copy)]
pub struct OAuthPkceConfig {
    pub authorize_url: &'static str,
    pub token_url: &'static str,
    /// Nom du champ contenant l'URL de callback dans la requête d'autorisation.
    pub callback_param: &'static str,
    /// Nom du champ contenant la clé API dans la réponse JSON de l'échange.
    pub response_key_field: &'static str,
}

pub struct ProviderDefinition {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: ProviderKind,
    pub default_base_url: &'static str,
    /// Ollama (port local) et le fournisseur "personnalisé" ont une URL de
    /// base modifiable par l'utilisateur ; les autres sont fixes et codées
    /// en dur pour garantir qu'une clé ne part jamais ailleurs qu'à
    /// l'endpoint officiel (voir README, section sécurité).
    pub base_url_configurable: bool,
    /// Ollama et le fournisseur personnalisé n'exigent pas de clé — mais
    /// peuvent quand même en accepter une si l'utilisateur en fournit une
    /// (proxy auto-hébergé avec auth, ex. LiteLLM derrière un token).
    pub api_key_required: bool,
    pub oauth: Option<OAuthPkceConfig>,
    pub docs_url: &'static str,
}

pub const OPENROUTER_OAUTH: OAuthPkceConfig = OAuthPkceConfig {
    authorize_url: "https://openrouter.ai/auth",
    token_url: "https://openrouter.ai/api/v1/auth/keys",
    callback_param: "callback_url",
    response_key_field: "key",
};

pub const PROVIDERS: &[ProviderDefinition] = &[
    ProviderDefinition {
        id: "openai",
        name: "OpenAI",
        kind: ProviderKind::OpenAiCompatible,
        default_base_url: "https://api.openai.com/v1",
        base_url_configurable: false,
        api_key_required: true,
        oauth: None,
        docs_url: "https://platform.openai.com/docs",
    },
    ProviderDefinition {
        id: "anthropic",
        name: "Anthropic",
        kind: ProviderKind::Anthropic,
        default_base_url: "https://api.anthropic.com",
        base_url_configurable: false,
        api_key_required: true,
        oauth: None,
        docs_url: "https://platform.claude.com/docs",
    },
    ProviderDefinition {
        id: "google",
        name: "Google Gemini",
        kind: ProviderKind::Gemini,
        default_base_url: "https://generativelanguage.googleapis.com",
        base_url_configurable: false,
        api_key_required: true,
        oauth: None,
        docs_url: "https://ai.google.dev/docs",
    },
    ProviderDefinition {
        id: "mistral",
        name: "Mistral",
        kind: ProviderKind::OpenAiCompatible,
        default_base_url: "https://api.mistral.ai/v1",
        base_url_configurable: false,
        api_key_required: true,
        oauth: None,
        docs_url: "https://docs.mistral.ai",
    },
    ProviderDefinition {
        id: "groq",
        name: "Groq",
        kind: ProviderKind::OpenAiCompatible,
        default_base_url: "https://api.groq.com/openai/v1",
        base_url_configurable: false,
        api_key_required: true,
        oauth: None,
        docs_url: "https://console.groq.com/docs",
    },
    ProviderDefinition {
        id: "deepseek",
        name: "DeepSeek",
        kind: ProviderKind::OpenAiCompatible,
        default_base_url: "https://api.deepseek.com/v1",
        base_url_configurable: false,
        api_key_required: true,
        oauth: None,
        docs_url: "https://api-docs.deepseek.com",
    },
    ProviderDefinition {
        id: "xai",
        name: "xAI (Grok)",
        kind: ProviderKind::OpenAiCompatible,
        default_base_url: "https://api.x.ai/v1",
        base_url_configurable: false,
        api_key_required: true,
        oauth: None,
        docs_url: "https://docs.x.ai",
    },
    ProviderDefinition {
        id: "openrouter",
        name: "OpenRouter",
        kind: ProviderKind::OpenAiCompatible,
        default_base_url: "https://openrouter.ai/api/v1",
        base_url_configurable: false,
        api_key_required: true,
        oauth: Some(OPENROUTER_OAUTH),
        docs_url: "https://openrouter.ai/docs",
    },
    ProviderDefinition {
        id: "ollama",
        name: "Ollama (local)",
        kind: ProviderKind::OpenAiCompatible,
        default_base_url: "http://localhost:11434/v1",
        base_url_configurable: true,
        api_key_required: false,
        oauth: None,
        docs_url: "https://github.com/ollama/ollama/blob/main/docs/openai.md",
    },
    ProviderDefinition {
        id: "custom",
        name: "Personnalisé (compatible OpenAI)",
        kind: ProviderKind::OpenAiCompatible,
        default_base_url: "",
        base_url_configurable: true,
        api_key_required: false,
        oauth: None,
        docs_url: "",
    },
    ProviderDefinition {
        id: "claude-code",
        name: "Claude Code (claude -p)",
        kind: ProviderKind::ClaudeCli,
        // Nom/chemin de l'exécutable, pas une URL — résolu via le PATH par
        // défaut. Modifiable si l'utilisateur a installé la CLI ailleurs.
        default_base_url: "claude",
        base_url_configurable: true,
        // Authentification déjà gérée par la CLI elle-même (`claude login`
        // ou ANTHROPIC_API_KEY) — jamais par le trousseau OS de PinLLM.
        api_key_required: false,
        oauth: None,
        docs_url: "https://docs.claude.com/en/docs/claude-code",
    },
];

pub fn find(id: &str) -> AppResult<&'static ProviderDefinition> {
    PROVIDERS
        .iter()
        .find(|p| p.id == id)
        .ok_or_else(|| crate::error::AppError::UnknownProvider(id.to_string()))
}

pub fn ids() -> impl Iterator<Item = &'static str> {
    PROVIDERS.iter().map(|p| p.id)
}
