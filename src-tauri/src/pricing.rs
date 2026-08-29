//! Table de prix approximative (USD / million de tokens), utilisée uniquement
//! pour l'estimation de coût affichée dans les statistiques. **Ce n'est pas
//! une source de vérité** : les fournisseurs changent leurs prix sans
//! préavis, et ce fichier peut prendre du retard — vérifiée une première
//! fois lors de l'implémentation (août 2026), puis revérifiée en profondeur
//! le 2026-08-27 auprès des pages tarifaires officielles de chaque
//! fournisseur (jamais un agrégateur tiers — plusieurs se sont révélés faux
//! pendant cette revue, voir DeepSeek ci-dessous).
//! Un modèle absent de cette table affiche un coût inconnu plutôt qu'un
//! chiffre inventé (voir `estimate_cost`).

pub struct ModelPrice {
    pub provider: &'static str,
    /// Préfixe du nom de modèle. Les entrées sont vérifiées dans l'ordre :
    /// mettre les préfixes les plus spécifiques avant les plus génériques
    /// (ex. "gpt-5.6-sol" avant "gpt-5", "gemini-2.5-flash-lite" avant
    /// "gemini-2.5-flash") — sinon un préfixe générique capture aussi les
    /// variantes plus spécifiques qui le suivraient dans la liste.
    pub match_prefix: &'static str,
    pub input_per_1m: f64,
    pub output_per_1m: f64,
}

