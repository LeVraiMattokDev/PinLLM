use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::error::{AppError, AppResult};
use crate::llm::types::{ChatMessage, Role};
use crate::state::AppState;
use crate::{llm, provider_overrides, usage};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduledTask {
    pub id: String,
    pub title: String,
    pub prompt: String,
    pub provider: String,
    pub model: String,
    pub run_at_ms: u64,
    #[serde(default)]
    pub repeat_minutes: Option<u64>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub last_run_ms: Option<u64>,
    #[serde(default)]
    pub last_result: Option<String>,
    #[serde(default)]
    pub last_error: Option<String>,
}

fn default_true() -> bool {
    true
}
fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|value| value.as_millis() as u64).unwrap_or(0)
}

fn path(app: &AppHandle) -> AppResult<PathBuf> {
    let dir = app.path().app_data_dir().map_err(|error| AppError::InvalidPath(error.to_string()))?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join("tasks.json"))
}

pub fn load(app: &AppHandle) -> AppResult<Vec<ScheduledTask>> {
    let path = path(app)?;
    if !path.exists() {
        return Ok(Vec::new());
    }
    Ok(serde_json::from_str(&std::fs::read_to_string(path)?)?)
}

pub fn save_all(app: &AppHandle, tasks: &[ScheduledTask]) -> AppResult<()> {
    let path = path(app)?;
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, serde_json::to_string_pretty(tasks)?)?;
    std::fs::rename(temporary, path)?;
    Ok(())
}

pub fn upsert(app: &AppHandle, state: &AppState, task: ScheduledTask) -> AppResult<()> {
    let _guard = state.task_lock.lock().unwrap_or_else(|error| error.into_inner());
    if task.id.is_empty()
        || task.prompt.trim().is_empty()
        || task.provider.is_empty()
        || task.model.is_empty()
    {
        return Err(AppError::Validation("tâche planifiée incomplète".to_string()));
    }
    let mut tasks = load(app)?;
    match tasks.iter_mut().find(|item| item.id == task.id) {
        Some(item) => *item = task,
        None => tasks.push(task),
    }
    save_all(app, &tasks)
}

pub fn delete(app: &AppHandle, state: &AppState, id: &str) -> AppResult<()> {
    let _guard = state.task_lock.lock().unwrap_or_else(|error| error.into_inner());
    let mut tasks = load(app)?;
    tasks.retain(|task| task.id != id);
    save_all(app, &tasks)
}

async fn execute(app: &AppHandle, state: &AppState, task: &ScheduledTask) -> AppResult<String> {
    if !*state.license.lock().unwrap_or_else(|error| error.into_inner()) {
        return Err(AppError::NoLicense);
    }
    let definition = llm::providers::find(&task.provider)?;
    let overrides = provider_overrides::load(app)?;
    let base_url = crate::commands::providers::resolve_base_url(definition, &overrides)?;
    let messages = vec![ChatMessage {
        role: Role::User,
        content: Some(task.prompt.clone()),
        attachments: Vec::new(),
        source_label: None,
        tool_calls: Vec::new(),
        tool_call_id: None,
        tool_name: None,
        reasoning: None,
        is_error: None,
        provenance: None,
    }];
    let response =
        llm::dispatch(&state.http_client, &task.provider, &base_url, &task.model, &messages, &[], None)
            .await?;
    let _ = usage::record_model_usage(
        app,
        &state.usage_lock,
        &task.provider,
        &task.model,
        response.usage.as_ref(),
    );
    Ok(response.content.unwrap_or_default())
}

pub async fn run_now(app: &AppHandle, state: &AppState, id: &str) -> AppResult<String> {
    let task = load(app)?
        .into_iter()
        .find(|task| task.id == id)
        .ok_or_else(|| AppError::Validation("tâche introuvable".to_string()))?;
    let result = execute(app, state, &task).await;
    let _guard = state.task_lock.lock().unwrap_or_else(|error| error.into_inner());
    let mut tasks = load(app)?;
    if let Some(saved) = tasks.iter_mut().find(|item| item.id == id) {
        saved.last_run_ms = Some(now_ms());
        match &result {
            Ok(content) => {
                saved.last_result = Some(content.clone());
                saved.last_error = None;
            }
            Err(error) => {
                saved.last_error = Some(error.to_string());
            }
        }
    }
    save_all(app, &tasks)?;
    result
}

pub async fn scheduler(app: AppHandle) {
    loop {
        tokio::time::sleep(Duration::from_secs(15)).await;
        let now = now_ms();
        let due: Vec<String> = load(&app)
            .unwrap_or_default()
            .into_iter()
            .filter(|task| task.enabled && task.run_at_ms <= now)
            .map(|task| task.id)
            .collect();
        for id in due {
            let state = app.state::<AppState>();
            let _ = run_now(&app, &state, &id).await;
            let _guard = state.task_lock.lock().unwrap_or_else(|error| error.into_inner());
            if let Ok(mut tasks) = load(&app) {
                if let Some(task) = tasks.iter_mut().find(|task| task.id == id) {
                    if let Some(minutes) = task.repeat_minutes.filter(|value| *value > 0) {
                        task.run_at_ms = now_ms() + minutes * 60_000;
                    } else {
                        task.enabled = false;
                    }
                }
                let _ = save_all(&app, &tasks);
            }
        }
    }
}
