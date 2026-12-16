//! Unified Command Registry (`CT-31` / `CT-32`): typed command classification,
//! precondition validation, UI-chrome vs document-mutation separation, and
//! canonical session execution shared by UI, CLI, MCP, and Command Palette.

use crate::app::FireCraft;
use crate::mcp;

/// Separates document-mutating commands from UI-only chrome commands (`CT-31`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandScope {
    /// Mutates the active [`crate::session::DocumentSession`] (increments revision / dirty state).
    DocumentMutation,
    /// Pure UI/viewport chrome state (zoom, view toggles, panel visibility).
    UiChrome,
    /// Read-only inspection query.
    ReadOnly,
}

/// Typed validation/execution error returned by [`CommandRegistry`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandError {
    UnknownCommand(String),
    PreconditionFailed(String),
    ExecutionFailed(String),
}

impl std::fmt::Display for CommandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownCommand(id) => write!(f, "Unknown command: {id}"),
            Self::PreconditionFailed(msg) | Self::ExecutionFailed(msg) => f.write_str(msg),
        }
    }
}

/// Metadata for a registered command ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandSpec {
    pub id: &'static str,
    pub description: &'static str,
    pub scope: CommandScope,
    pub requires_selection: bool,
}

/// Canonical registry bridging `app/` UI/automation commands with `crates/engine::CommandRegistry`.
pub struct CommandRegistry;

impl CommandRegistry {
    /// Executes `id` and reports the outcome in the status line.
    ///
    /// The one entry point the menus, the shortcut table and any other
    /// UI surface use, so a command behaves the same wherever it is
    /// triggered.
    pub fn run(app: &mut FireCraft, id: &str) {
        match Self::execute(app, id) {
            Ok(status) => app.status = status,
            Err(error) => app.status = error.to_string(),
        }
    }

    /// Returns the canonical `crates/engine` built-in command registry (`CT-31`).
    #[cfg(test)]
    pub fn core_builtins() -> ::engine::CommandRegistry {
        let mut registry = ::engine::CommandRegistry::new();
        let _ = ::engine::catalog::install(&mut registry);
        registry
    }

    /// Looks up a command's typed metadata, scope, and selection precondition.
    pub fn lookup(id: &str) -> Option<CommandSpec> {
        if let Some(&(_, desc)) = mcp::COMMAND_CATALOG.iter().find(|&&(cid, _)| cid == id) {
            return Some(CommandSpec {
                id: mcp::COMMAND_CATALOG
                    .iter()
                    .find(|&&(cid, _)| cid == id)
                    .map_or("", |&(cid, _)| cid),
                description: desc,
                scope: classify_scope(id),
                requires_selection: requires_selection(id),
            });
        }
        match id {
            "panel.intelligence" => Some(CommandSpec {
                id: "panel.intelligence",
                description: "Open Intelligence panel in bottom dock",
                scope: CommandScope::UiChrome,
                requires_selection: false,
            }),
            _ => None,
        }
    }

    /// Returns `true` when `id` is valid and its preconditions are met on `app`.
    pub fn is_enabled(app: &FireCraft, id: &str) -> bool {
        Self::validate(app, id).is_ok()
    }

    /// Validates that `id` is registered and its preconditions are satisfied.
    pub fn validate(app: &FireCraft, id: &str) -> Result<CommandSpec, CommandError> {
        let spec = Self::lookup(id).ok_or_else(|| CommandError::UnknownCommand(id.to_string()))?;
        if spec.requires_selection
            && app.selection.selected.is_none()
            && app.selection.set.is_empty()
        {
            return Err(CommandError::PreconditionFailed(format!(
                "Command '{id}' requires an active selection"
            )));
        }
        if id == "edit.undo" && app.session().undo.is_empty() {
            return Err(CommandError::PreconditionFailed(
                "Nothing to undo".to_string(),
            ));
        }
        if id == "edit.redo" && app.session().redo.is_empty() {
            return Err(CommandError::PreconditionFailed(
                "Nothing to redo".to_string(),
            ));
        }
        Ok(spec)
    }

    /// Executes `id` through the canonical `FireCraft` session path, returning a
    /// typed status message or [`CommandError`].
    pub fn execute(app: &mut FireCraft, id: &str) -> Result<String, CommandError> {
        let spec = Self::validate(app, id)?;
        if id == "panel.intelligence" {
            app.workspace.show_bottom_inspector = true;
            app.workspace.bottom_collapsed = false;
            app.workspace.bottom_tab = 2;
            return Ok("Opened Intelligence panel".to_string());
        }
        let rev_before = app.session().revision;
        let result =
            mcp::execute_catalog_command(app, id).map_err(CommandError::ExecutionFailed)?;
        if spec.scope == CommandScope::DocumentMutation && app.session().revision != rev_before {
            app.canvas.textures.clear();
        }
        Ok(result)
    }
}

fn classify_scope(id: &str) -> CommandScope {
    if id.starts_with("view.") || id == "web.toggleSlices" {
        CommandScope::UiChrome
    } else if matches!(id, "fonts.list" | "api.status" | "sdk.docs") {
        CommandScope::ReadOnly
    } else {
        CommandScope::DocumentMutation
    }
}

