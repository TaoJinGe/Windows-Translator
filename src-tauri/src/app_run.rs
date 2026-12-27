use crate::{
    app_clipboard_plugin, app_global_shortcut_plugin, app_setup, app_state, app_updater_plugin,
    app_window_event, commands, update_installer,
    window::{window_position_memory, window_size_memory},
};

pub fn run() {
    let builder = tauri::Builder::default();
    let builder = app_state::manage_http_client(builder);
    let builder = builder.manage(update_installer::UpdateInstallerStore::default());
    let builder = app_clipboard_plugin::install_clipboard_plugin(builder);
    let builder = app_global_shortcut_plugin::install_global_shortcut_plugin(builder);
    let builder = app_updater_plugin::install_updater_plugin(builder);

    let app = builder
        .setup(app_setup::setup_app)
        .on_window_event(app_window_event::handle_window_event)
        .invoke_handler(commands::handlers())
        .build(tauri::generate_context!())
        .expect("failed to run app");

    app.run(|app_handle, event| {
        if let tauri::RunEvent::Exit = event {
            window_position_memory::remember_main_window_position(app_handle);
            window_size_memory::remember_main_window_size(app_handle);
        }
    });
}
