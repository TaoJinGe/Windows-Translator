use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::update::{self, UpdateInfo};

#[tauri::command]
pub fn get_app_version() -> String {
    update::current_version().to_string()
}

#[tauri::command]
pub async fn check_for_updates(
    client: State<'_, reqwest::Client>,
) -> Result<UpdateInfo, String> {
    update::check_for_updates(&client).await
}

#[tauri::command]
pub fn open_release_page(app: AppHandle, url: String) -> Result<(), String> {
    update::validate_release_url(&url)?;
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|_| "无法打开发布页面".to_string())
}
