use tauri::State;

use crate::error::AppResult;
use crate::state::AppState;
use crate::tokrouter::{self, TokRouterEntitlements};

#[tauri::command]
pub async fn get_tokrouter_entitlements(state: State<'_, AppState>) -> AppResult<TokRouterEntitlements> {
    tokrouter::fetch(&state.http_client).await
}
