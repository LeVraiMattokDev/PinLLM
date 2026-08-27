use tauri::AppHandle;

use crate::error::AppResult;
use crate::soul::{self, Soul};

#[tauri::command]
pub fn get_soul(app: AppHandle) -> AppResult<Soul> {
    soul::load(&app)
}

#[tauri::command]
pub fn save_soul(app: AppHandle, chat: String, work: String) -> AppResult<()> {
    soul::save(&app, &Soul { chat, work })
}
