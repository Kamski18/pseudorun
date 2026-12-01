#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod console;
mod editor;
mod expr;
mod interp;
mod panel;
mod prog;
mod theme;

/// Without this the process stays DPI-unaware on Windows: Windows virtualizes
/// the window while egui still renders at the monitor scale, clipping the UI.
#[cfg(windows)]
fn enable_dpi_awareness() {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn SetProcessDpiAwarenessContext(context: isize) -> i32;
        fn SetProcessDPIAware() -> i32;
    }
    const PER_MONITOR_AWARE_V2: isize = -4;
    unsafe {
        if SetProcessDpiAwarenessContext(PER_MONITOR_AWARE_V2) == 0 {
            SetProcessDPIAware();
        }
    }
}

#[cfg(not(windows))]
fn enable_dpi_awareness() {}

fn main() -> eframe::Result<()> {
    enable_dpi_awareness();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 720.0])
            .with_min_inner_size([940.0, 600.0])
            .with_title("PseudoRun"),
        ..Default::default()
    };
    eframe::run_native(
        "PseudoRun",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}
