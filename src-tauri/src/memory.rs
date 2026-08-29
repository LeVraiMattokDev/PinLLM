use std::path::PathBuf;

use tauri::{AppHandle, Manager};

use crate::error::{AppError, AppResult};

fn path(app: &AppHandle) -> AppResult<PathBuf> {
    let dir = app.path().app_data_dir().map_err(|error| AppError::InvalidPath(error.to_string()))?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join("memory.md"))
}

pub fn load(app: &AppHandle) -> AppResult<String> {
    let path = path(app)?;
    if !path.exists() {
        return Ok(String::new());
    }
    Ok(std::fs::read_to_string(path)?)
}

pub fn save(app: &AppHandle, content: &str) -> AppResult<()> {
    let path = path(app)?;
    let temporary = path.with_extension("md.tmp");
    std::fs::write(&temporary, content)?;
    std::fs::rename(temporary, path)?;
    Ok(())
}
