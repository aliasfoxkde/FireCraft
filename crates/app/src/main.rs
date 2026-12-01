//! `firecraft` — the desktop shell entry point. The wasm face of this
//! crate is the library (consumed by `firecraft-web`); the binary is
//! native-only.
//!
//! The animated startup splash is rendered by the initialized eframe app
//! (`shell::welcome_overlay`), so input, fonts, textures, and the native
//! viewport all use the real application lifecycle.

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    run_native_app()
}

#[cfg(target_arch = "wasm32")]
fn main() {}

/// Run the main eframe application.
#[cfg(not(target_arch = "wasm32"))]
fn run_native_app() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_title("FireCraft"),
        ..eframe::NativeOptions::default()
    };
    eframe::run_native(
        "FireCraft",
        options,
        Box::new(|_cc| Ok(Box::new(app::shell::Shell::new(_cc)))),
    )
}
