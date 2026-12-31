//! Canvas-first phone and tablet presentation using FireCraft's canonical app state.

use crate::app::{FileMode, FireCraft, PanelId};
use crate::{canvas, icons, panels};
use eframe::egui::{self, Align, Frame, Layout, RichText, Sense, Stroke, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewportClass {
    Phone,
    Tablet,
    Desktop,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orientation {
    Portrait,
    Landscape,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PresentationOverride {
    Auto,
    Phone,
    Tablet,
    Desktop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Destination {
    Tools,
    Properties,
    Panel(PanelId),
    More,
}
#[derive(Clone, Copy)]
struct State {
    mode: PresentationOverride,
    destination: Destination,
    more_panel: PanelId,
    menu_open: bool,
    notifications_open: bool,
    tool_chooser_open: bool,
    gestures_enabled: bool,
    edge_swipe_start: Option<egui::Pos2>,
    panel_handle_swipe_start: Option<egui::Pos2>,
}
impl Default for State {
    fn default() -> Self {
        Self {
            mode: PresentationOverride::Auto,
            destination: Destination::Tools,
            more_panel: PanelId::Align,
            menu_open: false,
            notifications_open: false,
            tool_chooser_open: false,
            gestures_enabled: true,
            edge_swipe_start: None,
            panel_handle_swipe_start: None,
        }
    }
}

pub fn classify(size: Vec2, touch: bool) -> (ViewportClass, Orientation) {
    let orientation = if size.x >= size.y {
        Orientation::Landscape
    } else {
        Orientation::Portrait
    };
    let short = size.x.min(size.y);
    let long = size.x.max(size.y);
    let class = if short <= 520.0 || size.x <= 700.0 {
        ViewportClass::Phone
    } else if touch && short <= 900.0 && long <= 1600.0 {
        ViewportClass::Tablet
    } else {
        ViewportClass::Desktop
    };
    (class, orientation)
}

fn resolve(
    size: Vec2,
    touch: bool,
    mode: PresentationOverride,
) -> (bool, ViewportClass, Orientation) {
    let (detected, orientation) = classify(size, touch);
    let class = match mode {
        PresentationOverride::Auto => detected,
        PresentationOverride::Phone => ViewportClass::Phone,
        PresentationOverride::Tablet => ViewportClass::Tablet,
        PresentationOverride::Desktop => ViewportClass::Desktop,
    };
    (class != ViewportClass::Desktop, class, orientation)
}

pub fn show(ui: &mut egui::Ui, app: &mut FireCraft) -> bool {
    let ctx = ui.ctx().clone();
    let viewport = ctx.content_rect();
    app.panel_title_rects.clear();
    app.tick_animation(&ctx, ui.input(|i| i.time));
    let state_id = ui.make_persistent_id("responsive_editor_state");
    let mode_id = ui.make_persistent_id("responsive_editor_override");
    let gestures_id = ui.make_persistent_id("responsive_gestures_enabled");
    let mut state = ctx.data_mut(|data| {
        let mut state = data.get_temp::<State>(state_id).unwrap_or_default();
        state.mode = data
            .get_persisted(mode_id)
            .unwrap_or(PresentationOverride::Auto);
        state.gestures_enabled = data.get_persisted(gestures_id).unwrap_or(true);
        state
    });
    let stored_mode = state.mode;
    let stored_gestures = state.gestures_enabled;
    let touch = ctx.input(|i| i.has_touch_screen());
    let (responsive, class, orientation) = resolve(viewport.size(), touch, state.mode);
    if !responsive {
        ctx.data_mut(|data| data.insert_temp(state_id, state));
        return false;
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        state.destination = Destination::Tools;
        state.menu_open = false;
        state.notifications_open = false;
        state.tool_chooser_open = false;
    }
    if handle_right_edge_swipe(&ctx, viewport, app, &mut state) {
        state.destination = Destination::More;
        state.menu_open = false;
        state.notifications_open = false;
        state.tool_chooser_open = false;
    }

    header(ui, app, &mut state);
    nav(ui, app, &mut state);
    shelf(ui, app, &mut state);
    egui::CentralPanel::default()
        .frame(Frame::new().fill(app.palette.canvas_pad))
        .show(ui, |ui| {
            canvas::show(ui, app);
            let rect = ui.max_rect();
            egui::Area::new(ui.make_persistent_id("responsive_zoom"))
                .order(egui::Order::Foreground)
                .fixed_pos(rect.right_bottom() - Vec2::splat(10.0))
                .pivot(egui::Align2::RIGHT_BOTTOM)
                .show(ui.ctx(), |ui| {
                    Frame::new()
                        .fill(app.palette.panel)
                        .stroke(Stroke::new(1.0, app.palette.stroke))
                        .corner_radius(12.0)
                        .inner_margin(egui::Margin::symmetric(7, 4))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if ui.add_sized([44.0, 40.0], egui::Button::new("−")).clicked() {
                                    app.zoom_by(0.8);
                                }
                                ui.label(format!("{:.0}%", app.doc().zoom * 100.0));
                                if ui.add_sized([44.0, 40.0], egui::Button::new("+")).clicked() {
                                    app.zoom_by(1.25);
                                }
                                if ui
                                    .add_sized([48.0, 40.0], egui::Button::new("Fit"))
                                    .clicked()
                                {
                                    app.pending_fit = true;
                                }
                            });
                        });
                });
        });
    if state.destination != Destination::Tools {
        panel_overlay(ui, app, &mut state, class, orientation);
    }
    if state.notifications_open {
        notifications_overlay(ui, app, &mut state);
    }
    if state.menu_open {
        menu(ui, app, &mut state);
    }
    if state.tool_chooser_open {
        chooser(ui, app, &mut state);
    }
    ctx.data_mut(|data| data.insert_temp(state_id, state));
    if state.mode != stored_mode {
        ctx.data_mut(|data| data.insert_persisted(mode_id, state.mode));
    }
    if state.gestures_enabled != stored_gestures {
        ctx.data_mut(|data| data.insert_persisted(gestures_id, state.gestures_enabled));
    }
    true
}