pub const PRICES: &[ModelPrice] = &[
    // --- OpenAI --- vérifié via developers.openai.com/api/docs/pricing.
    // "gpt-5" est un préfixe de TOUTES les variantes 5.x : chaque génération
    // (5.1/5.2/5.4/5.5/5.6) et chaque sous-palier (pro/mini/nano) doit être
    // listé avant le fallback générique "gpt-5" en toute fin de groupe.
    ModelPrice { provider: "openai", match_prefix: "gpt-5.6-sol", input_per_1m: 4.0, output_per_1m: 20.0 },
    ModelPrice { provider: "openai", match_prefix: "gpt-5.6-terra", input_per_1m: 2.0, output_per_1m: 12.0 },
    ModelPrice { provider: "openai", match_prefix: "gpt-5.6-luna", input_per_1m: 0.20, output_per_1m: 1.20 },
    ModelPrice { provider: "openai", match_prefix: "gpt-5.5-pro", input_per_1m: 30.0, output_per_1m: 180.0 },
    ModelPrice { provider: "openai", match_prefix: "gpt-5.5", input_per_1m: 5.0, output_per_1m: 30.0 },
    ModelPrice { provider: "openai", match_prefix: "gpt-5.4-pro", input_per_1m: 30.0, output_per_1m: 180.0 },
    ModelPrice { provider: "openai", match_prefix: "gpt-5.4-mini", input_per_1m: 0.75, output_per_1m: 4.5 },
    ModelPrice { provider: "openai", match_prefix: "gpt-5.4-nano", input_per_1m: 0.20, output_per_1m: 1.25 },
    ModelPrice { provider: "openai", match_prefix: "gpt-5.4", input_per_1m: 2.5, output_per_1m: 15.0 },
    ModelPrice { provider: "openai", match_prefix: "gpt-5.2-pro", input_per_1m: 21.0, output_per_1m: 168.0 },
    ModelPrice { provider: "openai", match_prefix: "gpt-5.2", input_per_1m: 1.75, output_per_1m: 14.0 },
    ModelPrice { provider: "openai", match_prefix: "gpt-5.1", input_per_1m: 1.25, output_per_1m: 10.0 },
    ModelPrice { provider: "openai", match_prefix: "gpt-5-pro", input_per_1m: 15.0, output_per_1m: 120.0 },
    ModelPrice { provider: "openai", match_prefix: "gpt-5-mini", input_per_1m: 0.25, output_per_1m: 2.0 },
    ModelPrice { provider: "openai", match_prefix: "gpt-5-nano", input_per_1m: 0.05, output_per_1m: 0.4 },
    ModelPrice { provider: "openai", match_prefix: "gpt-5", input_per_1m: 1.25, output_per_1m: 10.0 },
    ModelPrice { provider: "openai", match_prefix: "gpt-4.1-mini", input_per_1m: 0.4, output_per_1m: 1.6 },
    ModelPrice { provider: "openai", match_prefix: "gpt-4.1-nano", input_per_1m: 0.1, output_per_1m: 0.4 },
    ModelPrice { provider: "openai", match_prefix: "gpt-4.1", input_per_1m: 2.0, output_per_1m: 8.0 },
    ModelPrice {
        provider: "openai",
        match_prefix: "gpt-4o-2024-05-13",
        input_per_1m: 5.0,
        output_per_1m: 15.0,
    },
    ModelPrice { provider: "openai", match_prefix: "gpt-4o-mini", input_per_1m: 0.15, output_per_1m: 0.6 },
    ModelPrice { provider: "openai", match_prefix: "gpt-4o", input_per_1m: 2.5, output_per_1m: 10.0 },
    ModelPrice { provider: "openai", match_prefix: "o1-pro", input_per_1m: 150.0, output_per_1m: 600.0 },
    ModelPrice { provider: "openai", match_prefix: "o1", input_per_1m: 15.0, output_per_1m: 60.0 },
    ModelPrice { provider: "openai", match_prefix: "o3-pro", input_per_1m: 20.0, output_per_1m: 80.0 },
    ModelPrice { provider: "openai", match_prefix: "o3-mini", input_per_1m: 1.1, output_per_1m: 4.4 },
    ModelPrice { provider: "openai", match_prefix: "o3", input_per_1m: 2.0, output_per_1m: 8.0 },
    ModelPrice { provider: "openai", match_prefix: "o4-mini", input_per_1m: 1.1, output_per_1m: 4.4 },
    ModelPrice {
        provider: "openai",
        match_prefix: "gpt-4-turbo-2024-04-09",
        input_per_1m: 10.0,
        output_per_1m: 30.0,
    },
    ModelPrice { provider: "openai", match_prefix: "gpt-4-0613", input_per_1m: 30.0, output_per_1m: 60.0 },
    ModelPrice {
        provider: "openai",
        match_prefix: "gpt-3.5-turbo-1106",
        input_per_1m: 1.0,
        output_per_1m: 2.0,
    },
    ModelPrice {
        provider: "openai",
        match_prefix: "gpt-3.5-turbo-0125",
        input_per_1m: 0.5,
        output_per_1m: 1.5,
    },
    ModelPrice { provider: "openai", match_prefix: "gpt-3.5-turbo", input_per_1m: 0.5, output_per_1m: 1.5 },
    // --- Anthropic --- vérifié via platform.claude.com/docs (tarif standard,
    // sans cache, hors batch). Opus 4.5–4.8 sont toujours vendus au même
    // prix qu'Opus 5 ; Sonnet 4.5/4.6, en revanche, restent vendus plus cher
    // ($3/$15) que Sonnet 5 ($2/$10) — ne pas les regrouper sous un préfixe
    // générique "claude-sonnet".
    ModelPrice {
        provider: "anthropic",
        match_prefix: "claude-opus-5",
        input_per_1m: 5.0,
        output_per_1m: 25.0,
    },
    ModelPrice {
        provider: "anthropic",
        match_prefix: "claude-opus-4-8",
        input_per_1m: 5.0,
        output_per_1m: 25.0,
    },
    ModelPrice {
        provider: "anthropic",
        match_prefix: "claude-opus-4-7",
        input_per_1m: 5.0,
        output_per_1m: 25.0,
    },
    ModelPrice {
        provider: "anthropic",
        match_prefix: "claude-opus-4-6",
        input_per_1m: 5.0,
        output_per_1m: 25.0,
    },
    ModelPrice {
        provider: "anthropic",
        match_prefix: "claude-opus-4-5",
        input_per_1m: 5.0,
        output_per_1m: 25.0,
    },
    ModelPrice {
        provider: "anthropic",
        match_prefix: "claude-sonnet-5",
        input_per_1m: 2.0,
        output_per_1m: 10.0,
    },
    ModelPrice {
        provider: "anthropic",
        match_prefix: "claude-sonnet-4-6",
        input_per_1m: 3.0,
        output_per_1m: 15.0,
    },
    ModelPrice {
        provider: "anthropic",
        match_prefix: "claude-sonnet-4-5",
        input_per_1m: 3.0,
        output_per_1m: 15.0,
    },
    ModelPrice {
        provider: "anthropic",
        match_prefix: "claude-haiku-4-5",
        input_per_1m: 1.0,
        output_per_1m: 5.0,
    },
    ModelPrice {
        provider: "anthropic",
        match_prefix: "claude-fable-5",
        input_per_1m: 10.0,
        output_per_1m: 50.0,
    },
    ModelPrice {
        provider: "anthropic",
        match_prefix: "claude-mythos-5",
        input_per_1m: 10.0,
        output_per_1m: 50.0,
    },
    // --- Google Gemini --- vérifié via ai.google.dev/gemini-api/docs/pricing
    // (palier <=200k tokens de contexte). Chaque "-flash-lite" doit être
    // vérifié avant son équivalent "-flash" sans suffixe. Google vend
    // aujourd'hui 4 générations Flash 3.x en parallèle (3.1/3.5/3.6/3.7),
    // ce ne sont pas des alias les unes des autres.
    ModelPrice {
        provider: "google",
        match_prefix: "gemini-3.5-flash-lite",
        input_per_1m: 0.30,
        output_per_1m: 2.50,
    },
    ModelPrice {
        provider: "google",
        match_prefix: "gemini-3.5-flash",
        input_per_1m: 1.50,
        output_per_1m: 9.00,
    },
    ModelPrice {
        provider: "google",
        match_prefix: "gemini-3.1-flash-lite",
        input_per_1m: 0.25,
        output_per_1m: 1.50,
    },
    // Prix promotionnel jusqu'au 2026-12-31 (passe à $1.50/$7.50 le 2027-01-01).
    ModelPrice {
        provider: "google",
        match_prefix: "gemini-3.7-flash",
        input_per_1m: 0.75,
        output_per_1m: 3.75,
    },
    ModelPrice {
        provider: "google",
        match_prefix: "gemini-3.6-flash",
        input_per_1m: 0.75,
        output_per_1m: 3.75,
    },
    ModelPrice {
        provider: "google",
        match_prefix: "gemini-3-flash-preview",
        input_per_1m: 0.50,
        output_per_1m: 3.00,
    },
    ModelPrice {
        provider: "google",
        match_prefix: "gemini-3.1-pro-preview",
        input_per_1m: 2.00,
        output_per_1m: 12.00,
    },
    // Alias hot-swap officiel (Google le repointe silencieusement vers son
    // dernier modèle Flash) — prix aligné sur la cible actuelle (3.7 Flash),
    // à revérifier périodiquement puisqu'il peut changer sans que l'id change.
    ModelPrice {
        provider: "google",
        match_prefix: "gemini-flash-latest",
        input_per_1m: 0.75,
        output_per_1m: 3.75,
    },
    ModelPrice {
        provider: "google",
        match_prefix: "gemini-2.5-flash-lite",
        input_per_1m: 0.10,
        output_per_1m: 0.40,
    },
    ModelPrice {
        provider: "google",
        match_prefix: "gemini-2.5-flash",
        input_per_1m: 0.30,
        output_per_1m: 2.50,
    },
    ModelPrice {
        provider: "google",
        match_prefix: "gemini-2.5-pro",
        input_per_1m: 1.25,
        output_per_1m: 10.0,
    },
    // --- Mistral --- vérifié via mistral.ai/pricing (palier standard, hors
    // batch). Magistral/Pixtral/Devstral sont dépréciés (repliés dans
    // Medium 3.5 / Small 4) : pas d'entrée dédiée, volontairement.
    ModelPrice {
        provider: "mistral",
        match_prefix: "codestral-embed",
        input_per_1m: 0.15,
        output_per_1m: 0.0,
    },
    ModelPrice { provider: "mistral", match_prefix: "codestral", input_per_1m: 0.3, output_per_1m: 0.9 },
    ModelPrice { provider: "mistral", match_prefix: "mistral-large", input_per_1m: 0.5, output_per_1m: 1.5 },
    ModelPrice { provider: "mistral", match_prefix: "mistral-medium", input_per_1m: 1.5, output_per_1m: 7.5 },
    ModelPrice { provider: "mistral", match_prefix: "mistral-small", input_per_1m: 0.15, output_per_1m: 0.6 },
    ModelPrice { provider: "mistral", match_prefix: "mistral-embed", input_per_1m: 0.1, output_per_1m: 0.0 },
    ModelPrice { provider: "mistral", match_prefix: "ministral-3b", input_per_1m: 0.1, output_per_1m: 0.1 },
    ModelPrice { provider: "mistral", match_prefix: "ministral-8b", input_per_1m: 0.15, output_per_1m: 0.15 },
    ModelPrice { provider: "mistral", match_prefix: "ministral-14b", input_per_1m: 0.2, output_per_1m: 0.2 },
    ModelPrice { provider: "mistral", match_prefix: "voxtral-small", input_per_1m: 0.1, output_per_1m: 0.4 },
    // Z.ai GLM, revendu/hébergé directement sur l'API et la page de prix Mistral.
    ModelPrice { provider: "mistral", match_prefix: "zai-glm", input_per_1m: 1.4, output_per_1m: 4.4 },
    // --- DeepSeek --- vérifié via api-docs.deepseek.com/quick_start/pricing
    // (tarif heures creuses, ~90% de la semaine — heures pleines = 2x). Les
    // anciens ids "deepseek-chat"/"deepseek-reasoner" ont été retirés le
    // 2026-07-24 ; l'API renvoie désormais deepseek-v4-flash/-pro. Plusieurs
    // agrégateurs tiers republient encore les anciens chiffres $0.435/$0.14 —
    // faux, ne pas s'y fier (confirmé faux contre la doc officielle).
    ModelPrice {
        provider: "deepseek",
        match_prefix: "deepseek-v4-flash-vision-exp",
        input_per_1m: 0.22,
        output_per_1m: 0.66,
    },
    ModelPrice {
        provider: "deepseek",
        match_prefix: "deepseek-v4-flash",
        input_per_1m: 0.22,
        output_per_1m: 0.66,
    },
    ModelPrice {
        provider: "deepseek",
        match_prefix: "deepseek-v4-pro",
        input_per_1m: 0.66,
        output_per_1m: 1.98,
    },
    // --- xAI --- vérifié via docs.x.ai/docs/models. Les ids réels utilisent
    // des points ("grok-4.6"), pas des tirets. "grok" (fallback générique)
    // doit rester en dernier : il est préfixe de toutes les entrées ci-dessus.
    ModelPrice { provider: "xai", match_prefix: "grok-4.6", input_per_1m: 2.0, output_per_1m: 6.0 },
    ModelPrice { provider: "xai", match_prefix: "grok-4.5", input_per_1m: 2.0, output_per_1m: 6.0 },
    ModelPrice { provider: "xai", match_prefix: "grok-4.3", input_per_1m: 1.25, output_per_1m: 2.5 },
    ModelPrice { provider: "xai", match_prefix: "grok-build", input_per_1m: 1.0, output_per_1m: 2.0 },
    ModelPrice { provider: "xai", match_prefix: "grok", input_per_1m: 1.0, output_per_1m: 2.0 },
    // --- Cohere --- vérifié via cohere.com/pricing + docs.cohere.com/docs/models.
    // Command A (sans suffixe) n'a plus de prix publié depuis sa dépréciation
    // — absent volontairement, jamais un chiffre d'agrégateur tiers non vérifié.
    ModelPrice { provider: "cohere", match_prefix: "command-a-plus", input_per_1m: 0.0, output_per_1m: 0.0 },
    ModelPrice { provider: "cohere", match_prefix: "command-r-plus", input_per_1m: 2.5, output_per_1m: 10.0 },
    ModelPrice {
        provider: "cohere",
        match_prefix: "command-r-08-2024",
        input_per_1m: 0.15,
        output_per_1m: 0.6,
    },
    ModelPrice { provider: "cohere", match_prefix: "command-r7b", input_per_1m: 0.0375, output_per_1m: 0.15 },
    // --- Groq --- vérifié via console.groq.com/docs/models (groq.com/pricing
    // n'existe plus). llama-3.3-70b-versatile / llama-3.1-8b-instant sont
    // passés en "Enterprise / Contact Sales" (plus de prix self-serve) et ont
    // été retirés de cette table plutôt que de garder un ancien prix devenu faux.
    ModelPrice {
        provider: "groq",
        match_prefix: "openai/gpt-oss-safeguard-20b",
        input_per_1m: 0.075,
        output_per_1m: 0.3,
    },
    ModelPrice {
        provider: "groq",
        match_prefix: "openai/gpt-oss-120b",
        input_per_1m: 0.15,
        output_per_1m: 0.6,
    },
    ModelPrice {
        provider: "groq",
        match_prefix: "openai/gpt-oss-20b",
        input_per_1m: 0.075,
        output_per_1m: 0.3,
    },
    ModelPrice { provider: "groq", match_prefix: "qwen/qwen3.8-27b", input_per_1m: 0.8, output_per_1m: 4.0 },
    ModelPrice { provider: "groq", match_prefix: "qwen/qwen3.6-27b", input_per_1m: 0.6, output_per_1m: 3.0 },
    ModelPrice {
        provider: "groq",
        match_prefix: "meta-llama/llama-prompt-guard-2-86m",
        input_per_1m: 0.04,
        output_per_1m: 0.04,
    },
    ModelPrice {
        provider: "groq",
        match_prefix: "meta-llama/llama-prompt-guard-2-22m",
        input_per_1m: 0.03,
        output_per_1m: 0.03,
    },
    // --- SambaNova Cloud --- vérifié via cloud.sambanova.ai/plans/pricing +
    // docs.sambanova.ai (ids exactement tels que renvoyés par l'API, avec la
    // casse d'origine). gpt-oss-20b n'a pas de prix publié chez SambaNova
    // (contrairement à Groq) — absent volontairement.
    ModelPrice {
        provider: "sambanova",
        match_prefix: "DeepSeek-V3.1",
        input_per_1m: 3.0,
        output_per_1m: 4.5,
    },
    ModelPrice {
        provider: "sambanova",
        match_prefix: "DeepSeek-V3.2",
        input_per_1m: 3.0,
        output_per_1m: 4.5,
    },
    ModelPrice {
        provider: "sambanova",
        match_prefix: "Meta-Llama-3.3-70B-Instruct",
        input_per_1m: 0.6,
        output_per_1m: 1.2,
    },
    ModelPrice {
        provider: "sambanova",
        match_prefix: "gpt-oss-120b",
        input_per_1m: 0.22,
        output_per_1m: 0.59,
    },
    ModelPrice { provider: "sambanova", match_prefix: "MiniMax-M2.7", input_per_1m: 0.6, output_per_1m: 2.4 },
    ModelPrice { provider: "sambanova", match_prefix: "MiniMax-M3", input_per_1m: 0.6, output_per_1m: 2.4 },
    ModelPrice {
        provider: "sambanova",
        match_prefix: "gemma-4-31B-it",
        input_per_1m: 0.38,
        output_per_1m: 1.15,
    },
    // OpenRouter (reroute vers des modèles tiers à prix variable), Ollama et
    // le fournisseur personnalisé (généralement auto-hébergés, sans coût par
    // token) : volontairement absents de cette table, coût affiché "inconnu".
    // NVIDIA NIM (build.nvidia.com) : catalogue "free to prototype", sans
    // facturation au token propre à NVIDIA — les seuls prix par token
    // existants appartiennent à des fournisseurs tiers (CoreWeave, Digital
    // Ocean...) vers lesquels NVIDIA redirige, pas à NVIDIA elle-même ;
    // volontairement absent plutôt que d'attribuer un prix tiers à NVIDIA.
    // Hugging Face (Inference Providers) : simple passerelle vers ~15
    // fournisseurs partenaires à prix propre à chacun, même logique
    // qu'OpenRouter — volontairement absent.
];

