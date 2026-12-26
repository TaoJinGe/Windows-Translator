use tauri::ipc::Channel;
use tauri::{Manager, State};
use tauri_plugin_updater::Update;

use crate::update_installer::{download_to_staging, UpdateDownloadEvent, UpdateInstallerStore};

#[tauri::command]
pub async fn prepare_update_installer(
    webview: tauri::Webview,
    update_rid: u32,
    on_event: Channel<UpdateDownloadEvent>,
    store: State<'_, UpdateInstallerStore>,
) -> Result<String, String> {
    let update = webview
        .resources_table()
        .get::<Update>(update_rid)
        .map_err(|_| "找不到已检查的更新，请重新检查更新。".to_string())?;
    let path = download_to_staging(&update, on_event).await?;

    Ok(store.insert(path))
}

#[tauri::command]
pub fn launch_update_installer(
    store: State<'_, UpdateInstallerStore>,
    staging_id: String,
) -> Result<(), String> {
    store.launch(&staging_id)
}

#[tauri::command]
pub fn discard_update_installer(
    store: State<'_, UpdateInstallerStore>,
    staging_id: String,
) -> Result<(), String> {
    store.discard(&staging_id)
}
