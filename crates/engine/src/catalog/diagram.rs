//! Canonical diagram workspace operations.

use crate::command::TypedCommand;
use crate::delta::Delta;
use crate::error::EngineError;
use crate::registry::CommandRegistry;
use doc::{DiagramWorkspace, Document};

/// Registers diagram commands in the shared document command catalog.
pub(crate) fn install(registry: &mut CommandRegistry) -> Result<(), EngineError> {
    registry.register(SetWorkspace)
}

struct SetWorkspace;

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SetWorkspacePayload {
    workspace: Option<DiagramWorkspace>,
}

impl TypedCommand for SetWorkspace {
    type Payload = SetWorkspacePayload;

    fn name(&self) -> &'static str {
        "diagram.setWorkspace"
    }

    fn apply(
        &self,
        document: &mut Document,
        payload: &Self::Payload,
    ) -> Result<Delta, EngineError> {
        if payload.workspace == document.diagram_workspace {
            return Ok(Delta::Noop);
        }
        if let Some(workspace) = &payload.workspace {
            let issues = diagram::validate_workspace(workspace);
            if issues
                .iter()
                .any(|issue| issue.severity == diagram::ValidationSeverity::Error)
            {
                return Err(EngineError::InvalidState {
                    name: self.name().to_owned(),
                    detail: format!("workspace failed validation ({} issues)", issues.len()),
                });
            }
        }
        let before = document.diagram_workspace.clone().map(Box::new);
        document.diagram_workspace = payload.workspace.clone();
        Ok(Delta::DiagramWorkspace { before })
    }
}
