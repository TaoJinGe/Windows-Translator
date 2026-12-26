use tauri::AppHandle;

use crate::{startup, storage::settings_store};

#[tauri::command]
pub fn should_show_main_window_on_startup(app: AppHandle) -> bool {
    let settings = settings_store::read(&app).unwrap_or_default();
    startup::should_show_main_window(&settings, startup::launch_source())
}
