//! Panel management: grouping, docking, floating, collapsing, and workspace presets.

use super::*;

impl FireCraft {
    pub fn default_panel_groups() -> Vec<PanelGroup> {
        vec![
            PanelGroup {
                id: 1,
                tabs: vec![
                    PanelId::Optimize,
                    PanelId::History,
                    PanelId::Align,
                    PanelId::Path,
                    PanelId::PathPoints,
                ],
                active_tab: 0,
                zone: DockZone::RightOuter,
                collapsed: false,
                body_height: 202.0,
                floating_pos: egui::pos2(740.0, 62.0),
                floating_width: 286.0,
                stack_parent: None,
            },
            PanelGroup {
                id: 2,
                tabs: vec![
                    PanelId::Layers,
                    PanelId::Pages,
                    PanelId::States,
                    PanelId::Styles,
                ],
                active_tab: 0,
                zone: DockZone::RightOuter,
                collapsed: false,
                body_height: 210.0,
                floating_pos: egui::pos2(740.0, 270.0),
                floating_width: 286.0,
                stack_parent: None,
            },
            PanelGroup {
                id: 3,
                tabs: vec![
                    PanelId::ColorPalette,
                    PanelId::Blender,
                    PanelId::Swatches,
                    PanelId::CssProperties,
                ],
                active_tab: 0,
                zone: DockZone::RightOuter,
                collapsed: false,
                // Tallest tab wins (Color Palette content) so no tab clips.
                body_height: 208.0,
                floating_pos: egui::pos2(740.0, 440.0),
                floating_width: 286.0,
                stack_parent: None,
            },
            PanelGroup {
                id: 4,
                tabs: vec![
                    PanelId::AutoShapes,
                    PanelId::ImageEditing,
                    PanelId::Behaviors,
                    PanelId::Info,
                ],
                active_tab: 0,
                zone: DockZone::RightOuter,
                collapsed: false,
                body_height: 256.0,
                floating_pos: egui::pos2(740.0, 600.0),
                floating_width: 286.0,
                stack_parent: None,
            },
            PanelGroup {
                id: 5,
                tabs: vec![
                    PanelId::SpecialChars,
                    PanelId::DocumentLibrary,
                    PanelId::Url,
                    PanelId::AutoShapeProps,
                ],
                active_tab: 0,
                zone: DockZone::RightOuter,
                collapsed: false,
                body_height: 212.0,
                floating_pos: egui::pos2(740.0, 720.0),
                floating_width: 286.0,
                stack_parent: None,
            },
        ]
    }

    pub fn dual_column_groups() -> Vec<PanelGroup> {
        // Exact dual-column right dock
        vec![
            // Inner Right Column
            PanelGroup {
                id: 11,
                tabs: vec![PanelId::Swatches],
                active_tab: 0,
                zone: DockZone::RightInner,
                collapsed: false,
                body_height: 142.0,
                floating_pos: egui::pos2(680.0, 62.0),
                floating_width: 268.0,
                stack_parent: None,
            },
            PanelGroup {
                id: 12,
                tabs: vec![PanelId::ColorPalette, PanelId::Blender, PanelId::Info],
                active_tab: 0,
                zone: DockZone::RightInner,
                collapsed: false,
                body_height: 175.0,
                floating_pos: egui::pos2(680.0, 232.0),
                floating_width: 268.0,
                stack_parent: None,
            },
            PanelGroup {
                id: 13,
                tabs: vec![PanelId::Align],
                active_tab: 0,
                zone: DockZone::RightInner,
                collapsed: false,
                body_height: 158.0,
                floating_pos: egui::pos2(680.0, 434.0),
                floating_width: 268.0,
                stack_parent: None,
            },
            // Outer Right Column
            PanelGroup {
                id: 14,
                tabs: vec![PanelId::Optimize, PanelId::History, PanelId::Path],
                active_tab: 2,
                zone: DockZone::RightOuter,
                collapsed: false,
                body_height: 316.0,
                floating_pos: egui::pos2(960.0, 62.0),
                floating_width: 286.0,
                stack_parent: None,
            },
            PanelGroup {
                id: 15,
                tabs: vec![PanelId::Pages, PanelId::States, PanelId::Layers],
                active_tab: 2,
                zone: DockZone::RightOuter,
                collapsed: false,
                body_height: 220.0,
                floating_pos: egui::pos2(960.0, 274.0),
                floating_width: 286.0,
                stack_parent: None,
            },
            PanelGroup {
                id: 16,
                tabs: vec![PanelId::Styles],
                active_tab: 0,
                zone: DockZone::RightOuter,
                collapsed: false,
                body_height: 210.0,
                floating_pos: egui::pos2(960.0, 440.0),
                floating_width: 286.0,
                stack_parent: None,
            },
            PanelGroup {
                id: 17,
                tabs: vec![
                    PanelId::SpecialChars,
                    PanelId::ImageEditing,
                    PanelId::AutoShapes,
                    PanelId::AutoShapeProps,
                    PanelId::DocumentLibrary,
                    PanelId::CommonLibrary,
                    PanelId::Url,
                    PanelId::Behaviors,
                    PanelId::CssProperties,
                ],
                active_tab: 2,
                zone: DockZone::RightOuter,
                collapsed: false,
                // Tallest tab wins (Path panel rows) so no tab clips.
                body_height: 260.0,
                floating_pos: egui::pos2(960.0, 564.0),
                floating_width: 286.0,
                stack_parent: None,
            },
        ]
    }

