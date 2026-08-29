use std::collections::HashMap;

use tauri::{AppHandle, State};

use crate::error::AppResult;
use crate::plugins::{self, PluginExecutionResult, PluginToolInfo};
use crate::state::AppState;

#[tauri::command]
pub fn list_plugin_tools(app: AppHandle) -> AppResult<Vec<PluginToolInfo>> {
    plugins::list(&app)
}

#[tauri::command]
pub async fn execute_plugin_tool(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
    args: HashMap<String, serde_json::Value>,
) -> AppResult<PluginExecutionResult> {
    super::require_license(&state)?;
    plugins::execute(&app, &name, args).await
}

#[tauri::command]
pub fn open_plugins_directory(app: AppHandle) -> AppResult<()> {
    open::that(plugins::dir(&app)?)
        .map_err(|error| crate::error::AppError::Io(std::io::Error::other(error)))?;
    Ok(())
}
