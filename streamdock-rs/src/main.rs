#![windows_subsystem = "windows"]

mod adblock;
mod app;
mod crash_log;
mod db;
mod instance;
mod models;
mod services;
mod theme;
mod ui_browser;
mod ui_home;
mod ui_icons;
mod ui_settings;
mod updater;
mod webview;

use app::StreamDockApp;
use crash_log::CrashLogService;
use instance::{focus_existing_instance, SingleInstanceGuard};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};

fn main() {
    CrashLogService::install_panic_hook();
    let logger = CrashLogService::shared();

    let _instance_guard = match SingleInstanceGuard::acquire_default() {
        Ok(Some(guard)) => guard,
        Ok(None) => {
            focus_existing_instance();
            return;
        }
        Err(err) => {
            logger.record_error(
                "Startup.SingleInstance",
                &format!("Failed creating single-instance mutex: {err}"),
                None,
                None,
            );
            SingleInstanceGuard::empty()
        }
    };

    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("StreamDock")
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([720.0, 520.0]),
        ..Default::default()
    };

    if let Err(err) = eframe::run_native(
        "StreamDock",
        native_options,
        Box::new(|cc| Ok(Box::new(StreamDockApp::new(cc)))),
    ) {
        logger.record_crash(
            "Startup.RunNative",
            &format!("eframe::run_native exited with error: {err}"),
            Some("EframeError"),
            None,
        );
    }
}