    pub fn all_panels_floating_groups() -> Vec<PanelGroup> {
        // Exact multi-column snapped floating panels
        let mut groups = Self::dual_column_groups();
        let floating_specs: &[(u64, PanelId, f32, f32, f32)] = &[
            (21, PanelId::Blender, 290.0, 68.0, 128.0),
            (22, PanelId::Info, 290.0, 224.0, 96.0),
            (23, PanelId::Url, 290.0, 348.0, 110.0),
            (24, PanelId::Behaviors, 290.0, 486.0, 110.0),
            (25, PanelId::ImageEditing, 536.0, 68.0, 152.0),
            (26, PanelId::SpecialChars, 536.0, 248.0, 134.0),
            (27, PanelId::CommonLibrary, 536.0, 410.0, 118.0),
            (28, PanelId::AutoShapeProps, 74.0, 540.0, 108.0),
        ];
        for &(gid, pid, x, y, h) in floating_specs {
            for g in &mut groups {
                g.tabs.retain(|&t| t != pid);
                if g.active_tab >= g.tabs.len() && !g.tabs.is_empty() {
                    g.active_tab = g.tabs.len() - 1;
                }
            }
            groups.retain(|g| !g.tabs.is_empty());
            groups.push(PanelGroup {
                id: gid,
                tabs: vec![pid],
                active_tab: 0,
                zone: DockZone::Floating,
                collapsed: false,
                body_height: h,
                floating_pos: egui::pos2(x, y),
                floating_width: 236.0,
                stack_parent: None,
            });
        }
        groups
    }