pub fn desktop_override_control(ui: &egui::Ui) {
    let id = ui.make_persistent_id("responsive_editor_state");
    let mode_id = ui.make_persistent_id("responsive_editor_override");
    let mut state = ui
        .ctx()
        .data(|data| data.get_temp::<State>(id).unwrap_or_default());
    state.mode = ui
        .ctx()
        .data_mut(|data| data.get_persisted(mode_id))
        .unwrap_or(PresentationOverride::Auto);
    if state.mode != PresentationOverride::Auto {
        egui::Area::new(ui.make_persistent_id("responsive_auto_reset"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-8.0, 30.0))
            .show(ui.ctx(), |ui| {
                if ui.small_button("Responsive: Auto").clicked() {
                    state.mode = PresentationOverride::Auto;
                    ui.ctx().data_mut(|data| data.insert_temp(id, state));
                    ui.ctx()
                        .data_mut(|data| data.insert_persisted(mode_id, state.mode));
                }
            });
    }
}

fn header(ui: &mut egui::Ui, app: &mut FireCraft, state: &mut State) {
    egui::Panel::top("responsive_header")
        .exact_size(48.0)
        .frame(
            Frame::new()
                .fill(app.palette.panel)
                .stroke(Stroke::new(1.0, app.palette.stroke)),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let menu = ui.add_sized([44.0, 44.0], egui::Button::new("☰").frame(false));
                menu.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Menu"));
                if menu.clicked() {
                    state.menu_open = !state.menu_open;
                }
                egui::ComboBox::from_id_salt("responsive_documents")
                    .selected_text(RichText::new(app.doc().name.clone()).strong())
                    .width((ui.available_width() - 180.0).max(82.0))
                    .show_ui(ui, |ui| {
                        for index in 0..app.sessions.len() {
                            let name = app.sessions[index].doc.name.clone();
                            if ui
                                .selectable_label(index == app.active_session, name)
                                .clicked()
                            {
                                app.switch_document_tab(index);
                            }
                        }
                    });
                for (label, command) in [("↶", "edit.undo"), ("↷", "edit.redo")] {
                    let name = if command == "edit.undo" {
                        "Undo"
                    } else {
                        "Redo"
                    };
                    let response =
                        ui.add_sized([44.0, 44.0], egui::Button::new(label).frame(false));
                    response
                        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
                    if response.on_hover_text(name).clicked() {
                        crate::commands::CommandRegistry::run(app, command);
                    }
                }
                let save = ui.add_sized([48.0, 44.0], egui::Button::new("Save").frame(false));
                save.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, true, "Save document")
                });
                if save.clicked() {
                    app.run_file_intent(crate::app::FileIntent::SaveCurrent);
                }
            });
        });
}

