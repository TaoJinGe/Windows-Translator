use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::OnceLock;
use std::time::Duration;

use tauri::{AppHandle, Manager, PhysicalSize, Size, WebviewWindow, Window, WindowEvent};

use crate::config::app_config::AppSettings;
use crate::storage::settings_store;

const RESIZE_SAVE_DELAY: Duration = Duration::from_millis(300);
static RESIZE_SAVE_SENDER: OnceLock<Sender<(AppHandle, u32, u32)>> = OnceLock::new();

pub fn apply_saved_webview_size(window: &WebviewWindow, settings: &AppSettings) {
    if !settings.remember_window_size {
        return;
    }

    let (Some(width), Some(height)) = (settings.window_width, settings.window_height) else {
        return;
    };

    if !is_valid_size(width, height) {
        return;
    }

    let _ = window.set_size(Size::Physical(PhysicalSize { width, height }));
}

pub fn handle_window_resized(window: &Window, event: &WindowEvent) {
    let WindowEvent::Resized(size) = event else {
        return;
    };

    if !is_valid_size(size.width, size.height) || window.is_minimized().unwrap_or(false) {
        return;
    }

    schedule_size_save(window.app_handle().clone(), size.width, size.height);
}

pub fn remember_current_size(window: &Window) {
    let app = window.app_handle();
    let Ok(settings) = settings_store::read(app) else {
        return;
    };

    if !settings.remember_window_size || window.is_minimized().unwrap_or(false) {
        return;
    }

    let Ok(size) = window.inner_size() else {
        return;
    };

    persist_if_changed(app, &settings, size);
}

pub fn remember_main_window_size(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let Ok(settings) = settings_store::read(app) else {
            return;
        };

        if !settings.remember_window_size || window.is_minimized().unwrap_or(false) {
            return;
        }

        let Ok(size) = window.inner_size() else {
            return;
        };

        persist_if_changed(app, &settings, size);
    }
}

fn schedule_size_save(app: AppHandle, width: u32, height: u32) {
    let sender = RESIZE_SAVE_SENDER.get_or_init(|| {
        let (sender, receiver) = mpsc::channel::<(AppHandle, u32, u32)>();
        let _ = std::thread::Builder::new()
            .name("window-size-save".to_string())
            .spawn(move || run_debounced_save(receiver));
        sender
    });

    let _ = sender.send((app, width, height));
}

fn run_debounced_save(receiver: Receiver<(AppHandle, u32, u32)>) {
    let mut pending: Option<(AppHandle, u32, u32)> = None;

    loop {
        if let Some((app, width, height)) = pending.take() {
            match receiver.recv_timeout(RESIZE_SAVE_DELAY) {
                Ok(next) => pending = Some(next),
                Err(RecvTimeoutError::Timeout) => persist_scheduled_size(&app, width, height),
                Err(RecvTimeoutError::Disconnected) => {
                    persist_scheduled_size(&app, width, height);
                    break;
                }
            }
        } else {
            match receiver.recv() {
                Ok(next) => pending = Some(next),
                Err(_) => break,
            }
        }
    }
}

fn persist_scheduled_size(app: &AppHandle, width: u32, height: u32) {
    let Ok(settings) = settings_store::read(app) else {
        return;
    };

    if !is_valid_size(width, height) {
        return;
    }

    persist_if_changed(app, &settings, PhysicalSize { width, height });
}

fn persist_if_changed(app: &AppHandle, settings: &AppSettings, size: PhysicalSize<u32>) -> bool {
    if !settings.remember_window_size || !is_valid_size(size.width, size.height) {
        return false;
    }

    if settings.window_width == Some(size.width) && settings.window_height == Some(size.height) {
        return false;
    }

    settings_store::write_window_size(app, size.width, size.height).is_ok()
}

fn is_valid_size(width: u32, height: u32) -> bool {
    width > 0 && height > 0
}

#[cfg(test)]
mod tests {
    use super::is_valid_size;

    #[test]
    fn rejects_zero_window_size() {
        assert!(!is_valid_size(0, 480));
        assert!(!is_valid_size(520, 0));
        assert!(!is_valid_size(0, 0));
        assert!(is_valid_size(520, 480));
    }
}
