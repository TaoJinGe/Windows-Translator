use std::fs;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use tauri::AppHandle;

use crate::config::app_config::AppSettings;

use super::paths;

static SETTINGS_FILE_LOCK: Mutex<()> = Mutex::new(());

fn lock_settings_file() -> MutexGuard<'static, ()> {
    SETTINGS_FILE_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub fn read(app: &AppHandle) -> Result<AppSettings, String> {
    let path = paths::settings_path(app)?;
    read_from_path(&path)
}

fn read_from_path(path: &Path) -> Result<AppSettings, String> {
    let _guard = lock_settings_file();

    if !path.exists() {
        return Ok(AppSettings::default());
    }

    let content = fs::read_to_string(path).map_err(|_| "无法读取设置".to_string())?;
    let settings: AppSettings =
        serde_json::from_str(&content).map_err(|_| "设置文件格式无效".to_string())?;

    Ok(settings.normalize())
}

pub fn write(app: &AppHandle, settings: &AppSettings) -> Result<(), String> {
    let path = paths::settings_path(app)?;
    write_to_path(&path, settings)
}

pub fn write_window_position(app: &AppHandle, x: i32, y: i32) -> Result<(), String> {
    let path = paths::settings_path(app)?;
    write_window_position_to_path(&path, x, y)
}

pub fn write_window_size(app: &AppHandle, width: u32, height: u32) -> Result<(), String> {
    let path = paths::settings_path(app)?;
    write_window_size_to_path(&path, width, height)
}

fn write_window_position_to_path(path: &Path, x: i32, y: i32) -> Result<(), String> {
    let _guard = lock_settings_file();

    if !path.exists() {
        return Ok(());
    }

    let content = fs::read_to_string(&path).map_err(|_| "无法读取设置".to_string())?;
    let mut value: serde_json::Value =
        serde_json::from_str(&content).map_err(|_| "设置文件格式无效".to_string())?;

    value["windowPositionX"] = serde_json::json!(x);
    value["windowPositionY"] = serde_json::json!(y);

    let content = serde_json::to_string_pretty(&value).map_err(|_| "无法保存设置".to_string())?;

    fs::write(path, content).map_err(|_| "无法写入设置".to_string())
}

fn write_window_size_to_path(path: &Path, width: u32, height: u32) -> Result<(), String> {
    let _guard = lock_settings_file();

    if !path.exists() {
        return Ok(());
    }

    let content = fs::read_to_string(path).map_err(|_| "无法读取设置".to_string())?;
    let mut value: serde_json::Value =
        serde_json::from_str(&content).map_err(|_| "设置文件格式无效".to_string())?;

    value["windowWidth"] = serde_json::json!(width);
    value["windowHeight"] = serde_json::json!(height);

    let content = serde_json::to_string_pretty(&value).map_err(|_| "无法保存设置".to_string())?;

    fs::write(path, content).map_err(|_| "无法写入设置".to_string())
}