fn nav(ui: &mut egui::Ui, app: &mut FireCraft, state: &mut State) {
    egui::Panel::bottom("responsive_nav")
        .exact_size(54.0)
        .frame(
            Frame::new()
                .fill(app.palette.panel_alt)
                .stroke(Stroke::new(1.0, app.palette.stroke)),
        )
        .show(ui, |ui| {
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let width = ui.available_width() / 5.0;
                for (label, destination) in [
                    ("Tools", Destination::Tools),
                    ("Properties", Destination::Properties),
                    ("Layers", Destination::Panel(PanelId::Layers)),
                    ("Pages", Destination::Panel(PanelId::Pages)),
                    ("More", Destination::More),
                ] {
                    let selected = state.destination == destination;
                    let response = ui.add_sized(
                        [width, 50.0],
                        egui::Button::new(RichText::new(label).size(12.0))
                            .selected(selected)
                            .frame(false)
                            .sense(Sense::click_and_drag()),
                    );
                    let open_properties = destination == Destination::Tools
                        && response.dragged()
                        && should_open_properties_on_swipe(
                            state.gestures_enabled,
                            response.drag_delta(),
                        );
                    if open_properties {
                        state.destination = Destination::Properties;
                    } else if response.clicked() {
                        state.destination = if selected && destination != Destination::Tools {
                            Destination::Tools
                        } else {
                            destination
                        };
                    }
                }
            });
        });
}

fn shelf(ui: &mut egui::Ui, app: &mut FireCraft, state: &mut State) {
    egui::Panel::bottom("responsive_shelf")
        .exact_size(58.0)
        .frame(
            Frame::new()
                .fill(app.palette.panel)
                .stroke(Stroke::new(1.0, app.palette.stroke)),
        )
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                egui::ScrollArea::horizontal()
                    .id_salt("responsive_tool_scroll")
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            for (tool, icon, tip, _) in panels::mobile_tool_specs() {
                                let (rect, response) =
                                    ui.allocate_exact_size(Vec2::splat(48.0), Sense::click());
                                if tool == app.tool {
                                    ui.painter().rect_filled(rect, 9.0, app.palette.selection);
                                } else if response.hovered() {
                                    ui.painter().rect_filled(rect, 9.0, app.palette.well);
                                }
                                icons::draw(
                                    ui.painter(),
                                    rect.shrink(8.0),
                                    icon,
                                    app.palette.text,
                                    22.0,
                                );
                                response.widget_info(|| {
                                    egui::WidgetInfo::selected(
                                        egui::Role::Button,
                                        true,
                                        tool == app.tool,
                                        tip,
                                    )
                                });
                                if response.on_hover_text(tip).clicked() {
                                    app.set_tool(tool);
                                }
                            }
                        });
                    });
                if ui
                    .add_sized(
                        [52.0, 48.0],
                        egui::Button::new("…").min_size(Vec2::splat(48.0)),
                    )
                    .clicked()
                {
                    state.tool_chooser_open = !state.tool_chooser_open;
                }
            });
        });
}

fn panel_overlay(
    ui: &mut egui::Ui,
    app: &mut FireCraft,
    state: &mut State,
    class: ViewportClass,
    orientation: Orientation,
) {
    let viewport = ui.ctx().content_rect();
    let bounds = panel_overlay_bounds(viewport, class, orientation);
    egui::Area::new(ui.make_persistent_id("responsive_panel"))
        .order(egui::Order::Foreground)
        .fixed_pos(bounds.min)
        .show(ui.ctx(), |ui| {
            Frame::new()
                .fill(app.palette.panel)
                .stroke(Stroke::new(1.0, app.palette.stroke))
                .corner_radius(12.0)
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    ui.set_width(bounds.width() - 16.0);
                    ui.set_max_height(bounds.height() - 16.0);
                    ui.horizontal(|ui| {
                        let leading = ((ui.available_width() - 80.0) * 0.5).max(0.0);
                        ui.add_space(leading);
                        let (handle, response) =
                            ui.allocate_exact_size(Vec2::new(80.0, 44.0), Sense::click_and_drag());
                        ui.painter().rect_filled(
                            egui::Rect::from_center_size(handle.center(), Vec2::new(40.0, 5.0)),
                            2.5,
                            app.palette.text_dim,
                        );
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::Button,
                                true,
                                "Dismiss mobile panel with downward swipe",
                            )
                        });
                        if handle_panel_handle_swipe(ui.ctx(), handle, app, state) {
                            state.destination = Destination::Tools;
                        }
                        response.on_hover_text("Swipe down to close this panel");
                    });
                    ui.horizontal(|ui| {
                        ui.heading(match state.destination {
                            Destination::Properties => "Properties",
                            Destination::Panel(id) => id.title(),
                            Destination::More => "More",
                            Destination::Tools => "Tools",
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add_sized([64.0, 44.0], egui::Button::new("Close"))
                                .clicked()
                            {
                                state.destination = Destination::Tools;
                            }
                        });
                    });
                    ui.separator();
                    if state.destination == Destination::Properties {
                        super::chrome::bottom_properties_dock(ui, app);
                    } else {
                        if state.destination == Destination::More {
                            egui::ComboBox::from_id_salt("responsive_more_panels")
                                .selected_text(state.more_panel.title())
                                .show_ui(ui, |ui| {
                                    for id in PanelId::ALL {
                                        if !matches!(
                                            id,
                                            PanelId::Layers | PanelId::Pages | PanelId::States
                                        ) {
                                            ui.selectable_value(
                                                &mut state.more_panel,
                                                id,
                                                id.title(),
                                            );
                                        }
                                    }
                                });
                        }
                        let panel = match state.destination {
                            Destination::Panel(id) => id,
                            Destination::More => state.more_panel,
                            Destination::Properties | Destination::Tools => PanelId::Layers,
                        };
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| panels::render_panel_by_id(ui, app, panel));
                    }
                });
        });
}

