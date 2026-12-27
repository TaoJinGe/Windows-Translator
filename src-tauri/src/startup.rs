use std::ffi::OsStr;

use crate::config::app_config::AppSettings;

pub const AUTOSTART_ARG: &str = "--autostart";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchSource {
    Autostart,
    Manual,
}

pub fn launch_source() -> LaunchSource {
    launch_source_from_args(std::env::args_os())
}

fn launch_source_from_args<I, S>(args: I) -> LaunchSource
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    if args
        .into_iter()
        .skip(1)
        .any(|arg| arg.as_ref() == OsStr::new(AUTOSTART_ARG))
    {
        LaunchSource::Autostart
    } else {
        LaunchSource::Manual
    }
}

pub fn should_show_main_window(settings: &AppSettings, source: LaunchSource) -> bool {
    if !settings.silent_startup {
        return true;
    }

    source == LaunchSource::Manual && settings.show_main_window_on_manual_launch
}

pub fn autostart_enabled(settings: &AppSettings) -> bool {
    settings.launch_at_startup
}

#[cfg(test)]
mod tests {
    use super::{
        autostart_enabled, launch_source_from_args, should_show_main_window, LaunchSource,
    };
    use crate::config::app_config::AppSettings;

    #[test]
    fn detects_autostart_argument_and_ignores_program_path() {
        assert_eq!(
            launch_source_from_args(["translator.exe", "--autostart"]),
            LaunchSource::Autostart
        );
        assert_eq!(
            launch_source_from_args(["translator.exe", "--other"]),
            LaunchSource::Manual
        );
        assert_eq!(
            launch_source_from_args(["--autostart"]),
            LaunchSource::Manual
        );
    }

    #[test]
    fn non_silent_launch_shows_main_window_for_all_sources() {
        let settings = AppSettings::default();

        assert!(should_show_main_window(&settings, LaunchSource::Manual));
        assert!(should_show_main_window(&settings, LaunchSource::Autostart));
    }

    #[test]
    fn silent_manual_launch_respects_show_window_option() {
        let mut settings = AppSettings {
            silent_startup: true,
            ..AppSettings::default()
        };

        assert!(!should_show_main_window(&settings, LaunchSource::Manual));

        settings.show_main_window_on_manual_launch = true;
        assert!(should_show_main_window(&settings, LaunchSource::Manual));
    }

    #[test]
    fn silent_autostart_never_shows_main_window() {
        let settings = AppSettings {
            silent_startup: true,
            show_main_window_on_manual_launch: true,
            ..AppSettings::default()
        };

        assert!(!should_show_main_window(&settings, LaunchSource::Autostart));
    }

    #[test]
    fn autostart_follows_launch_at_startup_independently() {
        let mut settings = AppSettings {
            silent_startup: true,
            launch_at_startup: false,
            ..AppSettings::default()
        };
        assert!(!autostart_enabled(&settings));

        settings.silent_startup = false;
        assert!(!autostart_enabled(&settings));
        settings.launch_at_startup = true;
        assert!(autostart_enabled(&settings));

        settings.silent_startup = true;
        assert!(autostart_enabled(&settings));
    }
}
