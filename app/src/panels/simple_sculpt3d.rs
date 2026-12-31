//! User-initiated launcher for the standalone SimpleSculpt3D companion.

use crate::app::FireCraft;
use eframe::egui::{self, Color32, Vec2};

pub const EXTENSION_ID: &str = "core.simple-sculpt3d";
pub const COMPANION_URL: &str = "https://aliasfoxkde.github.io/sculptgl/";

pub fn show_window(ctx: &egui::Context, app: &mut FireCraft) {
    if !app.code_workspace.extension_enabled(EXTENSION_ID) {
        app.code_workspace.simple_sculpt3d_open = false;
        return;
    }
    if !app.code_workspace.simple_sculpt3d_open {
        return;
    }
    let screen = ctx.input(|input| input.viewport_rect());
    let mut open = app.code_workspace.simple_sculpt3d_open;
    egui::Window::new("SimpleSculpt3D")
        .id(egui::Id::unique("firecraft-simple-sculpt3d-launcher"))
        .open(&mut open)
        .default_pos(screen.center() - Vec2::new(260.0, 170.0))
        .default_size(Vec2::new(520.0, 340.0))
        .min_size(Vec2::new(320.0, 250.0))
        .max_size(Vec2::new(screen.width().max(320.0), screen.height().max(250.0)))
        .resizable(true)
        .show(ctx, |ui| {
            ui.heading("A small sculpting workspace");
            ui.label("Shape or paint a mesh, then share it with OxyBrush.");
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.colored_label(app.palette.accent, "1");
                ui.label("Sculpt or paint the starter mesh in the companion app.");
            });
            ui.horizontal(|ui| {
                ui.colored_label(app.palette.accent, "2");
                ui.label("Save an OxyBrush .oxb project or export OBJ, STL or colored PLY.");
            });
            ui.horizontal(|ui| {
                ui.colored_label(app.palette.accent, "3");
                ui.label("Open the saved project in OxyBrush or another mesh tool.");
            });
            ui.add_space(14.0);
            ui.hyperlink_to("Open SimpleSculpt3D in a new tab ↗", COMPANION_URL);
            ui.add_space(8.0);
            ui.small("This proof of concept runs as a separate Rust and WebAssembly app. Meshes are not FireCraft canvas objects; save or export them explicitly.");
            ui.add_space(10.0);
            ui.colored_label(
                Color32::from_rgb(151, 161, 178),
                "Bundled and enabled in a fresh profile. The companion opens only after you choose the launch link.",
            );
        });
    app.code_workspace.simple_sculpt3d_open = open;
}