fn panel_overlay_bounds(
    viewport: egui::Rect,
    class: ViewportClass,
    orientation: Orientation,
) -> egui::Rect {
    let side = orientation == Orientation::Landscape;
    let width = if side {
        (viewport.width()
            * if class == ViewportClass::Tablet {
                0.42
            } else {
                0.40
            })
        .clamp(280.0, 520.0)
    } else {
        viewport.width()
    };
    let height = if side {
        (viewport.height() * 0.78).clamp(220.0, viewport.height())
    } else {
        (viewport.height() * 0.58).clamp(220.0, viewport.height())
    };
    let left = if side {
        viewport.right() - width
    } else {
        viewport.left()
    };
    egui::Rect::from_min_size(
        egui::pos2(left, viewport.bottom() - 54.0 - height),
        Vec2::new(width, height),
    )
}

fn menu(ui: &mut egui::Ui, app: &mut FireCraft, state: &mut State) {
    let pos = egui::pos2(
        ui.ctx().content_rect().left() + 8.0,
        ui.ctx().content_rect().top() + 50.0,
    );
    egui::Area::new(ui.make_persistent_id("responsive_menu"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos)
        .show(ui.ctx(), |ui| {
            Frame::new()
                .fill(app.palette.panel)
                .stroke(Stroke::new(1.0, app.palette.stroke))
                .corner_radius(8.0)
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    let max_menu_height = (ui.ctx().content_rect().height() - 62.0).max(150.0);
                    egui::ScrollArea::vertical()
                        .max_height(max_menu_height)
                        .show(ui, |ui| {
                            ui.set_min_width(224.0);
                            ui.horizontal(|ui| {
                                if ui
                                    .add_sized([108.0, 44.0], egui::Button::new("Palette"))
                                    .clicked()
                                {
                                    state.destination = Destination::Panel(PanelId::ColorPalette);
                                    state.menu_open = false;
                                }
                                if ui
                                    .add_sized([108.0, 44.0], egui::Button::new("Examples"))
                                    .clicked()
                                {
                                    app.show_welcome = true;
                                    state.menu_open = false;
                                }
                            });
                            ui.separator();
                            ui.label(
                                RichText::new("PANELS")
                                    .small()
                                    .strong()
                                    .color(app.palette.text_dim),
                            );
                            egui::ComboBox::from_id_salt("responsive_menu_panels")
                                .width(ui.available_width())
                                .selected_text("Select panel…")
                                .show_ui(ui, |ui| {
                                    for id in PanelId::ALL {
                                        if !matches!(
                                            id,
                                            PanelId::Layers | PanelId::Pages | PanelId::States
                                        ) {
                                            // Find which panel group this panel belongs to
                                            let group_name = app.panel_groups.iter()
                                                .find(|g| g.tabs.contains(&id))
                                                .map(|g| {
                                                    // Get the first panel's title as group name
                                                    g.tabs.first()
                                                        .map(|first_id| first_id.title())
                                                        .unwrap_or("Panel")
                                                })
                                                .unwrap_or("Floating");
                                            
                                            let label = format!("{} ({})", id.title(), group_name);
                                            if ui.selectable_label(false, label).clicked() {
                                                state.destination = Destination::Panel(id);
                                                state.menu_open = false;
                                            }
                                        }
                                    }
                                });
                            ui.separator();
                            ui.label(
                                RichText::new("EXTENSIONS")
                                    .small()
                                    .strong()
                                    .color(app.palette.text_dim),
                            );
                            if ui
                                .add_sized([ui.available_width(), 40.0], egui::Button::new("Extensions…"))
                                .clicked()
                            {
                                app.code_workspace.ext_manager.open = true;
                                app.code_workspace.ext_manager.minimized = false;
                                state.menu_open = false;
                            }
                            if app.code_workspace.extension_enabled("core.whiteboard") {
                                let button = ui.add_sized(
                                    [ui.available_width(), 40.0],
                                    egui::Button::new("Whiteboard"),
                                );
                                button.widget_info(|| {
                                    egui::WidgetInfo::labeled(
                                        egui::Role::Button,
                                        true,
                                        "Open Whiteboard from mobile menu",
                                    )
                                });
                                if button.clicked() {
                                    app.code_workspace.whiteboard.open = true;
                                    app.status = "Opened Whiteboard".to_string();
                                    state.menu_open = false;
                                }
                            }
                            if app.code_workspace.extension_enabled("core.hybrid-editor")
                                && ui
                                    .add_sized([ui.available_width(), 40.0], egui::Button::new("Hybrid Editor"))
                                    .clicked()
                            {
                                app.code_workspace.hybrid_editor.open = true;
                                state.menu_open = false;
                            }
                            if app.code_workspace.extension_enabled("core.agentic-ide")
                                && ui
                                    .add_sized([ui.available_width(), 40.0], egui::Button::new("Agentic IDE"))
                                    .clicked()
                            {
                                crate::panels::agentic_ide::open(app);
                                state.menu_open = false;
                            }
                            if app
                                .code_workspace
                                .extension_enabled(crate::panels::simple_sculpt3d::EXTENSION_ID)
                                && ui
                                    .add_sized([ui.available_width(), 40.0], egui::Button::new("SimpleSculpt3D"))
                                    .clicked()
                            {
                                app.code_workspace.simple_sculpt3d_open = true;
                                state.menu_open = false;
                            }
                            ui.label(RichText::new("Theme").small().color(app.palette.text_dim));
                            egui::ComboBox::from_id_salt("responsive_theme")
                                .selected_text(app.theme_mode.label())
                                .width(ui.available_width())
                                .show_ui(ui, |ui| {
                                    for mode in [
                                        crate::theme::ThemeMode::System,
                                        crate::theme::ThemeMode::Dark,
                                        crate::theme::ThemeMode::Light,
                                    ] {
                                        if ui.selectable_label(app.theme_mode == mode, mode.label()).clicked() {
                                            app.set_theme(mode);
                                            state.menu_open = false;
                                        }
                                    }
                                    if ui.button("Customize Theme…").clicked() {
                                        app.show_custom_theme_dialog = true;
                                        state.menu_open = false;
                                    }
                                });
                            ui.separator();
                            ui.label(
                                RichText::new("LAYOUT")
                                    .small()
                                    .strong()
                                    .color(app.palette.text_dim),
                            );
                            let layout_label = match state.mode {
                                PresentationOverride::Auto => "Auto",
                                PresentationOverride::Phone => "Phone",
                                PresentationOverride::Tablet => "Tablet",
                                PresentationOverride::Desktop => "Desktop",
                            };
                            egui::ComboBox::from_id_salt("responsive_layout_mode")
                                .selected_text(format!("{layout_label} layout"))
                                .width(ui.available_width())
                                .show_ui(ui, |ui| {
                                    for (label, mode) in [
                                ("Auto layout", PresentationOverride::Auto),
                                ("Phone layout", PresentationOverride::Phone),
                                ("Tablet layout", PresentationOverride::Tablet),
                                ("Desktop layout", PresentationOverride::Desktop),
                            ] {
                                        if ui.selectable_label(state.mode == mode, label).clicked() {
                                            state.mode = mode;
                                            state.menu_open = false;
                                        }
                                    }
                                });
                            ui.checkbox(&mut state.gestures_enabled, "Gesture shortcuts");
                            ui.label(RichText::new("Workspace mode").small().color(app.palette.text_dim));
                            egui::ComboBox::from_id_salt("responsive_workspace_mode")
                                .selected_text(app.workspace_preset)
                                .width(ui.available_width())
                                .show_ui(ui, |ui| {
                                    for preset in [
                                        "Expanded Mode",
                                        "CS6 Dual-Column",
                                        "All Panels Floating",
                                        "Iconic Mode",
                                        "Iconic Mode With Panel Names",
                                        "Tablet Mode",
                                        "Mobile Mode",
                                        "Netbook Mode",
                                    ] {
                                        if ui.selectable_label(app.workspace_preset == preset, preset).clicked() {
                                            app.apply_workspace_preset(preset);
                                            state.menu_open = false;
                                        }
                                    }
                                });
                            if ui
                                .add_sized([ui.available_width(), 40.0], egui::Button::new("Load FireCraft Demo"))
                                .clicked()
                            {
                                app.load_demo_showcase();
                                state.menu_open = false;
                            }
                            ui.separator();
                            ui.label(
                                RichText::new("APP & SUPPORT")
                                    .small()
                                    .strong()
                                    .color(app.palette.text_dim),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "FireCraft v{}",
                                    crate::product_copy::display_version()
                                ))
                                .small(),
                            );
                            for (label, action) in [
                                ("Check for Updates…", 0),
                                ("Notifications", 1),
                                ("Help & Documentation", 2),
                                ("Keyboard Shortcuts", 3),
                                ("Support Ticket Manager…", 4),
                                ("FireCraft on GitHub ↗", 5),
                                ("Toggle Full Screen", 6),
                            ] {
                                let label = if action == 1 {
                                    format!("{label} ({})", app.unread_notification_count())
                                } else {
                                    label.to_owned()
                                };
                                if ui
                                    .add_sized([ui.available_width(), 40.0], egui::Button::new(label))
                                    .clicked()
                                {
                                    match action {
                                        0 => {
                                            app.show_update_dialog = true;
                                            app.check_for_updates();
                                        }
                                        1 => state.notifications_open = true,
                                        2 => app.open_external_url("https://aliasfoxkde.github.io/FireCraft/documentation/"),
                                        3 => app.open_shortcuts_dialog(),
                                        4 => app.show_support_ticket_dialog = true,
                                        5 => app.open_external_url("https://github.com/aliasfoxkde/FireCraft"),
                                        _ => app.toggle_window_fullscreen(),
                                    }
                                    state.menu_open = false;
                                }
                            }
                            ui.separator();
                            ui.label(
                                RichText::new("DOCUMENT")
                                    .small()
                                    .strong()
                                    .color(app.palette.text_dim),
                            );
                            for (label, action) in [
                                ("New document", 0),
                                ("Open document…", 1),
                                ("Export…", 2),
                                ("Canvas size…", 3),
                                ("Preferences…", 4),
                            ] {
                                if ui
                                    .add_sized([164.0, 44.0], egui::Button::new(label))
                                    .clicked()
                                {
                                    match action {
                                        0 => app.open_new_document_dialog(),
                                        1 => app.begin_file_dialog(FileMode::Open),
                                        2 => app.begin_file_dialog(FileMode::Export),
                                        3 => app.open_canvas_size_dialog(),
                                        _ => app.show_preferences_dialog = true,
                                    }
                                    state.menu_open = false;
                                }
                            }
                        });
                });
        });
}

