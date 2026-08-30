use tauri::{AppHandle, State};

use crate::error::AppResult;
use crate::state::AppState;
use crate::tokrouter::{self, TokRouterEntitlements, TokRouterToolPermission};

#[tauri::command]
pub async fn get_tokrouter_entitlements(
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<TokRouterEntitlements> {
    tokrouter::fetch(&app, &state.http_client).await
}

#[tauri::command]
pub async fn get_tokrouter_tool_permission(
    state: State<'_, AppState>,
    action: String,
) -> AppResult<TokRouterToolPermission> {
    tokrouter::fetch_tool_permission(&state.http_client, &action).await
}
