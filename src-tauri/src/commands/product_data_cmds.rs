use tauri::AppHandle;

use crate::error::AppResult;
use crate::product_data::{self, ProductData};

#[tauri::command]
pub fn get_product_data(app: AppHandle) -> AppResult<ProductData> {
    product_data::load(&app)
}

#[tauri::command]
pub fn save_product_data(app: AppHandle, data: ProductData) -> AppResult<()> {
    product_data::save(&app, &data)
}