fn chooser(ui: &mut egui::Ui, app: &mut FireCraft, state: &mut State) {
    let viewport = ui.ctx().content_rect();
    egui::Area::new(ui.make_persistent_id("responsive_tool_chooser"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(
            viewport.left() + 8.0,
            viewport.bottom() - 54.0 - 330.0,
        ))
        .show(ui.ctx(), |ui| {
            Frame::new()
                .fill(app.palette.panel)
                .stroke(Stroke::new(1.0, app.palette.stroke))
                .corner_radius(10.0)
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.heading("All tools");
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .max_height(280.0)
                        .show(ui, |ui| {
                            let mut category = "";
                            for (tool, icon, tip, group) in panels::mobile_tool_specs() {
                                if group != category {
                                    category = group;
                                    ui.label(
                                        RichText::new(category).small().color(app.palette.text_dim),
                                    );
                                }
                                let label = format!("{}  {}", icon_label(icon), tool.name());
                                if ui
                                    .add_sized(
                                        [ui.available_width(), 44.0],
                                        egui::Button::new(label).selected(tool == app.tool),
                                    )
                                    .on_hover_text(tip)
                                    .clicked()
                                {
                                    app.set_tool(tool);
                                    state.tool_chooser_open = false;
                                }
                            }
                        });
                });
        });
}

