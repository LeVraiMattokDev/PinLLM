use tauri::AppHandle;

use crate::error::AppResult;
use crate::state::AppState;
use crate::tasks::{self, ScheduledTask};

#[tauri::command]
pub fn list_tasks(app: AppHandle) -> AppResult<Vec<ScheduledTask>> {
    tasks::load(&app)
}

#[tauri::command]
pub fn save_task(app: AppHandle, state: tauri::State<'_, AppState>, task: ScheduledTask) -> AppResult<()> {
    tasks::upsert(&app, &state, task)
}

#[tauri::command]
pub fn delete_task(app: AppHandle, state: tauri::State<'_, AppState>, id: String) -> AppResult<()> {
    tasks::delete(&app, &state, &id)
}

#[tauri::command]
pub async fn run_task_now(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    id: String,
) -> AppResult<String> {
    tasks::run_now(&app, &state, &id).await
}
