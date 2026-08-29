//! Journal d'usage (tokens, coût estimé, actions) — persisté dans
//! `<app_data_dir>/usage.json`, en dehors de tout workspace : c'est un
//! historique global de l'app, pas d'un projet particulier. Regroupé par
//! jour (UTC) pour rester compact même après des mois d'utilisation.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use time::OffsetDateTime;

use crate::error::{AppError, AppResult};
use crate::llm::types::Usage;
use crate::pricing::estimate_cost_usd;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ModelUsage {
    pub requests: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ActionCounts {
    pub success: u64,
    pub error: u64,
    pub rejected: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RoutingUsage {
    pub requests: u64,
    pub baseline_cost_usd: f64,
    pub actual_cost_usd: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DayBucket {
    /// Clé "provider:model".
    #[serde(default)]
    pub models: BTreeMap<String, ModelUsage>,
    /// Clé = nature de l'action (read_file, create_file, edit_file, execute_command, list_dir).
    #[serde(default)]
    pub actions: BTreeMap<String, ActionCounts>,
    #[serde(default)]
    pub routing: RoutingUsage,
}

/// Clé "YYYY-MM-DD" (UTC) -> bucket du jour.
pub type UsageLog = BTreeMap<String, DayBucket>;

fn today_key() -> String {
    date_key(OffsetDateTime::now_utc())
}

fn date_key(dt: OffsetDateTime) -> String {
    format!("{:04}-{:02}-{:02}", dt.year(), u8::from(dt.month()), dt.day())
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
            if leap {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

fn usage_path(app: &AppHandle) -> AppResult<PathBuf> {
    let dir = app.path().app_data_dir().map_err(|e| AppError::InvalidPath(e.to_string()))?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join("usage.json"))
}

/// Un `usage.json` corrompu (écriture interrompue, édition manuelle
/// invalide) ne doit jamais bloquer durablement le panneau Statistiques —
/// même politique que `settings::load`/`history::load` : repli sur un
/// journal vide plutôt que de propager l'erreur de parsing, fichier
/// corrompu renommé en `.bak` (best-effort) pour ne pas perdre la trace.
pub fn load(app: &AppHandle) -> AppResult<UsageLog> {
    let path = usage_path(app)?;
    if !path.exists() {
        return Ok(UsageLog::new());
    }
    let raw = std::fs::read_to_string(&path)?;
    if raw.trim().is_empty() {
        return Ok(UsageLog::new());
    }
    Ok(serde_json::from_str(&raw).unwrap_or_else(|_| {
        let _ = std::fs::rename(&path, path.with_extension("json.bak"));
        UsageLog::new()
    }))
}

/// Écriture atomique (fichier temporaire puis renommage), comme
/// `settings::save`/`history::save` — une interruption en cours d'écriture
/// ne doit jamais laisser un `usage.json` tronqué.
pub fn save(app: &AppHandle, log: &UsageLog) -> AppResult<()> {
    let path = usage_path(app)?;
    let tmp_path = path.with_extension("json.tmp");
    std::fs::write(&tmp_path, serde_json::to_string_pretty(log)?)?;
    std::fs::rename(&tmp_path, &path)?;
    Ok(())
}

/// `_guard` : voir `AppState::usage_lock` — `record_model_usage` (appelé
/// depuis `chat_completion`, async) et `record_action` (tir-et-oublie côté
/// frontend) peuvent s'exécuter en parallèle ; sans exclusion mutuelle sur
/// toute la séquence lire-modifier-écrire, l'un peut écraser les mises à
/// jour de l'autre, voire déchirer le fichier entre deux écritures
/// concurrentes.
pub fn record_model_usage(
    app: &AppHandle,
    usage_lock: &std::sync::Mutex<()>,
    provider: &str,
    model: &str,
    usage: Option<&Usage>,
) -> AppResult<()> {
    let Some(usage) = usage else { return Ok(()) };
    let _guard = usage_lock.lock().unwrap_or_else(|e| e.into_inner());
    let mut log = load(app)?;
    let bucket = log.entry(today_key()).or_default();
    let entry = bucket.models.entry(format!("{provider}:{model}")).or_default();
    entry.requests += 1;
    entry.input_tokens += usage.input_tokens as u64;
    entry.output_tokens += usage.output_tokens as u64;
    save(app, &log)
}

pub fn record_action(
    app: &AppHandle,
    usage_lock: &std::sync::Mutex<()>,
    kind: &str,
    status: &str,
) -> AppResult<()> {
    let _guard = usage_lock.lock().unwrap_or_else(|e| e.into_inner());
    let mut log = load(app)?;
    let bucket = log.entry(today_key()).or_default();
    let counts = bucket.actions.entry(kind.to_string()).or_default();
    match status {
        "success" => counts.success += 1,
        "error" => counts.error += 1,
        "rejected" => counts.rejected += 1,
        _ => {}
    }
    save(app, &log)
}

pub fn record_routing_outcome(
    app: &AppHandle,
    usage_lock: &std::sync::Mutex<()>,
    baseline_cost_usd: f64,
    actual_cost_usd: f64,
) -> AppResult<()> {
    if !baseline_cost_usd.is_finite()
        || !actual_cost_usd.is_finite()
        || baseline_cost_usd < 0.0
        || actual_cost_usd < 0.0
    {
        return Err(AppError::Validation("cout de routing invalide".to_string()));
    }
    let _guard = usage_lock.lock().unwrap_or_else(|error| error.into_inner());
    let mut log = load(app)?;
    let routing = &mut log.entry(today_key()).or_default().routing;
    routing.requests += 1;
    routing.baseline_cost_usd += baseline_cost_usd;
    routing.actual_cost_usd += actual_cost_usd;
    save(app, &log)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenPair {
    pub input_tokens: u64,
    pub output_tokens: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelStat {
    pub provider: String,
    pub model: String,
    pub requests: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    /// `None` = modèle absent de la table de prix, jamais un coût inventé
    /// (voir README) — `skip_serializing_if` pour que le frontend reçoive
    /// une clé réellement absente plutôt qu'un `null` explicite, cohérent
    /// avec le type TypeScript `costUsd?: number` (pas `| null`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_usd: Option<f64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DayStat {
    pub date: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cost_usd: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageStats {
    pub today: TokenPair,
    pub today_cost_usd: f64,
    pub month: TokenPair,
    pub month_cost_usd: f64,
    /// Estimation linéaire : coût du mois / jours écoulés * jours du mois.
    /// `None` tant qu'il n'y a pas encore de données ce mois-ci —
    /// `skip_serializing_if` pour matcher le type TS `?: number` (pas `| null`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub projected_month_cost_usd: Option<f64>,
    pub total_requests_month: u64,
    pub by_model: Vec<ModelStat>,
    /// Un point par jour sur la fenêtre demandée, y compris les jours à zéro.
    pub daily: Vec<DayStat>,
    pub action_counts: BTreeMap<String, ActionCounts>,
    pub has_unpriced_models: bool,
    pub routed_requests_month: u64,
    pub estimated_without_tok_router_usd: f64,
    pub actual_with_tok_router_usd: f64,
    pub saved_by_tok_router_usd: f64,
    pub saved_by_tok_router_pct: f64,
}

fn model_cost(provider_model: &str, usage: &ModelUsage) -> Option<f64> {
    let (provider, model) = provider_model.split_once(':')?;
    estimate_cost_usd(provider, model, usage.input_tokens, usage.output_tokens)
}

pub fn compute_stats(log: &UsageLog, daily_window: i64) -> UsageStats {
    let now = OffsetDateTime::now_utc();
    let today = today_key();
    let current_month_prefix = format!("{:04}-{:02}-", now.year(), u8::from(now.month()));

    let mut today_tokens = TokenPair { input_tokens: 0, output_tokens: 0 };
    let mut today_cost = 0.0;
    let mut month_tokens = TokenPair { input_tokens: 0, output_tokens: 0 };
    let mut month_cost = 0.0;
    let mut month_requests = 0u64;
    let mut by_model: BTreeMap<String, ModelStat> = BTreeMap::new();
    let mut action_counts: BTreeMap<String, ActionCounts> = BTreeMap::new();
    let mut has_unpriced = false;
    let mut days_with_data_this_month = 0u8;
    let mut routed_requests_month = 0u64;
    let mut routing_baseline_cost = 0.0;
    let mut routing_actual_cost = 0.0;

    for (date, bucket) in log.iter() {
        let in_month = date.starts_with(&current_month_prefix);
        if !in_month {
            continue;
        }
        days_with_data_this_month += 1;
        routed_requests_month += bucket.routing.requests;
        routing_baseline_cost += bucket.routing.baseline_cost_usd;
        routing_actual_cost += bucket.routing.actual_cost_usd;

        for (provider_model, usage) in &bucket.models {
            let cost = model_cost(provider_model, usage);
            if cost.is_none() {
                has_unpriced = true;
            }
            let cost_val = cost.unwrap_or(0.0);

            month_tokens.input_tokens += usage.input_tokens;
            month_tokens.output_tokens += usage.output_tokens;
            month_cost += cost_val;
            month_requests += usage.requests;

            if date == &today {
                today_tokens.input_tokens += usage.input_tokens;
                today_tokens.output_tokens += usage.output_tokens;
                today_cost += cost_val;
            }

            let (provider, model) = provider_model.split_once(':').unwrap_or((provider_model.as_str(), ""));
            let entry = by_model.entry(provider_model.clone()).or_insert_with(|| ModelStat {
                provider: provider.to_string(),
                model: model.to_string(),
                requests: 0,
                input_tokens: 0,
                output_tokens: 0,
                cost_usd: cost.map(|_| 0.0),
            });
            entry.requests += usage.requests;
            entry.input_tokens += usage.input_tokens;
            entry.output_tokens += usage.output_tokens;
            entry.cost_usd = match (entry.cost_usd, cost) {
                (Some(acc), Some(c)) => Some(acc + c),
                _ => None,
            };
        }

        for (kind, counts) in &bucket.actions {
            let entry = action_counts.entry(kind.clone()).or_default();
            entry.success += counts.success;
            entry.error += counts.error;
            entry.rejected += counts.rejected;
        }
    }

    let days_elapsed = now.day();
    let days_total = days_in_month(now.year(), u8::from(now.month()));
    let projected_month_cost_usd = if days_with_data_this_month > 0 && days_elapsed > 0 {
        Some(month_cost / days_elapsed as f64 * days_total as f64)
    } else {
        None
    };

    let mut daily = Vec::new();
    for offset in (0..daily_window).rev() {
        let day = now - time::Duration::days(offset);
        let key = date_key(day);
        let bucket = log.get(&key);
        let (input_tokens, output_tokens, cost_usd) = bucket
            .map(|b| {
                b.models.iter().fold((0u64, 0u64, 0.0f64), |(i, o, c), (pm, u)| {
                    (i + u.input_tokens, o + u.output_tokens, c + model_cost(pm, u).unwrap_or(0.0))
                })
            })
            .unwrap_or((0, 0, 0.0));
        daily.push(DayStat { date: key, input_tokens, output_tokens, cost_usd });
    }

    let mut by_model: Vec<ModelStat> = by_model.into_values().collect();
    by_model.sort_by_key(|m| std::cmp::Reverse(m.input_tokens));

    let saved_by_tok_router_usd = (routing_baseline_cost - routing_actual_cost).max(0.0);
    let saved_by_tok_router_pct = if routing_baseline_cost > 0.0 {
        saved_by_tok_router_usd / routing_baseline_cost * 100.0
    } else {
        0.0
    };

    UsageStats {
        today: today_tokens,
        today_cost_usd: today_cost,
        month: month_tokens,
        month_cost_usd: month_cost,
        projected_month_cost_usd,
        total_requests_month: month_requests,
        by_model,
        daily,
        action_counts,
        has_unpriced_models: has_unpriced,
        routed_requests_month,
        estimated_without_tok_router_usd: routing_baseline_cost,
        actual_with_tok_router_usd: routing_actual_cost,
        saved_by_tok_router_usd,
        saved_by_tok_router_pct,
    }
}