fn icon_label(icon: icons::Icon) -> &'static str {
    match icon {
        icons::Icon::Select => "↖",
        icons::Icon::Subselect => "⌖",
        icons::Icon::Scale => "⤢",
        icons::Icon::Marquee => "▧",
        icons::Icon::Lasso | icons::Icon::PolygonLasso => "⌁",
        icons::Icon::Pen => "✎",
        icons::Icon::Text => "T",
        icons::Icon::Brush => "✿",
        icons::Icon::Eraser => "▱",
        icons::Icon::Rectangle => "▭",
        icons::Icon::Ellipse => "○",
        icons::Icon::Line => "╱",
        icons::Icon::Crop => "⌗",
        icons::Icon::Picker => "◉",
        _ => "•",
    }
}

fn notifications_overlay(ui: &mut egui::Ui, app: &mut FireCraft, state: &mut State) {
    let viewport = ui.ctx().content_rect();
    let width = viewport.width().min(340.0);
    let height = (viewport.height() - 72.0).max(180.0);
    egui::Area::new(ui.make_persistent_id("responsive_notifications"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(
            viewport.right() - width - 8.0,
            viewport.top() + 52.0,
        ))
        .show(ui.ctx(), |ui| {
            Frame::new()
                .fill(app.palette.panel)
                .stroke(Stroke::new(1.0, app.palette.stroke))
                .corner_radius(10.0)
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(width - 20.0);
                    ui.set_max_height(height - 20.0);
                    ui.horizontal(|ui| {
                        ui.heading("Notifications");
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button("Close").clicked() {
                                state.notifications_open = false;
                            }
                        });
                    });
                    ui.label(format!("{} unread", app.unread_notification_count()));
                    ui.horizontal_wrapped(|ui| {
                        if ui.small_button("Mark all read").clicked() {
                            app.mark_all_notifications_read();
                        }
                        if ui.small_button("Clear all").clicked() {
                            app.clear_notifications();
                        }
                    });
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .max_height(height - 116.0)
                        .show(ui, |ui| {
                            if app.notifications.is_empty() {
                                ui.label("You’re all caught up.");
                            }
                            for notification in &app.notifications {
                                ui.group(|ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(if notification.unread { "●" } else { "○" });
                                        ui.label(RichText::new(&notification.title).strong());
                                    });
                                    ui.label(&notification.detail);
                                    if let Some(ticket_id) = notification.ticket_id
                                        && ui.small_button("Open support ticket").clicked()
                                    {
                                        if let Some(ticket) = app
                                            .ticket_queue
                                            .iter()
                                            .find(|ticket| ticket.id == ticket_id)
                                            .cloned()
                                        {
                                            app.editing_ticket_id = Some(ticket_id);
                                            ui.ctx().data_mut(|memory| {
                                                memory.insert_temp(
                                                    egui::Id::unique("ticket_category"),
                                                    ticket.category,
                                                );
                                                memory.insert_temp(
                                                    egui::Id::unique("ticket_summary"),
                                                    ticket.summary,
                                                );
                                                memory.insert_temp(
                                                    egui::Id::unique("ticket_steps"),
                                                    ticket.steps,
                                                );
                                                memory.insert_temp(
                                                    egui::Id::unique("ticket_expected"),
                                                    ticket.expected,
                                                );
                                                memory.insert_temp(
                                                    egui::Id::unique("ticket_actual"),
                                                    ticket.actual,
                                                );
                                            });
                                        }
                                        app.show_support_ticket_dialog = true;
                                    }
                                });
                            }
                        });
                });
        });
}

