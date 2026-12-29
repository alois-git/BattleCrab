// Release builds do not open a console window next to the launcher. Debug builds keep it
// for the logs.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod assets;
mod chrome;
mod config;
mod install;
mod instance;
mod launch;
mod liquid;
mod progress;
mod relocate;
mod theme;

use app::LauncherApp;

fn main() -> eframe::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "launcher=info".into()),
        )
        .init();

    // Two launchers racing each other over one install directory would corrupt it,
    // so only the first instance runs. The lock is held for the whole of `main`
    // and the OS releases it however the process ends.
    let Some(_instance_lock) = instance::acquire() else {
        // A silent exit would read as "the launcher is broken" to whoever
        // double-clicked; say why nothing opened.
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Info)
            .set_title("BattleCrab Launcher")
            .set_description("The launcher is already running — check your taskbar.")
            .show();
        return Ok(());
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(app::WINDOW_SIZE)
            .with_icon(assets::window_icon())
            // Without the title bar of the system, the panels and round corners have no
            // frame around them. `app::title_bar` therefore handles moving, minimising and
            // closing the window.
            .with_decorations(false)
            .with_transparent(true)
            // A launcher has one composition; resizing only stretches empty space,
            // and a fixed size avoids hand-rolling resize handles on an undecorated
            // window.
            .with_resizable(false),
        // The default DX12 swapchain has no alpha, which is what turned the
        // "transparent" corners white. See `chrome.rs`.
        wgpu_options: chrome::wgpu_options(),
        ..Default::default()
    };

    eframe::run_native(
        "BattleCrab Launcher",
        options,
        Box::new(|cc| Ok(Box::new(LauncherApp::new(cc)))),
    )
}
