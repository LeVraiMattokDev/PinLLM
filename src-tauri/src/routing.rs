//! Moteur de decision local compatible avec le futur service TokRouter.
//!
//! Le contrat est stable et explicable. Tant qu'aucun transport TokRouter
//! n'est configure, `source` vaut `localPolicy`, ce qui evite toute promesse
//! trompeuse sur le trajet des donnees.

use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};
use crate::llm::types::ModelInfo;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum RoutingProfile {
    Auto,
    Fast,
    Balanced,
    Best,
    Cheap,
    Code,
    Research,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoutingRequest {
    pub profile: RoutingProfile,
    #[serde(default)]
    pub prompt: String,
    #[serde(default)]
    pub context_tokens: u32,
    #[serde(default)]
    pub attachment_mime_types: Vec<String>,
    #[serde(default)]
    pub requires_tools: bool,
    #[serde(default = "default_quality")]
    pub minimum_quality_target: u8,
    #[serde(default)]
    pub per_request_limit_usd: Option<f64>,
    #[serde(default)]
    pub candidates: Vec<ModelInfo>,
}

fn default_quality() -> u8 {
    85
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoutingAlternative {
    pub provider: String,
    pub model: String,
    pub label: String,
    pub quality_score: u8,
    pub speed_score: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_cost_usd: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoutingDecision {
    pub provider: String,
    pub model: String,
    pub label: String,
    pub profile: RoutingProfile,
    pub task_kind: String,
    pub reasons: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_cost_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub baseline_cost_usd: Option<f64>,
    pub estimated_input_tokens: u32,
    pub estimated_output_tokens: u32,
    pub confidence: u8,
    pub quality_score: u8,
    pub alternatives: Vec<RoutingAlternative>,
    pub source: String,
}

fn classify(prompt: &str) -> &'static str {
    let value = prompt.to_ascii_lowercase();
    if ["code", "bug", "test", "typescript", "rust", "python", "repository", "repo", "build", "lint"]
        .iter()
        .any(|needle| value.contains(needle))
    {
        "code"
    } else if ["research", "recherche", "sources", "cite", "citation", "paper", "compare"]
        .iter()
        .any(|needle| value.contains(needle))
    {
        "research"
    } else if ["analyse", "analyze", "strategie", "strategy", "architecture", "risque"]
        .iter()
        .any(|needle| value.contains(needle))
    {
        "analysis"
    } else {
        "general"
    }
}

fn estimated_cost(model: &ModelInfo, input_tokens: u32, output_tokens: u32) -> Option<f64> {
    if model.is_local {
        return Some(0.0);
    }
    Some(
        (input_tokens as f64 / 1_000_000.0) * model.input_cost_per_1m?
            + (output_tokens as f64 / 1_000_000.0) * model.output_cost_per_1m?,
    )
}

fn score(
    profile: RoutingProfile,
    task_kind: &str,
    model: &ModelInfo,
    cost: Option<f64>,
    quality_target: u8,
) -> f64 {
    let quality_gap = quality_target.saturating_sub(model.quality_score) as f64;
    let quality_penalty = quality_gap * 30.0;
    let cost_score = cost.map(|value| value * 20_000.0).unwrap_or(250.0);
    let speed_penalty = (100u8.saturating_sub(model.speed_score)) as f64;
    let quality_penalty_absolute = (100u8.saturating_sub(model.quality_score)) as f64;
    let task_bonus = match task_kind {
        "code" if model.supports_tools || model.supports_reasoning => -35.0,
        "research" if model.supports_reasoning || model.context_window.unwrap_or_default() >= 128_000 => {
            -25.0
        }
        _ => 0.0,
    };
    let profile_score = match profile {
        RoutingProfile::Fast => speed_penalty * 5.0 + cost_score * 0.4 + quality_penalty_absolute,
        RoutingProfile::Best => quality_penalty_absolute * 8.0 + speed_penalty * 0.3 + cost_score * 0.05,
        RoutingProfile::Cheap => cost_score * 6.0 + quality_penalty_absolute * 1.5,
        RoutingProfile::Code => quality_penalty_absolute * 4.0 + speed_penalty + cost_score * 0.5,
        RoutingProfile::Research => quality_penalty_absolute * 5.0 + speed_penalty * 0.5 + cost_score * 0.25,
        RoutingProfile::Auto | RoutingProfile::Balanced => {
            quality_penalty_absolute * 3.0 + speed_penalty * 1.2 + cost_score
        }
    };
    quality_penalty + profile_score + task_bonus
}

pub fn route(request: RoutingRequest) -> AppResult<RoutingDecision> {
    if request.candidates.is_empty() || request.candidates.len() > 5_000 {
        return Err(AppError::Validation("aucun modele disponible pour le routing".to_string()));
    }
    if request.minimum_quality_target > 100
        || request.per_request_limit_usd.is_some_and(|value| !value.is_finite() || value <= 0.0)
    {
        return Err(AppError::Validation("contraintes de routing invalides".to_string()));
    }

    let task_kind = classify(&request.prompt);
    let needs_vision = request.attachment_mime_types.iter().any(|mime| mime.starts_with("image/"));
    let estimated_input_tokens = request
        .context_tokens
        .saturating_add((request.prompt.chars().count() as u32).saturating_div(4))
        .max(1);
    let estimated_output_tokens = match request.profile {
        RoutingProfile::Fast | RoutingProfile::Cheap => 800,
        RoutingProfile::Best | RoutingProfile::Code | RoutingProfile::Research => 2_000,
        RoutingProfile::Auto | RoutingProfile::Balanced => 1_200,
    };

    let mut ranked: Vec<(ModelInfo, Option<f64>, f64)> = request
        .candidates
        .into_iter()
        .filter(|model| model.status == "available")
        .filter(|model| !request.requires_tools || model.supports_tools)
        .filter(|model| !needs_vision || model.supports_vision)
        .filter(|model| {
            model
                .context_window
                .is_none_or(|window| estimated_input_tokens.saturating_add(estimated_output_tokens) <= window)
        })
        .filter_map(|model| {
            let cost = estimated_cost(&model, estimated_input_tokens, estimated_output_tokens);
            if let Some(limit) = request.per_request_limit_usd {
                // Un plafond dur ne peut pas être garanti avec un prix
                // inconnu. Seuls les modèles locaux, explicitement sans coût
                // API, restent éligibles dans ce cas.
                if cost.map_or(!model.is_local, |value| value > limit) {
                    return None;
                }
            }
            let rank = score(request.profile, task_kind, &model, cost, request.minimum_quality_target);
            Some((model, cost, rank))
        })
        .collect();

    if ranked.is_empty() {
        return Err(AppError::Validation(
            "aucun modele ne respecte les capacites ou le budget demandes".to_string(),
        ));
    }
    // Quand l'utilisateur a connecté TokRouter, son catalogue devient le
    // plan de contrôle principal du profil Auto. On ne le privilégie que si
    // un modèle TokRouter atteint déjà la cible de qualité et les capacités
    // demandées, afin de conserver un vrai fallback multi-provider.
    // Conserver le coût de référence avant de privilégier le catalogue
    // TokRouter. Sinon l'indicateur « Sans TokRouter » est calculé sur les
    // mêmes candidats que « Avec TokRouter » et les économies deviennent
    // mécaniquement fausses.
    let baseline_cost_usd = ranked
        .iter()
        .filter(|(model, _, _)| model.provider != "tokrouter")
        .filter_map(|(model, cost, _)| cost.map(|value| (model.quality_score, value)))
        .max_by_key(|(quality, _)| *quality)
        .map(|(_, cost)| cost);
    let tokrouter_qualified = request.profile == RoutingProfile::Auto
        && ranked.iter().any(|(model, _, _)| {
            model.provider == "tokrouter" && model.quality_score >= request.minimum_quality_target
        });
    if tokrouter_qualified {
        ranked.retain(|(model, _, _)| model.provider == "tokrouter");
    }
    ranked.sort_by(|left, right| left.2.total_cmp(&right.2));
    let (chosen, chosen_cost, _) = ranked.remove(0);
    let met_quality = chosen.quality_score >= request.minimum_quality_target;
    let mut reasons = vec![format!("tache detectee: {task_kind}")];
    reasons.push(if met_quality {
        format!(
            "qualite estimee {} / 100, cible minimale {}",
            chosen.quality_score, request.minimum_quality_target
        )
    } else {
        format!(
            "aucun candidat ne garantit la cible {}, meilleur compromis disponible: {}",
            request.minimum_quality_target, chosen.quality_score
        )
    });
    if chosen.is_local {
        reasons.push("execution locale privilegiee, cout API nul".to_string());
    } else if chosen_cost.is_some() {
        reasons.push("cout connu pris en compte dans le classement".to_string());
    } else {
        reasons.push("prix inconnu, decision prudente sans cout invente".to_string());
    }
    if tokrouter_qualified {
        reasons.push("TokRouter privilégie son catalogue unifié pour le profil Auto".to_string());
    }
    if request.requires_tools {
        reasons.push("support des outils requis".to_string());
    }
    if needs_vision {
        reasons.push("piece jointe image detectee".to_string());
    }

    let alternatives = ranked
        .into_iter()
        .take(4)
        .map(|(model, cost, _)| RoutingAlternative {
            provider: model.provider,
            model: model.id,
            label: model.label,
            quality_score: model.quality_score,
            speed_score: model.speed_score,
            estimated_cost_usd: cost,
        })
        .collect();
    let confidence = if met_quality && chosen_cost.is_some() {
        88
    } else if met_quality {
        76
    } else {
        58
    };

    Ok(RoutingDecision {
        provider: chosen.provider,
        model: chosen.id,
        label: chosen.label,
        profile: request.profile,
        task_kind: task_kind.to_string(),
        reasons,
        estimated_cost_usd: chosen_cost,
        baseline_cost_usd,
        estimated_input_tokens,
        estimated_output_tokens,
        confidence,
        quality_score: chosen.quality_score,
        alternatives,
        source: "localPolicy".to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(id: &str, quality: u8, input: f64, output: f64) -> ModelInfo {
        let mut model = ModelInfo::basic(id.to_string(), id.to_string());
        model.provider = "test".to_string();
        model.quality_score = quality;
        model.speed_score = 80;
        model.input_cost_per_1m = Some(input);
        model.output_cost_per_1m = Some(output);
        model.supports_tools = true;
        model
    }

    #[test]
    fn cheap_selects_the_cheapest_model_meeting_quality() {
        let decision = route(RoutingRequest {
            profile: RoutingProfile::Cheap,
            prompt: "Explain this".to_string(),
            context_tokens: 10_000,
            attachment_mime_types: Vec::new(),
            requires_tools: false,
            minimum_quality_target: 85,
            per_request_limit_usd: None,
            candidates: vec![candidate("expensive", 96, 10.0, 30.0), candidate("qualified", 86, 0.5, 1.0)],
        })
        .unwrap();
        assert_eq!(decision.model, "qualified");
    }

    #[test]
    fn routing_filters_models_without_required_tools() {
        let mut unsupported = candidate("unsupported", 99, 0.1, 0.1);
        unsupported.supports_tools = false;
        let decision = route(RoutingRequest {
            profile: RoutingProfile::Code,
            prompt: "Fix the tests".to_string(),
            context_tokens: 1_000,
            attachment_mime_types: Vec::new(),
            requires_tools: true,
            minimum_quality_target: 80,
            per_request_limit_usd: None,
            candidates: vec![unsupported, candidate("tools", 85, 1.0, 2.0)],
        })
        .unwrap();
        assert_eq!(decision.model, "tools");
    }

    #[test]
    fn auto_prefers_a_qualified_tokrouter_candidate() {
        let mut direct = candidate("direct", 95, 0.1, 0.1);
        direct.provider = "openai".to_string();
        let mut tokrouter = candidate("openai/gpt-4o-mini", 86, 2.0, 8.0);
        tokrouter.provider = "tokrouter".to_string();
        let decision = route(RoutingRequest {
            profile: RoutingProfile::Auto,
            prompt: "Explain this".to_string(),
            context_tokens: 1_000,
            attachment_mime_types: Vec::new(),
            requires_tools: false,
            minimum_quality_target: 85,
            per_request_limit_usd: None,
            candidates: vec![direct, tokrouter],
        })
        .unwrap();
        assert_eq!(decision.provider, "tokrouter");
        assert!(decision.baseline_cost_usd.is_some());
    }

    #[test]
    fn hard_budget_rejects_remote_models_with_unknown_prices() {
        let mut unknown = ModelInfo::basic("unknown".to_string(), "Unknown".to_string());
        unknown.provider = "tokrouter".to_string();
        unknown.quality_score = 90;
        unknown.speed_score = 80;
        let result = route(RoutingRequest {
            profile: RoutingProfile::Cheap,
            prompt: "Explain this".to_string(),
            context_tokens: 1_000,
            attachment_mime_types: Vec::new(),
            requires_tools: false,
            minimum_quality_target: 80,
            per_request_limit_usd: Some(0.01),
            candidates: vec![unknown],
        });
        assert!(result.is_err());
    }

    #[test]
    fn routing_rejects_models_with_an_insufficient_context_window() {
        let mut too_small = candidate("small-context", 99, 0.1, 0.1);
        too_small.context_window = Some(2_000);
        let mut large = candidate("large-context", 85, 1.0, 2.0);
        large.context_window = Some(128_000);
        let decision = route(RoutingRequest {
            profile: RoutingProfile::Balanced,
            prompt: "Analyse".to_string(),
            context_tokens: 10_000,
            attachment_mime_types: Vec::new(),
            requires_tools: false,
            minimum_quality_target: 80,
            per_request_limit_usd: None,
            candidates: vec![too_small, large],
        })
        .unwrap();
        assert_eq!(decision.model, "large-context");
    }
}