fn should_open_properties_on_swipe(enabled: bool, delta: Vec2) -> bool {
    enabled && delta.y <= -64.0 && delta.y.abs() > delta.x.abs()
}

fn handle_right_edge_swipe(
    ctx: &egui::Context,
    viewport: egui::Rect,
    app: &mut FireCraft,
    state: &mut State,
) -> bool {
    if !state.gestures_enabled || !ctx.input(|input| input.has_touch_screen()) {
        state.edge_swipe_start = None;
        return false;
    }
    let (pressed, released, down, press_origin, position) = ctx.input(|input| {
        (
            input.pointer.button_pressed(egui::PointerButton::Primary),
            input.pointer.button_released(egui::PointerButton::Primary),
            input.pointer.primary_down(),
            input.pointer.press_origin(),
            input.pointer.interact_pos(),
        )
    });
    if pressed || (down && state.edge_swipe_start.is_none()) {
        state.edge_swipe_start = press_origin.filter(|point| {
            point.x >= viewport.right() - 32.0
                && point.y >= viewport.top() + 48.0
                && point.y <= viewport.bottom() - 112.0
        });
    }
    let triggered = state
        .edge_swipe_start
        .zip(position)
        .is_some_and(|(start, end)| should_open_more_from_right_edge(start, end));
    if released || !down || triggered {
        state.edge_swipe_start = None;
    }
    if triggered {
        app.cancel_active_gesture();
    }
    triggered
}

fn should_open_more_from_right_edge(start: egui::Pos2, end: egui::Pos2) -> bool {
    let delta = end - start;
    delta.x <= -64.0 && delta.y.abs() <= (delta.x.abs() * 0.7).max(72.0)
}

fn should_close_panel_on_swipe(enabled: bool, delta: Vec2) -> bool {
    enabled && delta.y >= 64.0 && delta.y > delta.x.abs()
}

