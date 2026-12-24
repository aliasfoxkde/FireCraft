//! AI chat state, context scope, and request management.
//!
//! Extracted from `app.rs` as part of CT-31 modularization.

/// Role in the AI chat transcript.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AiChatRole {
    User,
    Assistant,
}

/// One entry in the AI chat widget transcript.
#[derive(Clone, Debug)]
pub struct AiChatTurn {
    pub role: AiChatRole,
    pub text: String,
}

/// Scope the AI assistant uses when building its editor context.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AiContextScope {
    /// Only the selected object/area, or a doc summary when nothing is selected.
    #[default]
    Selection,
    /// The active page (size, dpi, layers, states).
    Page,
    /// The active document (page plus top-level layer names and object count).
    Document,
}

impl AiContextScope {
    pub const ALL: &'static [AiContextScope] = &[
        AiContextScope::Selection,
        AiContextScope::Page,
        AiContextScope::Document,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AiContextScope::Selection => "Selection",
            AiContextScope::Page => "Page",
            AiContextScope::Document => "Document",
        }
    }
}
