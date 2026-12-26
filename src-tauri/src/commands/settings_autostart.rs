use tauri::AppHandle;

use crate::autostart;
use crate::config::app_config::AppSettings;
use crate::startup;

pub fn sync_launch_at_startup(
    app: &AppHandle,
    old_settings: &AppSettings,
    settings: &AppSettings,
) -> Result<(), String> {
    let old_enabled = startup::autostart_enabled(old_settings);
    let new_enabled = startup::autostart_enabled(settings);

    if old_enabled != new_enabled {
        autostart::sync(app, new_enabled)?;
    }

    Ok(())
}