fn handle_panel_handle_swipe(
    ctx: &egui::Context,
    handle: egui::Rect,
    app: &mut FireCraft,
    state: &mut State,
) -> bool {
    if !state.gestures_enabled || !ctx.input(|input| input.has_touch_screen()) {
        state.panel_handle_swipe_start = None;
        return false;
    }
    let (pressed, released, down, press_origin, position) = ctx.input(|input| {
        (
            input.pointer.button_pressed(egui::PointerButton::Primary),
            input.pointer.button_released(egui::PointerButton::Primary),
            input.pointer.primary_down(),
            input.pointer.press_origin(),
            input.pointer.interact_pos(),
        )
    });
    if pressed || (down && state.panel_handle_swipe_start.is_none()) {
        state.panel_handle_swipe_start =
            press_origin.filter(|origin| handle.expand(16.0).contains(*origin));
    }
    let triggered = state
        .panel_handle_swipe_start
        .zip(position)
        .is_some_and(|(start, end)| should_close_panel_on_swipe(true, end - start));
    if released || !down || triggered {
        state.panel_handle_swipe_start = None;
    }
    if triggered {
        app.cancel_active_gesture();
    }
    triggered
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn viewport_classes_cover_phone_tablet_and_desktop_orientations() {
        assert_eq!(
            classify(Vec2::new(390.0, 844.0), false),
            (ViewportClass::Phone, Orientation::Portrait)
        );
        assert_eq!(
            classify(Vec2::new(844.0, 390.0), false),
            (ViewportClass::Phone, Orientation::Landscape)
        );
        assert_eq!(
            classify(Vec2::new(820.0, 1180.0), true),
            (ViewportClass::Tablet, Orientation::Portrait)
        );
        assert_eq!(
            classify(Vec2::new(1180.0, 820.0), true),
            (ViewportClass::Tablet, Orientation::Landscape)
        );
        assert_eq!(
            classify(Vec2::new(1280.0, 800.0), false).0,
            ViewportClass::Desktop
        );
    }
    #[test]
    fn override_takes_precedence() {
        assert!(resolve(Vec2::new(844.0, 390.0), false, PresentationOverride::Phone).0);
        assert!(
            !resolve(
                Vec2::new(390.0, 844.0),
                false,
                PresentationOverride::Desktop
            )
            .0
        );
    }

    #[test]
    fn upward_tools_navigation_swipe_opens_properties_only_when_enabled_and_vertical() {
        assert!(should_open_properties_on_swipe(true, Vec2::new(8.0, -72.0)));
        assert!(!should_open_properties_on_swipe(
            true,
            Vec2::new(20.0, -52.0)
        ));
        assert!(!should_open_properties_on_swipe(
            true,
            Vec2::new(-100.0, -80.0)
        ));
        assert!(!should_open_properties_on_swipe(
            false,
            Vec2::new(0.0, -90.0)
        ));
    }

    #[test]
    fn inward_right_edge_swipe_opens_more_without_accepting_canvas_or_diagonal_drags() {
        let start = egui::pos2(388.0, 420.0);
        assert!(should_open_more_from_right_edge(
            start,
            egui::pos2(320.0, 430.0)
        ));
        assert!(!should_open_more_from_right_edge(
            start,
            egui::pos2(340.0, 430.0)
        ));
        assert!(!should_open_more_from_right_edge(
            start,
            egui::pos2(300.0, 500.0)
        ));
    }

    #[test]
    fn downward_panel_handle_swipe_requires_enabled_and_vertical_motion() {
        assert!(should_close_panel_on_swipe(true, Vec2::new(8.0, 72.0)));
        assert!(!should_close_panel_on_swipe(true, Vec2::new(8.0, 52.0)));
        assert!(!should_close_panel_on_swipe(true, Vec2::new(80.0, 72.0)));
        assert!(!should_close_panel_on_swipe(false, Vec2::new(0.0, 90.0)));
    }

    #[test]
    fn tablet_panel_bounds_fit_portrait_and_landscape_viewports() {
        let portrait_viewport =
            egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(820.0, 1180.0));
        let portrait = panel_overlay_bounds(
            portrait_viewport,
            ViewportClass::Tablet,
            Orientation::Portrait,
        );
        assert_eq!(portrait.left(), 0.0);
        assert_eq!(portrait.right(), 820.0);
        assert!((portrait.height() - 684.4).abs() < 0.1);
        assert!(portrait.top() >= 0.0 && portrait.bottom() <= 1180.0 - 54.0);

        let landscape_viewport =
            egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1180.0, 820.0));
        let landscape = panel_overlay_bounds(
            landscape_viewport,
            ViewportClass::Tablet,
            Orientation::Landscape,
        );
        assert!((landscape.width() - 495.6).abs() < 0.1);
        assert!((landscape.height() - 639.6).abs() < 0.1);
        assert!(landscape.left() > 0.5 * landscape_viewport.width());
        assert!(landscape.right() <= landscape_viewport.right());
        assert!(landscape.top() >= 0.0 && landscape.bottom() <= 820.0 - 54.0);
    }
}