    pub fn apply_workspace_preset(&mut self, preset: &'static str) {
        self.workspace_preset = preset;
        match preset {
            "Expanded Mode" => {
                let toolbar_floating = egui::Id::unique("main_toolbar_floating");
                let toolbar_position = egui::Id::unique("main_toolbar_floating_pos");
                self.ctx.data_mut(|data| {
                    data.insert_temp(toolbar_floating, false);
                    data.insert_temp(toolbar_position, egui::pos2(90.0, 68.0));
                });
                self.full_screen_canvas = false;
                self.show_main_toolbar = true;
                self.show_tools_dock = true;
                self.tools_collapsed = false;
                self.tools_zone = ToolsDockMode::Left;
                self.tools_floating_pos = egui::pos2(12.0, 96.0);
                self.show_right_dock = true;
                self.right_dock_collapsed = false;
                self.right_dock_zone = ToolsDockMode::Right;
                self.iconic_flyout_panel = None;
                self.show_bottom_inspector = true;
                self.bottom_collapsed = false;
                self.panel_groups = Self::default_panel_groups();
                self.status = "Workspace set to Expanded Mode (Single Right Dock)".to_string();
            }
            "CS6 Dual-Column" | "Dual-Column" => {
                self.full_screen_canvas = false;
                self.show_main_toolbar = true;
                self.show_tools_dock = true;
                self.tools_collapsed = false;
                self.show_right_dock = true;
                self.right_dock_collapsed = false;
                self.right_dock_zone = ToolsDockMode::Right;
                self.iconic_flyout_panel = None;
                self.show_bottom_inspector = true;
                self.bottom_collapsed = false;
                self.panel_groups = Self::dual_column_groups();
                self.status =
                    "Workspace set to Dual-Column Dock (Swatches/Color/Align + Optimize/Path/Layers)"
                        .to_string();
            }
            "All Panels Floating" => {
                self.full_screen_canvas = false;
                self.show_main_toolbar = true;
                self.show_tools_dock = true;
                self.show_right_dock = true;
                self.right_dock_collapsed = false;
                self.iconic_flyout_panel = None;
                self.show_bottom_inspector = true;
                self.show_welcome = false;
                self.panel_groups = Self::all_panels_floating_groups();
                self.status =
                    "Opened all Window Panels (drag headers to snap, drag tabs to group, or click 📌 to dock)"
                        .to_string();
            }
            "Iconic Mode" => {
                self.full_screen_canvas = false;
                self.show_main_toolbar = true;
                self.show_tools_dock = true;
                self.tools_collapsed = true;
                self.tools_zone = ToolsDockMode::Left;
                self.show_right_dock = true;
                self.right_dock_collapsed = true;
                self.right_dock_zone = ToolsDockMode::Right;
                self.iconic_flyout_panel = None;
                self.show_bottom_inspector = true;
                self.bottom_collapsed = true;
                self.panel_groups = Self::default_panel_groups();
                self.status =
                    "Workspace set to Iconic Mode (click any dock icon to open flyout, or << to expand)"
                        .to_string();
            }
            "Iconic Mode With Panel Names" => {
                self.full_screen_canvas = false;
                self.show_main_toolbar = true;
                self.show_tools_dock = true;
                self.tools_collapsed = true;
                self.tools_zone = ToolsDockMode::Left;
                self.show_right_dock = true;
                self.right_dock_collapsed = true;
                self.right_dock_zone = ToolsDockMode::Right;
                self.iconic_flyout_panel = None;
                self.show_bottom_inspector = true;
                self.bottom_collapsed = true;
                self.panel_groups = Self::default_panel_groups();
                self.status =
                    "Workspace set to Iconic Mode With Panel Names (click any row or << to expand)"
                        .to_string();
            }
            "Netbook Mode" => {
                self.full_screen_canvas = false;
                self.show_main_toolbar = true;
                self.show_tools_dock = true;
                self.tools_collapsed = true;
                self.show_right_dock = false;
                self.iconic_flyout_panel = None;
                self.show_bottom_inspector = false;
                self.pending_fit = true;
                self.status = "Workspace set to Netbook Mode".to_string();
            }
            "Tablet Mode" => {
                self.full_screen_canvas = false;
                self.show_main_toolbar = true;
                self.show_tools_dock = true;
                self.tools_collapsed = true;
                self.tools_zone = ToolsDockMode::Left;
                self.show_right_dock = true;
                self.right_dock_collapsed = true;
                self.right_dock_zone = ToolsDockMode::Right;
                self.iconic_flyout_panel = None;
                self.show_bottom_inspector = true;
                self.bottom_collapsed = true;
                self.pending_fit = true;
                self.status =
                    "Workspace set to Tablet Mode (compact rail + iconic drawer)".to_string();
            }
            "Mobile Mode" => {
                self.full_screen_canvas = false;
                self.show_main_toolbar = false;
                self.show_tools_dock = true;
                self.tools_collapsed = true;
                self.tools_zone = ToolsDockMode::Left;
                self.show_right_dock = false;
                self.right_dock_collapsed = true;
                self.iconic_flyout_panel = None;
                self.show_bottom_inspector = false;
                self.pending_fit = true;
                self.status =
                    "Workspace set to Mobile Mode (max canvas + compact tools)".to_string();
            }
            "Full Screen" => {
                self.full_screen_canvas = false;
                self.toggle_full_screen_canvas();
            }
            _ => {}
        }
    }

    #[allow(dead_code)]
    pub fn is_panel_open(&self, id: PanelId) -> bool {
        self.panel_groups.iter().any(|g| g.tabs.contains(&id))
    }

    /// True when `id` is the active tab of an uncollapsed panel group in the visible right dock.
    pub fn is_panel_visible(&self, id: PanelId) -> bool {
        !self.full_screen_canvas
            && self.show_right_dock
            && self
                .panel_groups
                .iter()
                .any(|g| !g.collapsed && g.tabs.get(g.active_tab) == Some(&id))
    }

