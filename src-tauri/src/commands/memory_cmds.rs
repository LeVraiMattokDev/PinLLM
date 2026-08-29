use tauri::AppHandle;

use crate::error::AppResult;
use crate::memory;

#[tauri::command]
pub fn get_memory(app: AppHandle) -> AppResult<String> {
    memory::load(&app)
}

#[tauri::command]
pub fn save_memory(app: AppHandle, content: String) -> AppResult<()> {
    memory::save(&app, &content)
}
