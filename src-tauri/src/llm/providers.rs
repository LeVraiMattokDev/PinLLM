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
    Codex,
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
    /// Page où obtenir une clé/un compte — distincte de `docs_url` quand le
    /// fournisseur a une page de documentation générale différente de sa
    /// page d'inscription/gestion de clés. `None` si `docs_url` suffit.
    pub signup_url: Option<&'static str>,
    /// Description courte (français) d'un quota gratuit **permanent** —
    /// vérifiée sur la documentation officielle du fournisseur, pas sur des
    /// agrégateurs tiers (souvent obsolètes). `None` si le fournisseur n'a
    /// pas de palier gratuit confirmé (crédit d'essai à expiration exclu :
    /// voir README, section Fournisseurs, pour la méthodologie).
    pub free_tier_note: Option<&'static str>,
}

pub const OPENROUTER_OAUTH: OAuthPkceConfig = OAuthPkceConfig {
    authorize_url: "https://openrouter.ai/auth",
    token_url: "https://openrouter.ai/api/v1/auth/keys",
    callback_param: "callback_url",
    response_key_field: "key",
};

pub const PROVIDERS: &[ProviderDefinition] = &[
    ProviderDefinition {
        id: "codex",
        name: "Codex (abonnement local)",
        kind: ProviderKind::Codex,
        default_base_url: "local://codex-app-server",
        base_url_configurable: false,
        api_key_required: false,
        oauth: None,
        docs_url: "https://learn.chatgpt.com/docs/auth",
        signup_url: None,
        free_tier_note: Some("Utilise la session ChatGPT locale de Codex. Pris en charge dans Chat et Comparer ; Work reste géré par les fournisseurs API de PinLLM."),
    },
    ProviderDefinition {
        id: "openai",
        name: "OpenAI",
        kind: ProviderKind::OpenAiCompatible,
        default_base_url: "https://api.openai.com/v1",
        base_url_configurable: false,
        api_key_required: true,
        oauth: None,
        docs_url: "https://platform.openai.com/docs",
        signup_url: None,
        free_tier_note: None,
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
        signup_url: None,
        free_tier_note: None,
    },
    ProviderDefinition {
        id: "google",
        name: "Google Gemini",
        kind: ProviderKind::Gemini,
        default_base_url: "https://generativelanguage.googleapis.com",
        base_url_configurable: false,
        api_key_required: true,
        oauth: None,
        docs_url: "https://ai.google.dev/gemini-api/docs/pricing",
        signup_url: Some("https://aistudio.google.com/apikey"),
        free_tier_note: Some(
            "Quota gratuit permanent sans carte bancaire (Gemini Flash/Flash-Lite/Pro) — débit limité, non \
             publié précisément par Google ; le contenu envoyé peut être utilisé pour améliorer leurs produits \
             sur ce palier.",
        ),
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
        signup_url: Some("https://console.mistral.ai"),
        free_tier_note: Some(
            "Mode gratuit (« Experiment ») activé par défaut sans carte bancaire, sur tous les modèles — \
             limites de débit non publiées, consultables dans la console une fois connecté.",
        ),
    },
    ProviderDefinition {
        id: "groq",
        name: "Groq",
        kind: ProviderKind::OpenAiCompatible,
        default_base_url: "https://api.groq.com/openai/v1",
        base_url_configurable: false,
        api_key_required: true,
        oauth: None,
        docs_url: "https://console.groq.com/docs/rate-limits",
        signup_url: Some("https://console.groq.com/keys"),
        free_tier_note: Some(
            "Free Plan permanent sans carte bancaire (ex. gpt-oss-120b/20b : 30 req/min, 1000 req/jour, \
             200 000 tokens/jour) — inférence très rapide.",
        ),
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
        signup_url: None,
        free_tier_note: None,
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
        signup_url: None,
        free_tier_note: None,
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
        signup_url: Some("https://openrouter.ai/keys"),
        free_tier_note: Some(
            "Modèles au suffixe « :free » utilisables gratuitement sans carte bancaire — 20 req/min, \
             50 req/jour (1000/jour à vie après un premier achat de 10 $ de crédits).",
        ),
    },
    ProviderDefinition {
        id: "tokrouter",
        name: "TokRouter",
        kind: ProviderKind::OpenAiCompatible,
        default_base_url: "https://tokrouter.mattok.ch/api/v1",
        base_url_configurable: false,
        api_key_required: true,
        oauth: None,
        docs_url: "https://tokrouter.mattok.ch/docs/connecter-api",
        signup_url: Some("https://tokrouter.mattok.ch"),
        free_tier_note: None,
    },
    ProviderDefinition {
        id: "cohere",
        name: "Cohere",
        kind: ProviderKind::OpenAiCompatible,
        default_base_url: "https://api.cohere.ai/compatibility/v1",
        base_url_configurable: false,
        api_key_required: true,
        oauth: None,
        docs_url: "https://docs.cohere.com/docs/compatibility-api",
        signup_url: Some("https://dashboard.cohere.com/welcome/register"),
        free_tier_note: Some(
            "Clé « Trial » gratuite créée à l'inscription, sans carte bancaire, utilisable indéfiniment — \
             20 req/min sur les modèles Command, plafond global de 1000 appels/mois (usage non commercial).",
        ),
    },
    ProviderDefinition {
        id: "nvidia",
        name: "NVIDIA NIM",
        kind: ProviderKind::OpenAiCompatible,
        default_base_url: "https://integrate.api.nvidia.com/v1",
        base_url_configurable: false,
        api_key_required: true,
        oauth: None,
        docs_url: "https://docs.api.nvidia.com/nim/reference/llm-apis",
        signup_url: Some("https://build.nvidia.com/"),
        free_tier_note: Some(
            "Compte NVIDIA Developer Program gratuit (email seulement, pas de carte bancaire) donnant accès à \
             100+ modèles hébergés (Llama, Mistral, Nemotron…) — débit limité à ~40 req/min, sans garantie de SLA.",
        ),
    },
    ProviderDefinition {
        id: "sambanova",
        name: "SambaNova Cloud",
        kind: ProviderKind::OpenAiCompatible,
        default_base_url: "https://api.sambanova.ai/v1",
        base_url_configurable: false,
        api_key_required: true,
        oauth: None,
        docs_url: "https://docs.sambanova.ai/docs/en/features/openai-compatibility",
        signup_url: Some("https://cloud.sambanova.ai/apis"),
        free_tier_note: Some(
            "Palier gratuit permanent tant qu'aucun moyen de paiement n'est lié au compte — 20 req/min, \
             20 req/jour, 200 000 tokens/jour par modèle (DeepSeek-V3.1, Llama-3.3-70B, gpt-oss-120b). \
             ⚠️ La documentation officielle est ambiguë sur l'exigence d'une carte : à vérifier à l'inscription.",
        ),
    },
    ProviderDefinition {
        id: "huggingface",
        name: "Hugging Face",
        kind: ProviderKind::OpenAiCompatible,
        default_base_url: "https://router.huggingface.co/v1",
        base_url_configurable: false,
        api_key_required: true,
        oauth: None,
        docs_url: "https://huggingface.co/docs/inference-providers/index",
        signup_url: Some(
            "https://huggingface.co/settings/tokens/new?ownUserPermissions=inference.serverless.write&tokenType=fineGrained",
        ),
        free_tier_note: Some(
            "0,10 $ de crédits « Inference Providers » offerts chaque mois (renouvelés), sans carte bancaire, \
             valables chez ~15 fournisseurs partenaires (Groq, Together, Cerebras, DeepInfra…) — quota minime \
             mais réel et permanent.",
        ),
    },
    ProviderDefinition {
        id: "ollama",
        name: "Ollama (local)",
        kind: ProviderKind::OpenAiCompatible,
        default_base_url: "http://localhost:11434/v1",
        base_url_configurable: true,
        api_key_required: false,
        oauth: None,
        docs_url: "https://docs.ollama.com/api/openai-compatibility",
        signup_url: None,
        free_tier_note: None,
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
        signup_url: None,
        free_tier_note: None,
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
