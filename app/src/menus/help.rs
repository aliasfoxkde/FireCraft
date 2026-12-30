//! Help menu implementation.

use super::*;
use egui::RichText;

pub fn help_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    ui.label(RichText::new("LEARN").small().strong().color(p.text_dim));
    if nav.row(ui, p, true, "FireCraft Help & Keyboard Shortcuts…", "F1") {
        app.open_shortcuts_dialog();
    }
    if nav.row(ui, p, true, "Welcome Screen…", "") {
        app.show_welcome = true;
    }
    if nav.row(ui, p, true, "Load FireCraft Demo", "") {
        app.load_demo_showcase();
    }
    if nav.row(ui, p, true, "Review UI Components…", "") {
        app.component_catalog_mode = true;
        app.active_menu = None;
    }
    ui.separator();
    ui.label(
        RichText::new("SUPPORT & TOOLS")
            .small()
            .strong()
            .color(p.text_dim),
    );
    if nav.row(ui, p, true, "FireCraft Support Center…", "") {
        app.show_support_ticket_dialog = true;
    }
    if nav.row(ui, p, true, "FireCraft Exchange (MCP / CLI)…", "") {
        app.show_mcp_dialog = true;
    }
    if nav.row(ui, p, true, "Manage Extensions…", "") {
        app.show_bottom_inspector = true;
        app.bottom_collapsed = false;
        app.bottom_tab = 2;
    }
    ui.separator();
    ui.label(RichText::new("RELEASE").small().strong().color(p.text_dim));
    if nav.row(ui, p, true, "About FireCraft…", "") {
        app.show_about_dialog = true;
    }
    if nav.row(ui, p, true, "Check for Updates…", "") {
        app.show_update_dialog = true;
        app.check_for_updates();
    }
}

#[cfg(test)]
mod tests {
    use super::super::menu_bar::MENU_TITLES;
    use super::*;
    use egui::RichText;

    #[test]
    fn header_compacts_before_its_controls_can_clip_the_cs6_menus() {
        assert!(is_compact_header(960.0));
        assert!(is_compact_header(800.0));
        assert!(!is_compact_header(1220.0));
        assert!(!is_compact_header(1360.0));
        assert_eq!(MENU_TITLES.len(), 10);
        assert_eq!(MENU_TITLES.last().map(|menu| menu.0), Some("Help"));
    }

    #[test]
    fn release_menu_marks_v0_4_9_as_current_stable() {
        assert_eq!(
            RELEASE_COMPARE_LINKS,
            [
                ("v0.4.9", "Current stable release"),
                ("v0.4.8", "Previous release"),
                ("v0.4.7", "Prior release"),
                ("v0.4.6", "Legacy baseline"),
            ],
        );
    }

    #[test]
    fn dispatch_runs_the_registered_command() {
        let mut app = FireCraft::new(None);
        let before = app.show_grid;
        dispatch(&mut app, "view.toggleGrid");
        assert_eq!(app.show_grid, !before);
    }

    #[test]
    fn dispatch_reports_an_unknown_command_in_the_status_line() {
        let mut app = FireCraft::new(None);
        crate::commands::CommandRegistry::run(&mut app, "not.aCommand");
        assert!(app.status.contains("Unknown command"));
    }
}
