use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;
use tauri::ipc::Channel;
use tauri_plugin_updater::Update;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "event", content = "data")]
pub enum UpdateDownloadEvent {
    #[serde(rename_all = "camelCase")]
    Started {
        content_length: Option<u64>,
    },
    #[serde(rename_all = "camelCase")]
    Progress {
        chunk_length: usize,
    },
    Finished,
}

#[derive(Default)]
pub struct UpdateInstallerStore {
    staged: Mutex<HashMap<String, PathBuf>>,
}

impl UpdateInstallerStore {
    pub fn insert(&self, path: PathBuf) -> String {
        let staging_id = Uuid::new_v4().to_string();
        self.staged
            .lock()
            .expect("update installer staging state poisoned")
            .insert(staging_id.clone(), path);
        staging_id
    }

    pub fn launch(&self, staging_id: &str) -> Result<(), String> {
        let path = self
            .staged
            .lock()
            .map_err(|_| "更新安装暂存状态不可用".to_string())?
            .get(staging_id)
            .cloned()
            .ok_or_else(|| "找不到已下载的更新安装程序，请重新下载更新。".to_string())?;

        launch_installer(&path)
    }

    pub fn discard(&self, staging_id: &str) -> Result<(), String> {
        let path = self
            .staged
            .lock()
            .map_err(|_| "更新安装暂存状态不可用".to_string())?
            .remove(staging_id);

        if let Some(path) = path {
            remove_staging_file(&path);
        }

        Ok(())
    }
}

pub async fn download_to_staging(
    update: &Update,
    on_event: Channel<UpdateDownloadEvent>,
) -> Result<PathBuf, String> {
    let mut first_chunk = true;
    let bytes = update
        .download(
            |chunk_length, content_length| {
                if first_chunk {
                    first_chunk = false;
                    let _ = on_event.send(UpdateDownloadEvent::Started { content_length });
                }
                let _ = on_event.send(UpdateDownloadEvent::Progress { chunk_length });
            },
            || {
                let _ = on_event.send(UpdateDownloadEvent::Finished);
            },
        )
        .await
        .map_err(|error| format!("下载或校验更新失败：{error}"))?;

    write_staged_installer(&update.version, &bytes)
}

fn write_staged_installer(version: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let staging_dir = std::env::temp_dir().join(format!(
        "windows-translator-update-{version}-{}",
        Uuid::new_v4()
    ));
    std::fs::create_dir_all(&staging_dir)
        .map_err(|error| format!("无法创建更新安装临时目录：{error}"))?;

    let path = staging_dir.join(format!("windows-translator-setup-{version}-x64.exe"));
    if let Err(error) = std::fs::write(&path, bytes) {
        let _ = std::fs::remove_dir_all(&staging_dir);
        return Err(format!("无法写入更新安装程序：{error}"));
    }

    Ok(path)
}

fn remove_staging_file(path: &Path) {
    let parent = path.parent();
    let is_staging_dir = parent
        .and_then(|parent| parent.file_name())
        .and_then(|name| name.to_str())
        .map(|name| name.starts_with("windows-translator-update-"))
        .unwrap_or(false);

    if is_staging_dir {
        if let Some(parent) = parent {
            let _ = std::fs::remove_dir_all(parent);
            return;
        }
    }

    let _ = std::fs::remove_file(path);
}

#[cfg(windows)]
fn launch_installer(path: &Path) -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::{
        w,
        Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOW},
    };

    fn wide(value: &OsStr) -> Vec<u16> {
        value.encode_wide().chain(std::iter::once(0)).collect()
    }

    let file = wide(path.as_os_str());
    let parameters = wide(OsStr::new("/UPDATE"));
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            w!("open"),
            file.as_ptr(),
            parameters.as_ptr(),
            std::ptr::null(),
            SW_SHOW,
        )
    };

    if (result as isize) <= 32 {
        Err("无法打开更新安装程序".to_string())
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
fn launch_installer(_: &Path) -> Result<(), String> {
    Err("更新安装仅在 Windows 中可用".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn download_event_matches_frontend_payload_shape() {
        assert_eq!(
            serde_json::to_value(UpdateDownloadEvent::Started {
                content_length: Some(42)
            })
            .unwrap(),
            serde_json::json!({"event": "Started", "data": {"contentLength": 42}})
        );
        assert_eq!(
            serde_json::to_value(UpdateDownloadEvent::Progress { chunk_length: 128 }).unwrap(),
            serde_json::json!({"event": "Progress", "data": {"chunkLength": 128}})
        );
        assert_eq!(
            serde_json::to_value(UpdateDownloadEvent::Finished).unwrap(),
            serde_json::json!({"event": "Finished"})
        );
    }

    #[test]
    fn stores_and_discards_staged_installer() {
        let path = write_staged_installer("9.9.9", b"not-a-real-installer").unwrap();
        let staging_dir = path.parent().unwrap().to_path_buf();
        let store = UpdateInstallerStore::default();
        let staging_id = store.insert(path.clone());

        assert!(path.exists());
        assert_eq!(store.staged.lock().unwrap().get(&staging_id), Some(&path));

        store.discard(&staging_id).unwrap();
        assert!(!path.exists());
        assert!(!staging_dir.exists());
        assert!(store.discard(&staging_id).is_ok());
    }
}