    #[allow(dead_code)]
    pub fn focus_or_open_panel(&mut self, id: PanelId) {
        self.full_screen_canvas = false;
        self.show_right_dock = true;
        for g in &mut self.panel_groups {
            if let Some(pos) = g.tabs.iter().position(|&t| t == id) {
                g.active_tab = pos;
                g.collapsed = false;
                self.status = format!("Focused {} panel", id.title());
                return;
            }
        }
        // Panel wasn't in any open group; add it as a new docked group or into the closest group
        let gid = self.next_panel_group_id;
        self.next_panel_group_id += 1;
        self.panel_groups.push(PanelGroup {
            id: gid,
            tabs: vec![id],
            active_tab: 0,
            zone: DockZone::RightOuter,
            collapsed: false,
            body_height: id.default_height(),
            floating_pos: egui::pos2(420.0, 96.0),
            floating_width: 272.0,
            stack_parent: None,
        });
        self.status = format!("Opened {} panel", id.title());
    }

    #[allow(dead_code)]
    pub fn toggle_panel_visibility(&mut self, id: PanelId) {
        if self.is_panel_open(id) {
            // If it's already the active tab of an expanded group, close it; otherwise focus it
            let already_active = self
                .panel_groups
                .iter()
                .any(|g| !g.collapsed && g.tabs.get(g.active_tab).copied() == Some(id));
            if already_active {
                self.close_panel(id);
            } else {
                self.focus_or_open_panel(id);
            }
        } else {
            self.focus_or_open_panel(id);
        }
    }

    pub fn close_panel(&mut self, id: PanelId) {
        for g in &mut self.panel_groups {
            if let Some(pos) = g.tabs.iter().position(|&t| t == id) {
                g.tabs.remove(pos);
                if g.active_tab >= g.tabs.len() && !g.tabs.is_empty() {
                    g.active_tab = g.tabs.len() - 1;
                }
            }
        }
        self.panel_groups.retain(|g| !g.tabs.is_empty());
        self.status = format!(
            "Closed {} panel (reopen anytime via Window menu)",
            id.title()
        );
    }

    pub fn ungroup_panel_to_floating(&mut self, id: PanelId, pos: egui::Pos2) {
        for g in &mut self.panel_groups {
            if g.tabs.len() == 1 && g.tabs[0] == id {
                g.zone = DockZone::Floating;
                g.floating_pos = pos;
                g.collapsed = false;
                self.status = format!(
                    "Undocked {} to Floating Window (drag edges to snap, or click 📌 to dock)",
                    id.title()
                );
                return;
            }
            if let Some(idx) = g.tabs.iter().position(|&t| t == id) {
                g.tabs.remove(idx);
                if g.active_tab >= g.tabs.len() && !g.tabs.is_empty() {
                    g.active_tab = g.tabs.len() - 1;
                }
            }
        }
        self.panel_groups.retain(|g| !g.tabs.is_empty());
        let gid = self.next_panel_group_id;
        self.next_panel_group_id += 1;
        self.panel_groups.push(PanelGroup {
            id: gid,
            tabs: vec![id],
            active_tab: 0,
            zone: DockZone::Floating,
            collapsed: false,
            body_height: id.default_height(),
            floating_pos: pos,
            floating_width: 274.0,
            stack_parent: None,
        });
        self.status = format!(
            "Split {} into a Floating Window (drag onto any panel's tab bar to re-group)",
            id.title()
        );
    }

    pub fn ungroup_panel_below(&mut self, id: PanelId) {
        let mut target_zone = DockZone::RightOuter;
        let mut insert_after = None;
        for (gi, g) in self.panel_groups.iter_mut().enumerate() {
            if g.tabs.len() > 1
                && let Some(ti) = g.tabs.iter().position(|&t| t == id)
            {
                g.tabs.remove(ti);
                if g.active_tab >= g.tabs.len() {
                    g.active_tab = g.tabs.len() - 1;
                }
                target_zone = g.zone;
                insert_after = Some(gi + 1);
                break;
            }
        }
        if let Some(ins) = insert_after {
            let gid = self.next_panel_group_id;
            self.next_panel_group_id += 1;
            let new_group = PanelGroup {
                id: gid,
                tabs: vec![id],
                active_tab: 0,
                zone: target_zone,
                collapsed: false,
                body_height: id.default_height(),
                floating_pos: egui::pos2(440.0, 120.0),
                floating_width: 274.0,
                stack_parent: None,
            };
            if ins <= self.panel_groups.len() {
                self.panel_groups.insert(ins, new_group);
            } else {
                self.panel_groups.push(new_group);
            }
            self.status = format!("Ungrouped {} into its own panel section", id.title());
        }
    }