/// `None` si le modèle n'est pas répertorié — on ne devine jamais un prix.
pub fn estimate_cost_usd(provider: &str, model: &str, input_tokens: u64, output_tokens: u64) -> Option<f64> {
    let price = price_for_model(provider, model)?;
    let cost = (input_tokens as f64 / 1_000_000.0) * price.input_per_1m
        + (output_tokens as f64 / 1_000_000.0) * price.output_per_1m;
    Some(cost)
}

/// Retourne le tarif le plus specifique connu pour enrichir le registre de
/// modeles. L'interface ne contient ainsi aucun nom ou prix de modele.
pub fn price_for_model(provider: &str, model: &str) -> Option<&'static ModelPrice> {
    PRICES.iter().find(|price| price.provider == provider && model.starts_with(price.match_prefix))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn most_specific_prefix_wins_over_generic_gpt5_fallback() {
        // Régression : "gpt-5" est un préfixe de toutes les variantes 5.x —
        // vérifie qu'une variante précise n'est jamais facturée au tarif
        // générique gpt-5 ($1.25/$10).
        let cost = estimate_cost_usd("openai", "gpt-5.6-sol-2026-06-01", 1_000_000, 0).unwrap();
        assert!((cost - 4.0).abs() < 1e-9, "expected gpt-5.6-sol price ($4/1M in), got {cost}");
    }

    #[test]
    fn flash_lite_is_never_priced_as_plain_flash() {
        let lite = estimate_cost_usd("google", "gemini-2.5-flash-lite-preview", 1_000_000, 0).unwrap();
        let plain = estimate_cost_usd("google", "gemini-2.5-flash-002", 1_000_000, 0).unwrap();
        assert!((lite - 0.10).abs() < 1e-9);
        assert!((plain - 0.30).abs() < 1e-9);
    }

    #[test]
    fn sonnet_5_and_sonnet_4_are_priced_differently() {
        let five = estimate_cost_usd("anthropic", "claude-sonnet-5-20260115", 1_000_000, 0).unwrap();
        let four_six = estimate_cost_usd("anthropic", "claude-sonnet-4-6-20260201", 1_000_000, 0).unwrap();
        assert!((five - 2.0).abs() < 1e-9);
        assert!((four_six - 3.0).abs() < 1e-9);
    }

    #[test]
    fn deepseek_vision_exp_is_never_priced_as_plain_flash() {
        let vision = estimate_cost_usd("deepseek", "deepseek-v4-flash-vision-exp", 0, 1_000_000).unwrap();
        let plain = estimate_cost_usd("deepseek", "deepseek-v4-flash-0731", 0, 1_000_000).unwrap();
        assert!((vision - 0.66).abs() < 1e-9);
        assert!((plain - 0.66).abs() < 1e-9);
    }

    #[test]
    fn unknown_model_has_no_invented_price() {
        assert!(estimate_cost_usd("openai", "some-future-model", 1000, 1000).is_none());
        assert!(estimate_cost_usd("nvidia", "meta/llama-3.3-70b-instruct", 1000, 1000).is_none());
        assert!(estimate_cost_usd("ollama", "phi4:14b", 1000, 1000).is_none());
    }

    #[test]
    fn retired_groq_llama_entry_stays_unpriced() {
        // llama-3.3-70b-versatile est passé "Enterprise / Contact Sales" chez
        // Groq (plus de prix self-serve) — ne doit jamais matcher.
        assert!(estimate_cost_usd("groq", "llama-3.3-70b-versatile", 1000, 1000).is_none());
    }

    #[test]
    fn cost_scales_linearly_with_token_counts() {
        let cost = estimate_cost_usd("mistral", "codestral-2601", 2_000_000, 1_000_000).unwrap();
        assert!((cost - (2.0 * 0.3 + 1.0 * 0.9)).abs() < 1e-9);
    }
}