fn write_to_path(path: &Path, settings: &AppSettings) -> Result<(), String> {
    let _guard = lock_settings_file();

    let content = serde_json::to_string_pretty(settings).map_err(|_| "无法保存设置".to_string())?;

    fs::write(path, content).map_err(|_| "无法写入设置".to_string())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::{
        read_from_path, write_to_path, write_window_position_to_path, write_window_size_to_path,
    };
    use crate::config::app_config::AppSettings;

    #[test]
    fn writes_and_reads_settings() {
        let path = test_path("settings-roundtrip.json");
        let settings = AppSettings {
            api_key: "test-key".to_string(),
            model: "test-model".to_string(),
            hotkey: "Ctrl+Alt+Y".to_string(),
            silent_startup: true,
            launch_at_startup: true,
            show_main_window_on_manual_launch: true,
            remember_window_size: true,
            window_width: Some(900),
            window_height: Some(640),
            ..AppSettings::default()
        };

        write_to_path(&path, &settings).unwrap();
        let saved = read_from_path(&path).unwrap();

        assert_eq!(saved.api_key, "test-key");
        assert_eq!(saved.model, "test-model");
        assert_eq!(saved.hotkey, "Ctrl+Alt+Y");
        assert!(saved.silent_startup);
        assert!(saved.launch_at_startup);
        assert!(saved.show_main_window_on_manual_launch);
        assert!(saved.remember_window_size);
        assert_eq!(saved.window_width, Some(900));
        assert_eq!(saved.window_height, Some(640));

        let _ = fs::remove_file(path);
    }

    #[test]
    fn missing_settings_file_returns_defaults() {
        let path = test_path("settings-missing.json");
        let settings = read_from_path(&path).unwrap();

        assert_eq!(settings.hotkey, AppSettings::default().hotkey);
        assert_eq!(settings.model, AppSettings::default().model);
    }

    #[test]
    fn legacy_settings_get_startup_defaults() {
        let path = test_path("settings-legacy-startup.json");
        fs::write(
            &path,
            r#"{"settingsVersion":2,"launchAtStartup":true,"model":"legacy-model"}"#,
        )
        .unwrap();

        let settings = read_from_path(&path).unwrap();

        assert_eq!(settings.settings_version, 4);
        assert_eq!(settings.model, "legacy-model");
        assert!(settings.launch_at_startup);
        assert!(!settings.silent_startup);
        assert!(!settings.show_main_window_on_manual_launch);
        assert!(!settings.remember_window_size);
        assert_eq!(settings.window_width, None);
        assert_eq!(settings.window_height, None);

        let _ = fs::remove_file(path);
    }

    #[test]
    fn silent_startup_does_not_force_launch_at_startup() {
        let path = test_path("settings-silent-startup.json");
        fs::write(&path, r#"{"silentStartup":true,"launchAtStartup":false}"#).unwrap();

        let settings = read_from_path(&path).unwrap();

        assert!(settings.silent_startup);
        assert!(!settings.launch_at_startup);

        let _ = fs::remove_file(path);
    }

    #[test]
    fn window_position_update_preserves_other_settings() {
        let path = test_path("settings-window-position.json");
        let settings = AppSettings {
            always_on_top: true,
            remember_window_position: true,
            ..AppSettings::default()
        };

        write_to_path(&path, &settings).unwrap();
        write_window_position_to_path(&path, 120, 240).unwrap();

        let content = fs::read_to_string(&path).unwrap();
        let saved: serde_json::Value = serde_json::from_str(&content).unwrap();

        assert_eq!(saved["alwaysOnTop"], true);
        assert_eq!(saved["rememberWindowPosition"], true);
        assert_eq!(saved["windowPositionX"], 120);
        assert_eq!(saved["windowPositionY"], 240);

        let _ = fs::remove_file(path);
    }

    #[test]
    fn window_size_update_preserves_other_settings() {
        let path = test_path("settings-window-size.json");
        let settings = AppSettings {
            remember_window_position: true,
            remember_window_size: true,
            window_position_x: Some(12),
            window_position_y: Some(34),
            api_key: "keep-me".to_string(),
            ..AppSettings::default()
        };

        write_to_path(&path, &settings).unwrap();
        write_window_size_to_path(&path, 880, 620).unwrap();

        let content = fs::read_to_string(&path).unwrap();
        let saved: serde_json::Value = serde_json::from_str(&content).unwrap();

        assert_eq!(saved["apiKey"], "keep-me");
        assert_eq!(saved["rememberWindowPosition"], true);
        assert_eq!(saved["rememberWindowSize"], true);
        assert_eq!(saved["windowPositionX"], 12);
        assert_eq!(saved["windowPositionY"], 34);
        assert_eq!(saved["windowWidth"], 880);
        assert_eq!(saved["windowHeight"], 620);

        let _ = fs::remove_file(path);
    }

    fn test_path(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();

        std::env::temp_dir().join(format!("windows-translator-{nanos}-{name}"))
    }
}