    pub fn group_panel_into(&mut self, panel: PanelId, target_group_id: u64) {
        if self
            .panel_groups
            .iter()
            .any(|g| g.id == target_group_id && g.tabs.len() == 1 && g.tabs[0] == panel)
        {
            return;
        }
        // Remove `panel` from its current group
        for g in &mut self.panel_groups {
            if g.id != target_group_id
                && let Some(pos) = g.tabs.iter().position(|&t| t == panel)
            {
                g.tabs.remove(pos);
                if g.active_tab >= g.tabs.len() && !g.tabs.is_empty() {
                    g.active_tab = g.tabs.len() - 1;
                }
            }
        }
        self.panel_groups.retain(|g| !g.tabs.is_empty());
        // Add `panel` to `target_group_id`
        if let Some(target) = self
            .panel_groups
            .iter_mut()
            .find(|g| g.id == target_group_id)
        {
            if let Some(existing) = target.tabs.iter().position(|&t| t == panel) {
                target.active_tab = existing;
            } else {
                target.tabs.push(panel);
                target.active_tab = target.tabs.len() - 1;
            }
            target.collapsed = false;
            self.status = format!("Grouped {} into tab group", panel.title());
        }
    }

    pub fn merge_groups(&mut self, src_id: u64, dst_id: u64) {
        if src_id == dst_id {
            return;
        }
        let Some(src_idx) = self.panel_groups.iter().position(|g| g.id == src_id) else {
            return;
        };
        let src_tabs = self.panel_groups[src_idx].tabs.clone();
        self.panel_groups.remove(src_idx);
        for g in &mut self.panel_groups {
            if g.stack_parent == Some(src_id) {
                g.stack_parent = None;
            }
        }
        if let Some(dst) = self.panel_groups.iter_mut().find(|g| g.id == dst_id) {
            for t in src_tabs {
                if !dst.tabs.contains(&t) {
                    dst.tabs.push(t);
                }
            }
            dst.active_tab = dst.tabs.len().saturating_sub(1);
            dst.collapsed = false;
            self.status = "Merged panel groups".to_string();
        }
    }

    pub fn move_group_to_zone(
        &mut self,
        group_id: u64,
        zone: DockZone,
        floating_pos: Option<egui::Pos2>,
    ) {
        if let Some(g) = self.panel_groups.iter_mut().find(|g| g.id == group_id) {
            g.zone = zone;
            g.stack_parent = None;
            if let Some(pos) = floating_pos {
                g.floating_pos = pos;
            }
            let title = g
                .tabs
                .get(g.active_tab)
                .copied()
                .map(|t| t.title())
                .unwrap_or("Panel");
            self.status = match zone {
                DockZone::RightOuter => format!("Pinned {title} to Primary Right Dock"),
                DockZone::RightInner => format!("Pinned {title} to Secondary Inner-Right Dock"),
                DockZone::LeftInner => format!("Pinned {title} to Left Dock"),
                DockZone::Floating => format!("Undocked {title} to Floating Window"),
            };
        }
    }

    /// Pop out an entire panel group (all its tabs) into a floating window.
    pub fn popout_group_to_floating(&mut self, group_id: u64, pos: egui::Pos2) {
        if let Some(g) = self.panel_groups.iter_mut().find(|g| g.id == group_id) {
            g.zone = DockZone::Floating;
            g.floating_pos = pos;
            g.collapsed = false;
            g.stack_parent = None;
            self.status = "Popped out panel group to floating window".to_string();
        }
    }

    pub fn all_panels_collapsed(&self) -> bool {
        let mut has_any = false;
        for g in &self.panel_groups {
            if !g.tabs.is_empty() {
                has_any = true;
                if !g.collapsed {
                    return false;
                }
            }
        }
        has_any
    }

    pub fn toggle_collapse_all_panels(&mut self) {
        let next_collapsed = !self.all_panels_collapsed();
        self.collapse_all_panels(next_collapsed);
    }

    pub fn collapse_all_panels(&mut self, collapsed: bool) {
        for g in &mut self.panel_groups {
            g.collapsed = collapsed;
        }
        self.status = if collapsed {
            "Collapsed all panel groups (click any header arrow ▸ to expand)".to_string()
        } else {
            "Expanded all panel groups".to_string()
        };
    }

