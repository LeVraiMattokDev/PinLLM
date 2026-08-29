use tauri::AppHandle;

use crate::data_management;
use crate::error::AppResult;

#[tauri::command]
pub fn export_user_data(app: AppHandle) -> AppResult<String> {
    data_management::export(&app)
}

#[tauri::command]
pub fn import_user_data(app: AppHandle, payload: String) -> AppResult<()> {
    data_management::import(&app, &payload)
}

#[tauri::command]
pub fn clear_user_data(app: AppHandle) -> AppResult<()> {
    data_management::clear(&app)
}
