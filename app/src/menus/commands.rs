//! Commands menu implementation.

use super::*;

pub fn commands_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    if nav.row(ui, p, true, "Manage Saved Commands…", "") {
        app.show_commands_dialog = true;
    }
    if nav.row(ui, p, true, "Manage Extensions…", "") {
        app.show_bottom_inspector = true;
        app.bottom_collapsed = false;
        app.bottom_tab = 2;
    }
    // The user's real saved commands, runnable from the menu.
    for name in app.saved_commands.clone() {
        if nav.row(ui, p, true, &name, "") {
            app.execute_saved_command(&name);
        }
    }
    // These rows run the exact same catalog commands as MCP/CLI, so the GUI and
    // automation cannot drift apart.
    nav.submenu(ui, p, app.frames as u64, "Document", |ui, nav| {
        for (id, label) in [
            ("document.new", "New Document"),
            ("document.fitCanvas", "Fit Canvas to Objects"),
            ("document.rotateCanvas90", "Rotate Canvas 90° CW"),
            ("document.toggleTransparent", "Toggle Transparent Canvas"),
            ("document.addThirdsGuides", "Add Rule-of-Thirds Guides"),
        ] {
            if nav.row(ui, p, true, label, "") {
                app.status = match crate::mcp::execute_catalog_command(app, id) {
                    Ok(message) => message,
                    Err(error) => error,
                };
            }
        }
        nav.separator(ui, p);
        if nav.row(ui, p, true, "Center Selection on Canvas", "") {
            app.align_selected_to_canvas("center_x");
            app.align_selected_to_canvas("center_y");
        }
        if nav.row(ui, p, true, "Distribute 3×3 Guides", "") {
            app.command_add_thirds_guides();
        }
    });
    if nav.row(
        ui,
        p,
        true,
        "Repeat Last Command / Replay Steps",
        "Ctrl+Shift+Y",
    ) {
        crate::commands::CommandRegistry::run(app, "commands.repeatLast");
    }
    nav.submenu(ui, p, app.frames as u64, "Creative", |ui, nav| {
        if nav.row(ui, p, true, "Add Picture Frame", "") {
            app.command_add_picture_frame();
        }
        if nav.row(ui, p, true, "Add Drop Shadow Card", "") {
            app.command_add_shadow_card();
        }
        if nav.row(ui, p, true, "Convert to Grayscale", "") {
            app.apply_color_command("grayscale");
        }
        if nav.row(ui, p, true, "Convert to Sepia Tone", "") {
            app.apply_color_command("sepia");
        }
    });
    nav.separator(ui, p);
    nav.submenu(ui, p, app.frames as u64, "Web", |ui, nav| {
        if nav.row(ui, p, true, "Create Slice from Selection", "") {
            app.create_slice_from_selection();
        }
    });
    nav.separator(ui, p);
    if nav.row(ui, p, true, "Command Palette…", "Ctrl+K") {
        app.show_command_palette = true;
    }
    if nav.row(ui, p, true, "MCP & Headless CLI Console…", "") {
        app.show_mcp_dialog = true;
    }
    nav.submenu(ui, p, app.frames as u64, "Gradient Presets", |ui, nav| {
        for (name, preset) in crate::doc::GradientFill::presets() {
            if nav.row(ui, p, true, name, "") {
                app.set_selected_gradient(Some(preset));
            }
        }
    });
}
