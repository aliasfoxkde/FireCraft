use super::{dialog_footer_rule, dialog_header, primary_button};
use crate::app::FireCraft;
use eframe::egui::{self, Color32, RichText, Vec2};

pub fn update_dialog(app: &mut FireCraft) {
    if !app.show_update_dialog {
        return;
    }
    let mut open = app.show_update_dialog;
    let mut close_now = false;
    let p = app.palette;
    let center = app.ctx.content_rect().center();
    egui::Window::new("Check for Updates")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(470.0)
        .default_pos(center - Vec2::new(235.0, 130.0))
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Check for Updates",
                "FireCraft can check GitHub Releases for a newer build.",
            );
            ui.label(
                RichText::new(format!("FireCraft v{}", env!("CARGO_PKG_VERSION")))
                    .strong()
                    .color(p.accent),
            );
            ui.add_space(6.0);
            ui.label(&app.update_status);
            if let Some(tag) = &app.update_latest_version {
                ui.label(
                    RichText::new(format!("Latest GitHub Release: {tag}"))
                        .small()
                        .color(p.text_dim),
                );
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if primary_button(ui, p, "Check Now") {
                    app.check_for_updates();
                }
                if ui.button("Open Releases Page").clicked() {
                    app.open_update_release_page();
                }
            });
            dialog_footer_rule(ui, p);
            ui.horizontal(|ui| {
                if ui.button("Copy Version Info").clicked() {
                    app.ctx.copy_text(format!(
                        "FireCraft v{} ({})",
                        env!("CARGO_PKG_VERSION"),
                        std::env::consts::OS
                    ));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_button(ui, p, "Close") {
                        close_now = true;
                    }
                });
            });
        });
    app.show_update_dialog = open && !close_now;
}

pub fn about_dialog(app: &mut FireCraft) {
    if !app.show_about_dialog {
        return;
    }
    let mut open = app.show_about_dialog;
    let mut close_now = false;
    let p = app.palette;
    let center = app.ctx.content_rect().center();
    egui::Window::new("About FireCraft")
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .movable(true)
        .default_width(610.0)
        .min_width(520.0)
        .default_height(440.0)
        .min_height(360.0)
        .default_pos(center - Vec2::new(305.0, 230.0))
        .show(&app.ctx.clone(), |ui| {
            ui.horizontal(|ui| {
                if let Some(tex) = &app.logo_tex {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(64.0), egui::Sense::hover());
                    ui.painter().image(
                        tex.id(),
                        rect,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("FireCraft")
                            .size(22.0)
                            .strong()
                            .color(p.text),
                    );
                    let os_label = if std::env::consts::OS.is_empty() {
                        "web"
                    } else {
                        std::env::consts::OS
                    };
                    ui.label(
                        RichText::new(format!(
                            "{} · v{} · {}",
                            crate::product_copy::ABOUT_VERSION_LABEL,
                            env!("CARGO_PKG_VERSION"),
                            os_label
                        ))
                        .small()
                        .color(p.accent),
                    );
                    ui.label(
                        RichText::new("Hybrid vector, bitmap, and web graphics editor")
                            .small()
                            .color(p.text_dim),
                    );
                });
            });
            ui.add_space(8.0);
            let (rule, _) = ui.allocate_exact_size(
                Vec2::new(ui.available_width(), 1.0),
                egui::Sense::hover(),
            );
            ui.painter().rect_filled(rule, 0.0, p.stroke);
            ui.add_space(8.0);

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .max_height(280.0)
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("A clean-room reimagining of Adobe Fireworks CS6, built for modern displays, larger documents, and cross-application workflows.")
                            .color(p.text),
                    );
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.hyperlink_to("Project Wiki", "https://github.com/aliasfoxkde/FireCraft/wiki");
                        ui.label(RichText::new("·").color(p.text_dim));
                        ui.hyperlink_to(
                            "Source & Releases",
                            "https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment",
                        );
                    });
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("WORKFLOW SHORTCUTS")
                            .small()
                            .strong()
                            .color(p.accent),
                    );
                    ui.add_space(2.0);
                    egui::Grid::new("about_shortcuts_grid")
                        .num_columns(2)
                        .spacing([20.0, 4.0])
                        .striped(true)
                        .show(ui, |ui| {
                            for (k, d) in [
                                ("V  A  Q  U  P  T  B  E  G  I", "Core CS6 tool switches"),
                                ("Tab / F4", "Full-screen canvas; Shift+Tab toggles right dock"),
                                ("Ctrl+0 / Ctrl+1 / Ctrl+2", "Fit, 100%, and 200% zoom"),
                                ("Ctrl+F", "Find & Replace (text, names, fills, strokes, any color)"),
                                ("Ctrl+Shift+F", "God-view infinite canvas"),
                                ("Ctrl+G / Ctrl+Shift+G", "Group / ungroup selection"),
                                ("F2 / F5 / F6", "Layers / Pages / Optimize panels"),
                                ("Ctrl+K / Ctrl+P", "Command palette"),
                                ("Space / middle-drag / Alt+wheel", "Pan without changing tools"),
                            ] {
                                ui.label(RichText::new(k).monospace().color(p.selection));
                                ui.label(RichText::new(d).color(p.text));
                                ui.end_row();
                            }
                        });
                });

            dialog_footer_rule(ui, p);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Built with Rust + egui · No Adobe code used")
                        .small()
                        .color(p.text_dim),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_button(ui, p, "Close") {
                        close_now = true;
                    }
                });
            });
        });
    app.show_about_dialog = open && !close_now;
}
