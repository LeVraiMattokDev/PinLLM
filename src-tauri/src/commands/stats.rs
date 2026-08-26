use tauri::AppHandle;

use crate::error::AppResult;
use crate::usage::{self, UsageStats};

/// Appelée par le frontend après chaque action d'outil résolue (succès,
/// erreur, refus) — alimente les statistiques ; volontairement séparée de
/// `history.rs` qui, lui, ne connaît que les écritures effectivement
/// exécutées dans un workspace (jamais les refus, jamais les lectures).
#[tauri::command]
pub fn record_action_stat(app: AppHandle, kind: String, status: String) -> AppResult<()> {
    usage::record_action(&app, &kind, &status)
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
#[tauri::command]
pub fn reset_usage_stats(app: AppHandle) -> AppResult<()> {
    usage::save(&app, &usage::UsageLog::new())
}