    /// Magnetically snaps a floating panel window (`group_id`) within 12px of other floating windows
    /// or the canvas/dock edges.
    pub fn panel_group_height(group: &PanelGroup) -> f32 {
        crate::panels::geometry::group_height(group.collapsed, group.body_height)
    }

    /// Stacks `child_id` directly above or below `target_id`. Stacked windows follow their root
    /// when it moves and are rendered as one visual column.
    pub fn stack_group(&mut self, child_id: u64, target_id: u64, below: bool) -> bool {
        if child_id == target_id {
            return false;
        }
        let Some((target_parent, target_pos, target_width, target_h)) = self
            .panel_groups
            .iter()
            .find(|g| g.id == target_id)
            .map(|g| {
                (
                    g.stack_parent,
                    g.floating_pos,
                    g.floating_width,
                    Self::panel_group_height(g),
                )
            })
        else {
            return false;
        };
        if below || target_parent.is_some() {
            if let Some(child) = self.panel_groups.iter_mut().find(|g| g.id == child_id) {
                child.stack_parent = Some(target_id);
                child.zone = DockZone::Floating;
                child.floating_pos =
                    crate::panels::geometry::stacked_below(crate::panels::geometry::Slot {
                        pos: target_pos,
                        size: Vec2::new(target_width, target_h),
                    });
                child.floating_width = target_width;
            }
            self.status = "Stacked panel below target window".to_string();
        } else {
            // Place the dragged group above the target and make the target its child. Only safe
            // when the target is a stack root; otherwise fall back to stacking below.
            let child_h = self
                .panel_groups
                .iter()
                .find(|g| g.id == child_id)
                .map(Self::panel_group_height)
                .unwrap_or(160.0);
            if let Some(child) = self.panel_groups.iter_mut().find(|g| g.id == child_id) {
                child.stack_parent = None;
                child.zone = DockZone::Floating;
                child.floating_pos = target_pos;
                child.floating_width = target_width;
            }
            if let Some(target) = self.panel_groups.iter_mut().find(|g| g.id == target_id) {
                target.stack_parent = Some(child_id);
                target.floating_pos =
                    crate::panels::geometry::shifted_for_window_above(target_pos, child_h);
                target.floating_width = target_width;
            }
            self.status = "Stacked panel above target window".to_string();
        }
        true
    }

    pub fn detach_stack(&mut self, group_id: u64) {
        if let Some(g) = self.panel_groups.iter_mut().find(|g| g.id == group_id)
            && g.stack_parent.take().is_some()
        {
            g.floating_pos += Vec2::new(18.0, 18.0);
            g.zone = DockZone::Floating;
            self.status = "Detached panel from its window stack".to_string();
        }
    }

    pub fn snap_floating_pos(
        &self,
        group_id: u64,
        pos: egui::Pos2,
        size: Vec2,
        bounds: egui::Rect,
    ) -> egui::Pos2 {
        let others: Vec<crate::panels::geometry::Slot> = self
            .panel_groups
            .iter()
            .filter(|other| {
                other.id != group_id
                    && other.zone == DockZone::Floating
                    && other.stack_parent.is_none()
            })
            .map(|other| crate::panels::geometry::Slot {
                pos: other.floating_pos,
                size: Vec2::new(
                    other.floating_width,
                    if other.collapsed {
                        26.0
                    } else {
                        other.body_height + 30.0
                    },
                ),
            })
            .collect();
        crate::panels::geometry::snap_pos(pos, size, bounds, &others)
    }
    /// Freshly computed rectangles for every floating panel group, derived from app state
    /// rather than the published previous-frame list. Used by the canvas guard so a freshly
    /// unpinned window blocks canvas gestures in its very first frame, before the egui Area
    /// that draws it has published its rect back to `floating_window_rects`.
    pub fn floating_group_rects(&self) -> Vec<egui::Rect> {
        self.panel_groups
            .iter()
            .filter(|g| g.zone == DockZone::Floating && !g.tabs.is_empty())
            .map(|g| {
                let collapsed = g.collapsed;
                let fwidth = g.floating_width.max(160.0);
                let fheight = if collapsed {
                    24.0
                } else {
                    g.body_height + 28.0
                };
                egui::Rect::from_min_size(
                    g.floating_pos,
                    egui::Vec2::new(fwidth, fheight.max(60.0)),
                )
            })
            .collect()
    }
}
