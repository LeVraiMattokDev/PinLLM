use std::collections::HashMap;

use tauri::{AppHandle, State};

use crate::error::AppResult;
use crate::routing::{self, RoutingDecision, RoutingProfile, RoutingRequest};
use crate::state::AppState;

#[tauri::command]
pub fn route_model(
    app: AppHandle,
    state: State<'_, AppState>,
    mut request: RoutingRequest,
) -> AppResult<RoutingDecision> {
    super::require_license(&state)?;
    let product_data = crate::product_data::load(&app)?;
    let policy = product_data.budget_policy;
    request.minimum_quality_target = request.minimum_quality_target.max(policy.minimum_quality_target);
    request.per_request_limit_usd = match (request.per_request_limit_usd, policy.per_request_limit) {
        (Some(left), Some(right)) => Some(left.min(right)),
        (left, right) => left.or(right),
    };

    let stats = crate::usage::compute_stats(&crate::usage::load(&app)?, 1);
    if let Some(limit) = policy.monthly_global {
        let threshold = limit * f64::from(policy.warning_threshold_pct) / 100.0;
        if stats.month_cost_usd >= limit && policy.near_limit_behavior == "block" {
            return Err(crate::error::AppError::Validation(
                "budget mensuel atteint: nouvelles requetes bloquees par la politique".to_string(),
            ));
        }
        if stats.month_cost_usd >= threshold && policy.near_limit_behavior == "preferCheap" {
            request.profile = RoutingProfile::Cheap;
        }
    }

    let mut provider_spend: HashMap<String, f64> = HashMap::new();
    let mut model_spend: HashMap<String, f64> = HashMap::new();
    for model in &stats.by_model {
        if let Some(cost) = model.cost_usd {
            *provider_spend.entry(model.provider.clone()).or_default() += cost;
            model_spend.insert(format!("{}:{}", model.provider, model.model), cost);
        }
    }
    request.candidates.retain(|candidate| {
        let provider_allowed = policy
            .provider_limits
            .get(&candidate.provider)
            .is_none_or(|limit| provider_spend.get(&candidate.provider).copied().unwrap_or(0.0) < *limit);
        let model_key = format!("{}:{}", candidate.provider, candidate.id);
        let model_allowed = policy
            .model_limits
            .get(&model_key)
            .is_none_or(|limit| model_spend.get(&model_key).copied().unwrap_or(0.0) < *limit);
        provider_allowed && model_allowed
    });
    routing::route(request)
}
