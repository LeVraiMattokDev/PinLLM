//! Table de prix approximative (USD / million de tokens), utilisée uniquement
//! pour l'estimation de coût affichée dans les statistiques. **Ce n'est pas
//! une source de vérité** : les fournisseurs changent leurs prix sans
//! préavis, et ce fichier peut prendre du retard — vérifiée une fois lors de
//! l'implémentation (août 2026) auprès des pages tarifaires officielles.
//! Un modèle absent de cette table affiche un coût inconnu plutôt qu'un
//! chiffre inventé (voir `estimate_cost`).

pub struct ModelPrice {
    pub provider: &'static str,
    /// Préfixe du nom de modèle. Les entrées sont vérifiées dans l'ordre :
    /// mettre les préfixes les plus spécifiques avant les plus génériques.
    pub match_prefix: &'static str,
    pub input_per_1m: f64,
    pub output_per_1m: f64,
}

pub const PRICES: &[ModelPrice] = &[
    // Anthropic
    ModelPrice { provider: "anthropic", match_prefix: "claude-opus", input_per_1m: 5.0, output_per_1m: 25.0 },
    ModelPrice {
        provider: "anthropic",
        match_prefix: "claude-sonnet",
        input_per_1m: 2.0,
        output_per_1m: 10.0,
    },
    ModelPrice { provider: "anthropic", match_prefix: "claude-haiku", input_per_1m: 1.0, output_per_1m: 5.0 },
    ModelPrice {
        provider: "anthropic",
        match_prefix: "claude-fable",
        input_per_1m: 10.0,
        output_per_1m: 50.0,
    },
    // OpenAI
    ModelPrice { provider: "openai", match_prefix: "gpt-5.6-sol", input_per_1m: 5.0, output_per_1m: 30.0 },
    ModelPrice { provider: "openai", match_prefix: "gpt-5.6-terra", input_per_1m: 2.0, output_per_1m: 12.0 },
    ModelPrice { provider: "openai", match_prefix: "gpt-5.6-luna", input_per_1m: 0.20, output_per_1m: 1.20 },
    ModelPrice { provider: "openai", match_prefix: "gpt-5", input_per_1m: 1.25, output_per_1m: 10.0 },
    // Google Gemini
    ModelPrice {
        provider: "google",
        match_prefix: "gemini-2.5-flash-lite",
        input_per_1m: 0.10,
        output_per_1m: 0.40,
    },
    ModelPrice {
        provider: "google",
        match_prefix: "gemini-2.5-flash",
        input_per_1m: 0.15,
        output_per_1m: 1.25,
    },
    ModelPrice {
        provider: "google",
        match_prefix: "gemini-2.5-pro",
        input_per_1m: 1.25,
        output_per_1m: 10.0,
    },
    // Mistral
    ModelPrice { provider: "mistral", match_prefix: "mistral-large", input_per_1m: 2.0, output_per_1m: 6.0 },
    ModelPrice {
        provider: "mistral",
        match_prefix: "mistral-small",
        input_per_1m: 0.10,
        output_per_1m: 0.30,
    },
    ModelPrice { provider: "mistral", match_prefix: "codestral", input_per_1m: 0.30, output_per_1m: 0.90 },
    // DeepSeek
    ModelPrice {
        provider: "deepseek",
        match_prefix: "deepseek-v4-pro",
        input_per_1m: 0.435,
        output_per_1m: 0.87,
    },
    ModelPrice {
        provider: "deepseek",
        match_prefix: "deepseek-v4-flash",
        input_per_1m: 0.14,
        output_per_1m: 0.28,
    },
    // xAI
    ModelPrice { provider: "xai", match_prefix: "grok-4.6", input_per_1m: 2.0, output_per_1m: 6.0 },
    ModelPrice { provider: "xai", match_prefix: "grok-4.3", input_per_1m: 1.25, output_per_1m: 2.5 },
    ModelPrice { provider: "xai", match_prefix: "grok", input_per_1m: 1.0, output_per_1m: 2.0 },
    // Groq (modèles hébergés tiers, prix très variable — un seul repère connu)
    ModelPrice { provider: "groq", match_prefix: "llama-3.3-70b", input_per_1m: 0.59, output_per_1m: 0.79 },
    // OpenRouter (reroute vers des modèles tiers à prix variable), Ollama et le
    // fournisseur personnalisé (généralement auto-hébergés, sans coût par
    // token) : volontairement absents de cette table, coût affiché "inconnu".
];

/// `None` si le modèle n'est pas répertorié — on ne devine jamais un prix.
pub fn estimate_cost_usd(provider: &str, model: &str, input_tokens: u64, output_tokens: u64) -> Option<f64> {
    let price = PRICES.iter().find(|p| p.provider == provider && model.starts_with(p.match_prefix))?;
    let cost = (input_tokens as f64 / 1_000_000.0) * price.input_per_1m
        + (output_tokens as f64 / 1_000_000.0) * price.output_per_1m;
    Some(cost)
}
