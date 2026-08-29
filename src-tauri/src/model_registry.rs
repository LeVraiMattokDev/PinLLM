//! Enrichissement centralise des modeles exposes par les providers.
//!
//! Les catalogues restent dynamiques. Cette couche ajoute les metadonnees
//! operationnelles que les APIs `/models` ne publient generalement pas.

use crate::llm::providers::{self, ProviderKind};
use crate::llm::types::ModelInfo;
use crate::pricing;

fn contains_any(value: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| value.contains(needle))
}

fn inferred_scores(model: &str) -> (u8, u8) {
    let id = model.to_ascii_lowercase();
    if contains_any(&id, &["nano", "flash-lite", "small", "tiny", "mini"]) {
        (74, 94)
    } else if contains_any(&id, &["opus", "pro", "reason", "r1", "large", "120b"]) {
        (94, 58)
    } else if contains_any(&id, &["code", "coder", "codestral", "codex"]) {
        (90, 74)
    } else if contains_any(&id, &["flash", "haiku", "fast", "instant", "8b", "20b"]) {
        (80, 91)
    } else if contains_any(&id, &["sonnet", "medium", "70b", "gpt-5", "gemini-3"]) {
        (89, 76)
    } else {
        (83, 78)
    }
}

pub fn enrich(provider: &str, mut model: ModelInfo) -> ModelInfo {
    let definition = providers::find(provider).ok();
    let kind = definition.map(|item| item.kind);
    let id = model.id.to_ascii_lowercase();
    let (quality, speed) = inferred_scores(&id);
    let price = pricing::price_for_model(provider, &model.id);

    model.provider = provider.to_string();
    model.input_cost_per_1m = price.map(|item| item.input_per_1m);
    model.output_cost_per_1m = price.map(|item| item.output_per_1m);
    model.supports_tools = !matches!(kind, Some(ProviderKind::Codex));
    model.supports_vision = matches!(kind, Some(ProviderKind::Anthropic | ProviderKind::Gemini))
        || contains_any(&id, &["vision", "vl", "gpt-4o", "gpt-5", "gemini"]);
    model.supports_reasoning =
        contains_any(&id, &["reason", "thinking", "r1", "o1", "o3", "o4", "opus", "pro", "gpt-5"]);
    model.supports_structured_output = !matches!(kind, Some(ProviderKind::Codex));
    model.supports_images = contains_any(&id, &["image", "vision", "gpt-4o", "gemini"]);
    model.supports_audio = contains_any(&id, &["audio", "realtime", "omni"]);
    model.quality_score = quality;
    model.speed_score = speed;
    model.is_local = matches!(provider, "ollama" | "codex");
    model.status = "available".to_string();
    model
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enrichment_keeps_unknown_prices_unknown() {
        let model = enrich("ollama", ModelInfo::basic("local-future-model".to_string(), "Local".to_string()));
        assert!(model.input_cost_per_1m.is_none());
        assert!(model.is_local);
        assert!(model.quality_score > 0);
    }

    #[test]
    fn coding_models_receive_code_appropriate_scores() {
        let model =
            enrich("mistral", ModelInfo::basic("codestral-current".to_string(), "Codestral".to_string()));
        assert!(model.quality_score >= 90);
        assert!(model.supports_tools);
    }
}