fn requires_selection(id: &str) -> bool {
    matches!(
        id,
        "edit.cut"
            | "edit.copy"
            | "edit.duplicate"
            | "edit.clone"
            | "edit.delete"
            | "object.group"
            | "object.ungroup"
            | "object.bringToFront"
            | "object.sendToBack"
            | "object.simplifyPath"
            | "object.toggleLock"
            | "path.join"
            | "path.split"
            | "path.union"
            | "path.intersect"
            | "path.punch"
            | "path.crop"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{Obj, Shape};
    use eframe::egui::{Color32, Vec2};

    #[test]
    fn command_registry_separates_document_mutations_from_ui_chrome() {
        let zoom = CommandRegistry::lookup("view.zoomIn").expect("view.zoomIn");
        assert_eq!(zoom.scope, CommandScope::UiChrome);
        assert!(!zoom.requires_selection);

        let intel = CommandRegistry::lookup("panel.intelligence").expect("panel.intelligence");
        assert_eq!(intel.scope, CommandScope::UiChrome);

        let del = CommandRegistry::lookup("edit.delete").expect("edit.delete");
        assert_eq!(del.scope, CommandScope::DocumentMutation);
        assert!(del.requires_selection);

        let fonts = CommandRegistry::lookup("fonts.list").expect("fonts.list");
        assert_eq!(fonts.scope, CommandScope::ReadOnly);
    }

    #[test]
    fn command_registry_validates_selection_and_undo_preconditions() {
        let mut app = FireCraft::new(None);
        app.clear_selection();

        assert!(!CommandRegistry::is_enabled(&app, "edit.delete"));
        assert!(!CommandRegistry::is_enabled(&app, "edit.undo"));
        assert!(matches!(
            CommandRegistry::execute(&mut app, "edit.delete"),
            Err(CommandError::PreconditionFailed(_))
        ));

        let idx = app.push_object(Obj::new(
            Shape::Rect {
                min: Vec2::ZERO,
                max: Vec2::new(40.0, 40.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::BLUE),
            None,
        ));
        app.select_single(Some(idx));
        assert!(CommandRegistry::is_enabled(&app, "edit.delete"));
        assert!(CommandRegistry::execute(&mut app, "edit.delete").is_ok());
        assert!(CommandRegistry::is_enabled(&app, "edit.undo"));
    }

    #[test]
    fn same_command_executes_identically_across_registry_and_mcp() {
        let mut a = FireCraft::new(None);
        let mut b = FireCraft::new(None);

        let res_a = CommandRegistry::execute(&mut a, "autoshape.pie").expect("registry exec");
        let res_b = mcp::execute_catalog_command(&mut b, "autoshape.pie").expect("mcp exec");
        assert_eq!(res_a, res_b);
        assert_eq!(
            a.doc().total_objects_on_page(),
            b.doc().total_objects_on_page()
        );

        let _core_reg = CommandRegistry::core_builtins();
        let core_sess = a.session().to_core_session();
        assert_eq!(core_sess.document().pages.len(), 1);
    }

    #[test]
    fn cross_surface_command_conformance_across_mcp_webos_and_registry() {
        let mut reg_app = FireCraft::new(None);
        let mut mcp_app = FireCraft::new(None);
        let mut webos_app = FireCraft::new(None);

        // Unknown command rejects consistently across Registry, MCP, and WebOS.
        assert!(matches!(
            CommandRegistry::execute(&mut reg_app, "nonexistent.op"),
            Err(CommandError::UnknownCommand(_))
        ));
        assert!(mcp::execute_catalog_command(&mut mcp_app, "nonexistent.op").is_err());
        let webos_err = webos_app.apply_host_request(&crate::host_client::HostRequest {
            request_id: Some("r1".into()),
            message_type: crate::host_client::HostRequestType::Apply,
            document_bytes: None,
            apply_name: Some("nonexistent.op".into()),
            apply_payload: None,
        });
        assert!(!webos_err.ok);

        // Known document mutation executes identically across all surfaces.
        CommandRegistry::execute(&mut reg_app, "autoshape.star").expect("reg star");
        mcp::execute_catalog_command(&mut mcp_app, "autoshape.star").expect("mcp star");
        let webos_ok = webos_app.apply_host_request(&crate::host_client::HostRequest {
            request_id: Some("r2".into()),
            message_type: crate::host_client::HostRequestType::Apply,
            document_bytes: None,
            apply_name: Some("autoshape.star".into()),
            apply_payload: None,
        });
        assert!(webos_ok.ok);
        assert_eq!(
            reg_app.doc().total_objects_on_page(),
            mcp_app.doc().total_objects_on_page()
        );
        assert_eq!(
            reg_app.doc().total_objects_on_page(),
            webos_app.doc().total_objects_on_page()
        );
    }

    #[test]
    fn guide_and_transparency_commands_are_undoable() {
        let mut app = FireCraft::new(None);
        app.doc_mut().page_mut().guides_v = vec![10.0];
        CommandRegistry::execute(&mut app, "document.clearGuides").expect("clear guides");
        assert!(app.doc().page().guides_v.is_empty());
        app.undo_action();
        assert_eq!(app.doc().page().guides_v, vec![10.0]);

        app.command_add_thirds_guides();
        assert_eq!(app.doc().page().guides_v.len(), 2);
        app.undo_action();
        assert_eq!(app.doc().page().guides_v, vec![10.0]);

        let transparent = app.doc().page().transparent_bg;
        CommandRegistry::execute(&mut app, "document.toggleTransparent").expect("toggle");
        assert_eq!(app.doc().page().transparent_bg, !transparent);
        app.undo_action();
        assert_eq!(app.doc().page().transparent_bg, transparent);
    }
}
