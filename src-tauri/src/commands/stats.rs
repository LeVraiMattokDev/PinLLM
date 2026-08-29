use tauri::{AppHandle, State};

use crate::error::AppResult;
use crate::state::AppState;
use crate::usage::{self, UsageStats};

/// Appelée par le frontend après chaque action d'outil résolue (succès,
/// erreur, refus) — alimente les statistiques ; volontairement séparée de
/// `history.rs` qui, lui, ne connaît que les écritures effectivement
/// exécutées dans un workspace (jamais les refus, jamais les lectures).
#[tauri::command]
pub fn record_action_stat(
    app: AppHandle,
    state: State<'_, AppState>,
    kind: String,
    status: String,
) -> AppResult<()> {
    usage::record_action(&app, &state.usage_lock, &kind, &status)
}

#[tauri::command]
pub fn record_routing_outcome(
    app: AppHandle,
    state: State<'_, AppState>,
    baseline_cost_usd: f64,
    actual_cost_usd: f64,
) -> AppResult<()> {
    usage::record_routing_outcome(&app, &state.usage_lock, baseline_cost_usd, actual_cost_usd)
}

/// `days` = fenêtre du graphique quotidien (ex. 14, 30) ; les totaux
/// jour/mois/projection portent toujours sur le jour et le mois calendaires
/// en cours, indépendamment de cette fenêtre.
#[tauri::command]
pub fn get_usage_stats(app: AppHandle, days: u32) -> AppResult<UsageStats> {
    let log = usage::load(&app)?;
    Ok(usage::compute_stats(&log, days.clamp(1, 90) as i64))
}

/// Efface tout l'historique d'usage (tokens, coûts, compteurs d'actions) —
/// action explicite depuis les Paramètres, pas de retour en arrière possible.
/// Prend le même verrou que les écritures incrémentales pour ne pas se faire
/// écraser par un `record_*` concurrent juste après la remise à zéro.
#[tauri::command]
pub fn reset_usage_stats(app: AppHandle, state: State<'_, AppState>) -> AppResult<()> {
    let _guard = state.usage_lock.lock().unwrap_or_else(|e| e.into_inner());
    usage::save(&app, &usage::UsageLog::new())
}
