//! Optional Diagram Studio: a semantic starter graph editor that emits ordinary FireCraft vectors.
//!
//! This first slice is intentionally small. The in-memory graph is not yet persisted with a
//! FireCraft document; the inserted vector group is. Full graph persistence, operations routed
//! through the canonical engine, subprocesses, data bindings and Visio/SVG codecs are tracked
//! in docs/planning/DIAGRAM-STUDIO-PLAN-2026-12-23.md.

use crate::app::FireCraft;
use crate::doc::{Obj, Shape};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use std::collections::{HashMap, HashSet, VecDeque};

pub mod mermaid;

pub const EXTENSION_ID: &str = "core.diagram-studio";
const DESIGN_WIDTH: f32 = 1000.0;
const DESIGN_HEIGHT: f32 = 650.0;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagramKind {
    Flowchart,
    OrgChart,
    MindMap,
    Network,
    UmlClass,
    FloorPlan,
    EntityRelationship,
    Swimlane,
    DataFlow,
    BpmnProcess,
    UmlSequence,
    StateMachine,
    C4Architecture,
    RackLayout,
    GanttTimeline,
    DataDashboard,
}

impl DiagramKind {
    pub const ALL: [Self; 16] = [
        Self::Flowchart,
        Self::OrgChart,
        Self::MindMap,
        Self::Network,
        Self::UmlClass,
        Self::FloorPlan,
        Self::EntityRelationship,
        Self::Swimlane,
        Self::DataFlow,
        Self::BpmnProcess,
        Self::UmlSequence,
        Self::StateMachine,
        Self::C4Architecture,
        Self::RackLayout,
        Self::GanttTimeline,
        Self::DataDashboard,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Flowchart => "Flowchart",
            Self::OrgChart => "Org chart",
            Self::MindMap => "Mind map",
            Self::Network => "Network",
            Self::UmlClass => "UML class",
            Self::FloorPlan => "Floor plan",
            Self::EntityRelationship => "ER diagram",
            Self::Swimlane => "Swimlane",
            Self::DataFlow => "Data flow",
            Self::BpmnProcess => "BPMN process",
            Self::UmlSequence => "UML sequence",
            Self::StateMachine => "State machine",
            Self::C4Architecture => "C4 architecture",
            Self::RackLayout => "Rack layout",
            Self::GanttTimeline => "Gantt timeline",
            Self::DataDashboard => "Data dashboard",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Flowchart => "Process steps, decisions and labeled outcomes.",
            Self::OrgChart => "Reporting structure and teams.",
            Self::MindMap => "Central topic with connected branches.",
            Self::Network => "Devices, services and topology links.",
            Self::UmlClass => "Classes and typed relationships.",
            Self::FloorPlan => "Rooms and basic space planning.",
            Self::EntityRelationship => "Entities and relationships.",
            Self::Swimlane => "Process stages grouped by responsibility.",
            Self::DataFlow => "Sources, transformations and destinations.",
            Self::BpmnProcess => "Start events, tasks, gateways and subprocesses.",
            Self::UmlSequence => "Participants and message exchanges.",
            Self::StateMachine => "States, transitions and terminal states.",
            Self::C4Architecture => "People, software systems, containers and data stores.",
            Self::RackLayout => "Rack elevations and equipment placement.",
            Self::GanttTimeline => "Project tasks, milestones and dependencies.",
            Self::DataDashboard => "Data sources, metrics and visualization panels.",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagramNodeKind {
    Start,
    Process,
    Decision,
    End,
    Subprocess,
    Person,
    Topic,
    Device,
    Class,
    Entity,
    Room,
    DataStore,
    Service,
}

#[derive(Clone, Debug)]
pub struct DiagramNode {
    pub id: u64,
    pub kind: DiagramNodeKind,
    pub label: String,
    /// Top-left position in the 1000 × 650 design coordinate space.
    pub position: Vec2,
    pub size: Vec2,
    /// Reserved for the subprocess/child-diagram relationship.
    pub child_diagram_id: Option<String>,
}

#[derive(Clone, Debug)]
pub struct DiagramEdge {
    pub id: u64,
    pub from: u64,
    pub to: u64,
    pub label: String,
}

#[derive(Clone, Debug)]
pub struct DiagramModel {
    pub id: String,
    pub title: String,
    pub kind: DiagramKind,
    pub nodes: Vec<DiagramNode>,
    pub edges: Vec<DiagramEdge>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ValidationSeverity {
    Error,
    Warning,
}

#[derive(Clone, Debug)]
pub struct ValidationIssue {
    pub severity: ValidationSeverity,
    pub code: &'static str,
    pub message: String,
}

impl DiagramNodeKind {
    pub const ALL: [Self; 13] = [
        Self::Start,
        Self::Process,
        Self::Decision,
        Self::End,
        Self::Subprocess,
        Self::Person,
        Self::Service,
        Self::DataStore,
        Self::Entity,
        Self::Class,
        Self::Topic,
        Self::Device,
        Self::Room,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Start => "Start",
            Self::Process => "Process",
            Self::Decision => "Decision",
            Self::End => "End",
            Self::Subprocess => "Subprocess",
            Self::Person => "Person",
            Self::Topic => "Topic",
            Self::Device => "Device",
            Self::Class => "Class",
            Self::Entity => "Entity",
            Self::Room => "Room",
            Self::DataStore => "Data store",
            Self::Service => "Service",
        }
    }
}

#[derive(Clone, Debug)]
pub struct DiagramStudioState {
    pub open: bool,
    pub fullscreen: bool,
    pub minimized: bool,
    pub floating_pos: Option<Pos2>,
    pub floating_size: Vec2,
    pub inspector_open: bool,
    pub show_grid: bool,
    pub show_numbers: bool,
    pub selected_kind: DiagramKind,
    pub model: Option<DiagramModel>,
    pub selected_node: Option<u64>,
    pub selected_edge: Option<u64>,
    pub connector_target: Option<u64>,
    pub connector_label: String,
    /// Parent diagrams and the selected subprocess node used for in-memory drill-down.
    pub parent_models: Vec<(DiagramModel, Option<u64>)>,
    /// Child diagrams remain available while navigating within the current studio session.
    pub child_diagrams: HashMap<String, DiagramModel>,
    pub issues: Vec<ValidationIssue>,
    pub status: String,
    pub mermaid_open: bool,
    pub mermaid_code: String,
    pub mermaid_error: Option<String>,
}

impl Default for DiagramStudioState {
    fn default() -> Self {
        Self {
            open: false,
            fullscreen: false,
            minimized: false,
            floating_pos: None,
            floating_size: Vec2::new(1080.0, 720.0),
            inspector_open: true,
            show_grid: true,
            show_numbers: true,
            selected_kind: DiagramKind::Flowchart,
            model: None,
            selected_node: None,
            selected_edge: None,
            connector_target: None,
            connector_label: String::new(),
            parent_models: Vec::new(),
            child_diagrams: HashMap::new(),
            issues: Vec::new(),
            status: "Choose a diagram type and create a starter template.".to_owned(),
            mermaid_open: false,
            mermaid_code: mermaid::SAMPLE_FLOWCHART.to_owned(),
            mermaid_error: None,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn node(
    id: u64,
    kind: DiagramNodeKind,
    label: &str,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
) -> DiagramNode {
    DiagramNode {
        id,
        kind,
        label: label.to_owned(),
        position: Vec2::new(x, y),
        size: Vec2::new(width, height),
        child_diagram_id: None,
    }
}

fn edge(id: u64, from: u64, to: u64, label: &str) -> DiagramEdge {
    DiagramEdge {
        id,
        from,
        to,
        label: label.to_owned(),
    }
}

/// Builds a starter graph whose nodes and edges are real semantic records, not just a screenshot.
pub fn starter_template(kind: DiagramKind) -> DiagramModel {
    let (nodes, edges) = match kind {
        DiagramKind::Flowchart => (
            vec![
                node(1, DiagramNodeKind::Start, "Start", 430.0, 30.0, 140.0, 56.0),
                node(
                    2,
                    DiagramNodeKind::Process,
                    "Review request",
                    400.0,
                    145.0,
                    200.0,
                    66.0,
                ),
                node(
                    3,
                    DiagramNodeKind::Decision,
                    "Approved?",
                    420.0,
                    280.0,
                    160.0,
                    92.0,
                ),
                node(
                    4,
                    DiagramNodeKind::Process,
                    "Notify requester",
                    80.0,
                    475.0,
                    200.0,
                    66.0,
                ),
                node(
                    5,
                    DiagramNodeKind::Subprocess,
                    "Provision access",
                    720.0,
                    475.0,
                    200.0,
                    66.0,
                ),
                node(
                    6,
                    DiagramNodeKind::End,
                    "Complete",
                    430.0,
                    565.0,
                    140.0,
                    56.0,
                ),
            ],
            vec![
                edge(1, 1, 2, ""),
                edge(2, 2, 3, ""),
                edge(3, 3, 4, "No"),
                edge(4, 3, 5, "Yes"),
                edge(5, 4, 6, ""),
                edge(6, 5, 6, ""),
            ],
        ),
        DiagramKind::OrgChart => (
            vec![
                node(
                    1,
                    DiagramNodeKind::Person,
                    "Chief executive",
                    420.0,
                    35.0,
                    180.0,
                    64.0,
                ),
                node(
                    2,
                    DiagramNodeKind::Person,
                    "Operations",
                    170.0,
                    210.0,
                    170.0,
                    62.0,
                ),
                node(
                    3,
                    DiagramNodeKind::Person,
                    "Engineering",
                    660.0,
                    210.0,
                    170.0,
                    62.0,
                ),
                node(
                    4,
                    DiagramNodeKind::Person,
                    "Support",
                    70.0,
                    390.0,
                    160.0,
                    62.0,
                ),
                node(
                    5,
                    DiagramNodeKind::Person,
                    "Finance",
                    270.0,
                    390.0,
                    160.0,
                    62.0,
                ),
                node(
                    6,
                    DiagramNodeKind::Person,
                    "Platform",
                    570.0,
                    390.0,
                    160.0,
                    62.0,
                ),
                node(
                    7,
                    DiagramNodeKind::Person,
                    "Applications",
                    770.0,
                    390.0,
                    160.0,
                    62.0,
                ),
            ],
            vec![
                edge(1, 1, 2, ""),
                edge(2, 1, 3, ""),
                edge(3, 2, 4, ""),
                edge(4, 2, 5, ""),
                edge(5, 3, 6, ""),
                edge(6, 3, 7, ""),
            ],
        ),
        DiagramKind::MindMap => (
            vec![
                node(
                    1,
                    DiagramNodeKind::Topic,
                    "Platform",
                    420.0,
                    270.0,
                    170.0,
                    76.0,
                ),
                node(
                    2,
                    DiagramNodeKind::Topic,
                    "People",
                    100.0,
                    70.0,
                    160.0,
                    64.0,
                ),
                node(
                    3,
                    DiagramNodeKind::Topic,
                    "Products",
                    720.0,
                    70.0,
                    160.0,
                    64.0,
                ),
                node(
                    4,
                    DiagramNodeKind::Topic,
                    "Operations",
                    100.0,
                    500.0,
                    160.0,
                    64.0,
                ),
                node(
                    5,
                    DiagramNodeKind::Topic,
                    "Technology",
                    720.0,
                    500.0,
                    160.0,
                    64.0,
                ),
            ],
            vec![
                edge(1, 1, 2, ""),
                edge(2, 1, 3, ""),
                edge(3, 1, 4, ""),
                edge(4, 1, 5, ""),
            ],
        ),
        DiagramKind::Network => (
            vec![
                node(
                    1,
                    DiagramNodeKind::Service,
                    "Internet",
                    430.0,
                    25.0,
                    140.0,
                    58.0,
                ),
                node(
                    2,
                    DiagramNodeKind::Device,
                    "Edge router",
                    410.0,
                    155.0,
                    180.0,
                    68.0,
                ),
                node(
                    3,
                    DiagramNodeKind::Device,
                    "Core switch",
                    410.0,
                    300.0,
                    180.0,
                    68.0,
                ),
                node(
                    4,
                    DiagramNodeKind::Device,
                    "Application servers",
                    80.0,
                    485.0,
                    220.0,
                    72.0,
                ),
                node(
                    5,
                    DiagramNodeKind::Device,
                    "Workstations",
                    390.0,
                    485.0,
                    220.0,
                    72.0,
                ),
                node(
                    6,
                    DiagramNodeKind::Device,
                    "Wireless access",
                    700.0,
                    485.0,
                    220.0,
                    72.0,
                ),
            ],
            vec![
                edge(1, 1, 2, "WAN"),
                edge(2, 2, 3, "LAN"),
                edge(3, 3, 4, "VLAN 10"),
                edge(4, 3, 5, "VLAN 20"),
                edge(5, 3, 6, "VLAN 30"),
            ],
        ),
        DiagramKind::UmlClass => (
            vec![
                node(
                    1,
                    DiagramNodeKind::Class,
                    "Account",
                    370.0,
                    60.0,
                    240.0,
                    95.0,
                ),
                node(2, DiagramNodeKind::Class, "User", 80.0, 365.0, 240.0, 95.0),
                node(
                    3,
                    DiagramNodeKind::Class,
                    "Subscription",
                    680.0,
                    365.0,
                    240.0,
                    95.0,
                ),
            ],
            vec![edge(1, 2, 1, "owns 1..*"), edge(2, 1, 3, "has 0..*")],
        ),
        DiagramKind::FloorPlan => (
            vec![
                node(
                    1,
                    DiagramNodeKind::Room,
                    "Reception",
                    80.0,
                    80.0,
                    260.0,
                    180.0,
                ),
                node(
                    2,
                    DiagramNodeKind::Room,
                    "Open office",
                    370.0,
                    80.0,
                    540.0,
                    300.0,
                ),
                node(
                    3,
                    DiagramNodeKind::Room,
                    "Meeting room",
                    80.0,
                    290.0,
                    260.0,
                    220.0,
                ),
                node(
                    4,
                    DiagramNodeKind::Room,
                    "Kitchen",
                    370.0,
                    410.0,
                    240.0,
                    120.0,
                ),
                node(
                    5,
                    DiagramNodeKind::Room,
                    "Storage",
                    640.0,
                    410.0,
                    270.0,
                    120.0,
                ),
            ],
            vec![],
        ),
        DiagramKind::EntityRelationship => (
            vec![
                node(
                    1,
                    DiagramNodeKind::Entity,
                    "Customer",
                    60.0,
                    245.0,
                    190.0,
                    80.0,
                ),
                node(
                    2,
                    DiagramNodeKind::Entity,
                    "Order",
                    350.0,
                    80.0,
                    190.0,
                    80.0,
                ),
                node(
                    3,
                    DiagramNodeKind::Entity,
                    "Order item",
                    350.0,
                    410.0,
                    190.0,
                    80.0,
                ),
                node(
                    4,
                    DiagramNodeKind::Entity,
                    "Product",
                    690.0,
                    410.0,
                    190.0,
                    80.0,
                ),
            ],
            vec![
                edge(1, 1, 2, "1 to many"),
                edge(2, 2, 3, "contains"),
                edge(3, 4, 3, "1 to many"),
            ],
        ),
        DiagramKind::Swimlane => (
            vec![
                node(1, DiagramNodeKind::Start, "Start", 40.0, 60.0, 130.0, 54.0),
                node(
                    2,
                    DiagramNodeKind::Process,
                    "Submit request",
                    220.0,
                    60.0,
                    180.0,
                    64.0,
                ),
                node(
                    3,
                    DiagramNodeKind::Process,
                    "Review request",
                    450.0,
                    60.0,
                    180.0,
                    64.0,
                ),
                node(
                    4,
                    DiagramNodeKind::Decision,
                    "Approved?",
                    690.0,
                    45.0,
                    150.0,
                    92.0,
                ),
                node(5, DiagramNodeKind::End, "End", 850.0, 60.0, 120.0, 54.0),
                node(
                    6,
                    DiagramNodeKind::Process,
                    "Resolve and close",
                    450.0,
                    355.0,
                    180.0,
                    64.0,
                ),
            ],
            vec![
                edge(1, 1, 2, ""),
                edge(2, 2, 3, ""),
                edge(3, 3, 4, ""),
                edge(4, 4, 5, "Yes"),
                edge(5, 4, 6, "No"),
            ],
        ),
        DiagramKind::DataFlow => (
            vec![
                node(
                    1,
                    DiagramNodeKind::DataStore,
                    "Source data",
                    65.0,
                    270.0,
                    185.0,
                    78.0,
                ),
                node(
                    2,
                    DiagramNodeKind::Process,
                    "Transform",
                    335.0,
                    270.0,
                    185.0,
                    78.0,
                ),
                node(
                    3,
                    DiagramNodeKind::DataStore,
                    "Warehouse",
                    605.0,
                    270.0,
                    185.0,
                    78.0,
                ),
                node(
                    4,
                    DiagramNodeKind::Service,
                    "Dashboard",
                    810.0,
                    270.0,
                    150.0,
                    78.0,
                ),
            ],
            vec![
                edge(1, 1, 2, "records"),
                edge(2, 2, 3, "validated data"),
                edge(3, 3, 4, "metrics"),
            ],
        ),
        DiagramKind::BpmnProcess => (
            vec![
                node(
                    1,
                    DiagramNodeKind::Start,
                    "Message received",
                    60.0,
                    270.0,
                    150.0,
                    60.0,
                ),
                node(
                    2,
                    DiagramNodeKind::Process,
                    "Validate request",
                    285.0,
                    270.0,
                    180.0,
                    70.0,
                ),
                node(
                    3,
                    DiagramNodeKind::Decision,
                    "Valid?",
                    550.0,
                    255.0,
                    150.0,
                    100.0,
                ),
                node(
                    4,
                    DiagramNodeKind::Subprocess,
                    "Fulfil order",
                    780.0,
                    120.0,
                    180.0,
                    75.0,
                ),
                node(
                    5,
                    DiagramNodeKind::Process,
                    "Send rejection",
                    780.0,
                    430.0,
                    180.0,
                    70.0,
                ),
                node(
                    6,
                    DiagramNodeKind::End,
                    "Complete",
                    780.0,
                    565.0,
                    160.0,
                    56.0,
                ),
            ],
            vec![
                edge(1, 1, 2, ""),
                edge(2, 2, 3, ""),
                edge(3, 3, 4, "Yes"),
                edge(4, 3, 5, "No"),
                edge(5, 4, 6, ""),
                edge(6, 5, 6, ""),
            ],
        ),
        DiagramKind::UmlSequence => (
            vec![
                node(
                    1,
                    DiagramNodeKind::Person,
                    "Customer",
                    40.0,
                    50.0,
                    170.0,
                    58.0,
                ),
                node(
                    2,
                    DiagramNodeKind::Service,
                    "Web app",
                    285.0,
                    50.0,
                    170.0,
                    58.0,
                ),
                node(3, DiagramNodeKind::Service, "API", 530.0, 50.0, 170.0, 58.0),
                node(
                    4,
                    DiagramNodeKind::DataStore,
                    "Database",
                    775.0,
                    50.0,
                    170.0,
                    58.0,
                ),
            ],
            vec![
                edge(1, 1, 2, "Submit"),
                edge(2, 2, 3, "Request"),
                edge(3, 3, 4, "Query"),
                edge(4, 4, 3, "Result"),
                edge(5, 3, 2, "Response"),
            ],
        ),
        DiagramKind::StateMachine => (
            vec![
                node(
                    1,
                    DiagramNodeKind::Start,
                    "Initial",
                    70.0,
                    290.0,
                    130.0,
                    56.0,
                ),
                node(
                    2,
                    DiagramNodeKind::Process,
                    "Draft",
                    285.0,
                    285.0,
                    150.0,
                    66.0,
                ),
                node(
                    3,
                    DiagramNodeKind::Decision,
                    "Validated?",
                    530.0,
                    265.0,
                    160.0,
                    100.0,
                ),
                node(
                    4,
                    DiagramNodeKind::Process,
                    "Published",
                    785.0,
                    155.0,
                    160.0,
                    66.0,
                ),
                node(
                    5,
                    DiagramNodeKind::Process,
                    "Rejected",
                    785.0,
                    420.0,
                    160.0,
                    66.0,
                ),
                node(6, DiagramNodeKind::End, "Final", 785.0, 555.0, 130.0, 56.0),
            ],
            vec![
                edge(1, 1, 2, "create"),
                edge(2, 2, 3, "submit"),
                edge(3, 3, 4, "yes"),
                edge(4, 3, 5, "no"),
                edge(5, 4, 6, "archive"),
                edge(6, 5, 2, "revise"),
            ],
        ),
        DiagramKind::C4Architecture => (
            vec![
                node(
                    1,
                    DiagramNodeKind::Person,
                    "Customer",
                    70.0,
                    270.0,
                    160.0,
                    64.0,
                ),
                node(
                    2,
                    DiagramNodeKind::Service,
                    "Web application",
                    330.0,
                    255.0,
                    190.0,
                    76.0,
                ),
                node(
                    3,
                    DiagramNodeKind::Service,
                    "Order API",
                    620.0,
                    120.0,
                    180.0,
                    72.0,
                ),
                node(
                    4,
                    DiagramNodeKind::Service,
                    "Identity service",
                    620.0,
                    400.0,
                    180.0,
                    72.0,
                ),
                node(
                    5,
                    DiagramNodeKind::DataStore,
                    "Order database",
                    850.0,
                    255.0,
                    140.0,
                    76.0,
                ),
            ],
            vec![
                edge(1, 1, 2, "uses"),
                edge(2, 2, 3, "HTTPS"),
                edge(3, 2, 4, "OIDC"),
                edge(4, 3, 5, "SQL"),
            ],
        ),
        DiagramKind::RackLayout => (
            vec![
                node(
                    1,
                    DiagramNodeKind::Device,
                    "Core switch · U01–U02",
                    330.0,
                    40.0,
                    340.0,
                    70.0,
                ),
                node(
                    2,
                    DiagramNodeKind::Device,
                    "Patch panel · U03",
                    330.0,
                    125.0,
                    340.0,
                    55.0,
                ),
                node(
                    3,
                    DiagramNodeKind::Device,
                    "Firewall · U04–U05",
                    330.0,
                    195.0,
                    340.0,
                    70.0,
                ),
                node(
                    4,
                    DiagramNodeKind::Device,
                    "Compute · U06–U12",
                    330.0,
                    280.0,
                    340.0,
                    150.0,
                ),
                node(
                    5,
                    DiagramNodeKind::Device,
                    "UPS · U13–U16",
                    330.0,
                    445.0,
                    340.0,
                    110.0,
                ),
            ],
            vec![],
        ),
        DiagramKind::GanttTimeline => (
            vec![
                node(
                    1,
                    DiagramNodeKind::Process,
                    "Discovery",
                    80.0,
                    90.0,
                    180.0,
                    64.0,
                ),
                node(
                    2,
                    DiagramNodeKind::Process,
                    "Design",
                    300.0,
                    190.0,
                    220.0,
                    64.0,
                ),
                node(
                    3,
                    DiagramNodeKind::Process,
                    "Implementation",
                    560.0,
                    290.0,
                    250.0,
                    64.0,
                ),
                node(
                    4,
                    DiagramNodeKind::Process,
                    "Testing",
                    650.0,
                    390.0,
                    180.0,
                    64.0,
                ),
                node(
                    5,
                    DiagramNodeKind::End,
                    "Release",
                    840.0,
                    500.0,
                    120.0,
                    56.0,
                ),
            ],
            vec![
                edge(1, 1, 2, "FS"),
                edge(2, 2, 3, "FS"),
                edge(3, 3, 4, "FS"),
                edge(4, 4, 5, "FS"),
            ],
        ),
        DiagramKind::DataDashboard => (
            vec![
                node(
                    1,
                    DiagramNodeKind::DataStore,
                    "Sales data",
                    60.0,
                    245.0,
                    170.0,
                    76.0,
                ),
                node(
                    2,
                    DiagramNodeKind::Process,
                    "Aggregate metrics",
                    300.0,
                    245.0,
                    190.0,
                    76.0,
                ),
                node(
                    3,
                    DiagramNodeKind::Service,
                    "Revenue by month",
                    560.0,
                    80.0,
                    190.0,
                    110.0,
                ),
                node(
                    4,
                    DiagramNodeKind::Service,
                    "Orders by region",
                    560.0,
                    250.0,
                    190.0,
                    110.0,
                ),
                node(
                    5,
                    DiagramNodeKind::Service,
                    "Conversion trend",
                    560.0,
                    420.0,
                    190.0,
                    110.0,
                ),
                node(
                    6,
                    DiagramNodeKind::Service,
                    "Executive summary",
                    800.0,
                    245.0,
                    170.0,
                    76.0,
                ),
            ],
            vec![
                edge(1, 1, 2, "records"),
                edge(2, 2, 3, "series"),
                edge(3, 2, 4, "series"),
                edge(4, 2, 5, "series"),
                edge(5, 3, 6, "KPIs"),
                edge(6, 4, 6, ""),
                edge(7, 5, 6, ""),
            ],
        ),
    };
    DiagramModel {
        id: format!(
            "diagram.{}",
            kind.label().to_ascii_lowercase().replace(' ', "-")
        ),
        title: format!("{} — starter", kind.label()),
        kind,
        nodes,
        edges,
    }
}

fn open_selected_subprocess(studio: &mut DiagramStudioState) -> bool {
    let Some(selected_id) = studio.selected_node else {
        return false;
    };
    let (child_id, child_title) = {
        let Some(parent) = studio.model.as_mut() else {
            return false;
        };
        let parent_id = parent.id.clone();
        let Some(node) = parent.nodes.iter_mut().find(|node| node.id == selected_id) else {
            return false;
        };
        if node.kind != DiagramNodeKind::Subprocess {
            return false;
        }
        let child_id = node
            .child_diagram_id
            .get_or_insert_with(|| format!("{}.subprocess.{}", parent_id, selected_id))
            .clone();
        (child_id, node.label.clone())
    };
    let Some(parent) = studio.model.take() else {
        return false;
    };
    let child = studio.child_diagrams.remove(&child_id).unwrap_or_else(|| {
        let mut child = starter_template(DiagramKind::Flowchart);
        child.id = child_id;
        child.title = format!("{child_title} — subprocess");
        child
    });
    studio.parent_models.push((parent, Some(selected_id)));
    studio.model = Some(child);
    studio.selected_node = None;
    studio.issues = studio
        .model
        .as_ref()
        .map_or_else(Vec::new, validate_diagram);
    studio.status =
        "Opened subprocess. Changes are retained for this Diagram Studio session.".to_owned();
    true
}

fn return_to_parent(studio: &mut DiagramStudioState) -> bool {
    if studio.parent_models.is_empty() {
        return false;
    }
    if let Some(child) = studio.model.take() {
        studio.child_diagrams.insert(child.id.clone(), child);
    }
    let Some((parent, selected_node)) = studio.parent_models.pop() else {
        return false;
    };
    studio.model = Some(parent);
    studio.selected_node = selected_node;
    studio.issues = studio
        .model
        .as_ref()
        .map_or_else(Vec::new, validate_diagram);
    studio.status = "Returned to parent diagram.".to_owned();
    true
}

fn node_center(node: &DiagramNode) -> Vec2 {
    node.position + node.size * 0.5
}

fn find_node(model: &DiagramModel, id: u64) -> Option<&DiagramNode> {
    model.nodes.iter().find(|node| node.id == id)
}

pub fn validate_diagram(model: &DiagramModel) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    let mut ids = HashSet::new();
    let mut edge_ids = HashSet::new();
    let mut indegree: HashMap<u64, usize> = HashMap::new();
    let mut outgoing: HashMap<u64, Vec<u64>> = HashMap::new();

    for item in &model.nodes {
        if !ids.insert(item.id) {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Error,
                code: "graph.duplicate-node-id",
                message: format!("Node ID {} is duplicated.", item.id),
            });
        }
        if item.label.trim().is_empty() {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Warning,
                code: "graph.empty-label",
                message: format!("Node {} has no label.", item.id),
            });
        }
        if !item.position.x.is_finite()
            || !item.position.y.is_finite()
            || !item.size.x.is_finite()
            || !item.size.y.is_finite()
            || item.size.x <= 0.0
            || item.size.y <= 0.0
        {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Error,
                code: "graph.invalid-geometry",
                message: format!("Node {} has invalid position or dimensions.", item.id),
            });
        }
        if model.kind == DiagramKind::FloorPlan
            && item.kind == DiagramNodeKind::Room
            && (item.size.x < 32.0 || item.size.y < 32.0)
        {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Warning,
                code: "floorplan.room-too-small",
                message: format!("Room '{}' is smaller than the starter minimum.", item.label),
            });
        }
    }

    for item in &model.edges {
        if !edge_ids.insert(item.id) {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Error,
                code: "graph.duplicate-edge-id",
                message: format!("Edge ID {} is duplicated.", item.id),
            });
        }
        if !ids.contains(&item.from) || !ids.contains(&item.to) {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Error,
                code: "graph.dangling-edge",
                message: format!(
                    "Edge {} references a missing node ({} → {}).",
                    item.id, item.from, item.to
                ),
            });
            continue;
        }
        if item.from == item.to {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Error,
                code: "graph.self-edge",
                message: format!("Edge {} connects a node to itself.", item.id),
            });
            continue;
        }
        *indegree.entry(item.to).or_insert(0) += 1;
        outgoing.entry(item.from).or_default().push(item.to);
    }

    if model.kind == DiagramKind::Flowchart {
        let starts: Vec<u64> = model
            .nodes
            .iter()
            .filter(|n| n.kind == DiagramNodeKind::Start)
            .map(|n| n.id)
            .collect();
        let ends: Vec<u64> = model
            .nodes
            .iter()
            .filter(|n| n.kind == DiagramNodeKind::End)
            .map(|n| n.id)
            .collect();
        if starts.len() != 1 {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Error,
                code: "flowchart.start-count",
                message: format!("Expected one start node; found {}.", starts.len()),
            });
        }
        if ends.is_empty() {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Error,
                code: "flowchart.no-end",
                message: "The flowchart has no terminal end node.".to_owned(),
            });
        }
        for decision in model
            .nodes
            .iter()
            .filter(|n| n.kind == DiagramNodeKind::Decision)
        {
            let branch_count = outgoing.get(&decision.id).map_or(0, Vec::len);
            if branch_count < 2 {
                issues.push(ValidationIssue {
                    severity: ValidationSeverity::Warning,
                    code: "flowchart.decision-branches",
                    message: format!(
                        "Decision '{}' has fewer than two outgoing branches.",
                        decision.label
                    ),
                });
            }
        }
        if let (Some(start), false) = (starts.first(), ends.is_empty()) {
            let mut seen = HashSet::new();
            let mut queue = VecDeque::from([*start]);
            while let Some(current) = queue.pop_front() {
                if !seen.insert(current) {
                    continue;
                }
                for next in outgoing.get(&current).into_iter().flatten() {
                    queue.push_back(*next);
                }
            }
            if !ends.iter().any(|end| seen.contains(end)) {
                issues.push(ValidationIssue {
                    severity: ValidationSeverity::Error,
                    code: "flowchart.end-unreachable",
                    message: "No end node is reachable from the start.".to_owned(),
                });
            }
        }
    }

    if model.kind == DiagramKind::OrgChart {
        let roots = model
            .nodes
            .iter()
            .filter(|n| !indegree.contains_key(&n.id))
            .count();
        if model.nodes.len() > 1 && roots != 1 {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Error,
                code: "orgchart.root-count",
                message: format!("Expected one reporting root; found {roots}."),
            });
        }
        if indegree.values().any(|count| *count > 1) {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Error,
                code: "orgchart.multiple-managers",
                message: "A person has more than one direct manager in single-manager mode."
                    .to_owned(),
            });
        }
        let mut remaining: HashMap<u64, usize> = model
            .nodes
            .iter()
            .map(|n| (n.id, indegree.get(&n.id).copied().unwrap_or(0)))
            .collect();
        let mut queue: VecDeque<u64> = remaining
            .iter()
            .filter_map(|(id, degree)| (*degree == 0).then_some(*id))
            .collect();
        let mut visited = 0usize;
        while let Some(current) = queue.pop_front() {
            visited += 1;
            for next in outgoing.get(&current).into_iter().flatten() {
                if let Some(degree) = remaining.get_mut(next) {
                    *degree = degree.saturating_sub(1);
                    if *degree == 0 {
                        queue.push_back(*next);
                    }
                }
            }
        }
        if visited < model.nodes.len() {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Error,
                code: "orgchart.reporting-cycle",
                message: "The reporting graph contains a cycle.".to_owned(),
            });
        }
    }

    for item in &model.nodes {
        if !outgoing.contains_key(&item.id)
            && !indegree.contains_key(&item.id)
            && model.nodes.len() > 1
        {
            issues.push(ValidationIssue {
                severity: ValidationSeverity::Warning,
                code: "graph.isolated-node",
                message: format!("Node '{}' is not connected.", item.label),
            });
        }
    }
    issues
}

fn node_color(kind: DiagramNodeKind) -> Color32 {
    match kind {
        DiagramNodeKind::Start => Color32::from_rgb(220, 244, 226),
        DiagramNodeKind::End => Color32::from_rgb(250, 226, 226),
        DiagramNodeKind::Decision => Color32::from_rgb(255, 243, 213),
        DiagramNodeKind::Person => Color32::from_rgb(225, 237, 251),
        DiagramNodeKind::Topic => Color32::from_rgb(235, 230, 250),
        DiagramNodeKind::Device => Color32::from_rgb(220, 239, 246),
        DiagramNodeKind::Room => Color32::from_rgb(246, 247, 249),
        DiagramNodeKind::Entity | DiagramNodeKind::Class => Color32::from_rgb(240, 242, 246),
        DiagramNodeKind::DataStore => Color32::from_rgb(228, 237, 248),
        DiagramNodeKind::Service => Color32::from_rgb(230, 241, 237),
        DiagramNodeKind::Process | DiagramNodeKind::Subprocess => Color32::from_rgb(242, 243, 245),
    }
}

fn node_border(kind: DiagramNodeKind) -> Color32 {
    match kind {
        DiagramNodeKind::Start => Color32::from_rgb(51, 133, 83),
        DiagramNodeKind::End => Color32::from_rgb(160, 73, 73),
        DiagramNodeKind::Decision => Color32::from_rgb(158, 124, 44),
        _ => Color32::from_rgb(82, 91, 106),
    }
}

fn node_display_index(model: &DiagramModel, id: u64) -> Option<usize> {
    model.nodes.iter().position(|n| n.id == id).map(|i| i + 1)
}

fn node_display_label(model: &DiagramModel, id: u64) -> String {
    let Some(node) = find_node(model, id) else {
        return "Missing".to_owned();
    };
    let idx = node_display_index(model, id).unwrap_or(0);
    format!("#{idx} {}", node.label)
}

fn has_reverse_edge(model: &DiagramModel, current: &DiagramEdge) -> bool {
    model
        .edges
        .iter()
        .any(|other| other.id != current.id && other.from == current.to && other.to == current.from)
}

fn dist_to_segment(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let len_sq = ab.length_sq();
    if len_sq <= f32::EPSILON {
        return p.distance(a);
    }
    let t = ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

fn sequence_message_y(index: usize, total: usize, top: f32, bottom: f32) -> f32 {
    if total == 0 {
        return top;
    }
    let span = (bottom - top).max(60.0);
    let step = (span / (total as f32 + 1.0)).clamp(30.0, 74.0);
    (top + step * (index as f32 + 1.0)).min(bottom - 10.0)
}

fn remove_connector(model: &mut DiagramModel, edge_id: u64) -> bool {
    let before = model.edges.len();
    model.edges.retain(|e| e.id != edge_id);
    model.edges.len() != before
}

fn reverse_connector(model: &mut DiagramModel, edge_id: u64) -> bool {
    let Some(edge) = model.edges.iter_mut().find(|e| e.id == edge_id) else {
        return false;
    };
    std::mem::swap(&mut edge.from, &mut edge.to);
    true
}

fn remove_node(model: &mut DiagramModel, node_id: u64) -> bool {
    let before = model.nodes.len();
    model.nodes.retain(|n| n.id != node_id);
    if model.nodes.len() == before {
        return false;
    }
    model.edges.retain(|e| e.from != node_id && e.to != node_id);
    true
}

fn duplicate_node(model: &mut DiagramModel, node_id: u64) -> Option<u64> {
    let source = model.nodes.iter().find(|n| n.id == node_id)?.clone();
    let id = model
        .nodes
        .iter()
        .map(|n| n.id)
        .max()
        .unwrap_or(0)
        .saturating_add(1);
    let mut copy = source;
    copy.id = id;
    copy.label = format!("{} (copy)", copy.label);
    copy.position = Vec2::new(
        (copy.position.x + 32.0).clamp(0.0, DESIGN_WIDTH - copy.size.x),
        (copy.position.y + 32.0).clamp(0.0, DESIGN_HEIGHT - copy.size.y),
    );
    copy.child_diagram_id = None;
    model.nodes.push(copy);
    Some(id)
}

fn add_node_of_kind(model: &mut DiagramModel, kind: DiagramNodeKind) -> u64 {
    let id = model
        .nodes
        .iter()
        .map(|n| n.id)
        .max()
        .unwrap_or(0)
        .saturating_add(1);
    let (w, h) = match kind {
        DiagramNodeKind::Decision => (168.0, 92.0),
        DiagramNodeKind::Start | DiagramNodeKind::End => (140.0, 56.0),
        DiagramNodeKind::Room => (220.0, 140.0),
        DiagramNodeKind::Class => (210.0, 88.0),
        _ => (180.0, 62.0),
    };
    let y = if model.kind == DiagramKind::UmlSequence {
        50.0
    } else {
        let max_y = model
            .nodes
            .iter()
            .map(|n| n.position.y + n.size.y)
            .fold(40.0_f32, f32::max);
        (max_y + 28.0).min(DESIGN_HEIGHT - h - 16.0)
    };
    let x = if model.kind == DiagramKind::UmlSequence {
        let max_x = model
            .nodes
            .iter()
            .map(|n| n.position.x + n.size.x)
            .fold(20.0_f32, f32::max);
        (max_x + 28.0).min(DESIGN_WIDTH - w - 16.0)
    } else {
        ((DESIGN_WIDTH - w) * 0.5).clamp(20.0, DESIGN_WIDTH - w - 20.0)
    };
    let default_label = match kind {
        DiagramNodeKind::Process => "New step",
        other => other.label(),
    };
    model.nodes.push(node(id, kind, default_label, x, y, w, h));
    if model.kind == DiagramKind::UmlSequence {
        apply_sequence_layout(model);
    }
    id
}

fn draw_dashed_vertical_line(
    painter: &egui::Painter,
    x: f32,
    y_start: f32,
    y_end: f32,
    stroke: Stroke,
) {
    let dash = 6.0_f32;
    let gap = 5.0_f32;
    let mut y = y_start;
    while y < y_end {
        let y2 = (y + dash).min(y_end);
        painter.line_segment([Pos2::new(x, y), Pos2::new(x, y2)], stroke);
        y += dash + gap;
    }
}

fn draw_edge_pill(
    painter: &egui::Painter,
    center: Pos2,
    label: &str,
    step_badge: Option<usize>,
    selected: bool,
    hovered: bool,
    palette: crate::theme::Palette,
) {
    let text = if let Some(n) = step_badge {
        if label.is_empty() {
            format!("{n}")
        } else {
            format!("{n}. {label}")
        }
    } else {
        label.to_owned()
    };
    if text.is_empty() {
        return;
    }
    let font = FontId::proportional(11.0);
    let galley = painter.layout_no_wrap(text, font, palette.text);
    let pad = Vec2::new(7.0, 3.0);
    let pill_rect = Rect::from_center_size(center, galley.size() + pad * 2.0);
    let bg = if selected {
        palette.accent.linear_multiply(0.32)
    } else if hovered {
        palette.well.gamma_multiply(1.35)
    } else {
        Color32::from_rgba_unmultiplied(palette.well.r(), palette.well.g(), palette.well.b(), 238)
    };
    let border = if selected {
        palette.accent
    } else if hovered {
        palette.accent.linear_multiply(0.7)
    } else {
        palette.stroke
    };
    painter.rect_filled(pill_rect, 8.0, bg);
    painter.rect_stroke(
        pill_rect,
        8.0,
        Stroke::new(if selected { 1.4 } else { 0.8 }, border),
        egui::StrokeKind::Inside,
    );
    painter.galley(
        pill_rect.center() - galley.size() * 0.5,
        galley,
        palette.text,
    );
}

fn edge_screen_geometry(
    model: &DiagramModel,
    edge_idx: usize,
    item: &DiagramEdge,
    canvas: Rect,
    scale: f32,
    offset: Vec2,
) -> Option<(Pos2, Pos2, Pos2)> {
    let from = find_node(model, item.from)?;
    let to = find_node(model, item.to)?;
    if model.kind == DiagramKind::UmlSequence {
        let from_rect = design_rect(from.position, from.size, canvas);
        let to_rect = design_rect(to.position, to.size, canvas);
        let top = from_rect.bottom().max(to_rect.bottom()) + 14.0;
        let bottom = (canvas.bottom() - 22.0).max(top + 80.0);
        let y = sequence_message_y(edge_idx, model.edges.len(), top, bottom);
        let x1 = from_rect.center().x;
        let x2 = to_rect.center().x;
        let s = Pos2::new(x1, y);
        let e = Pos2::new(x2, y);
        let label_pos = Pos2::new((x1 + x2) * 0.5, y - 12.0);
        return Some((s, e, label_pos));
    }
    let (start_d, end_d) = edge_intersection(from, to);
    let mut s = Pos2::new(offset.x + start_d.x * scale, offset.y + start_d.y * scale);
    let mut e = Pos2::new(offset.x + end_d.x * scale, offset.y + end_d.y * scale);
    let dir = (e - s).normalized();
    let normal = Vec2::new(-dir.y, dir.x);
    let bidir_shift = if has_reverse_edge(model, item) {
        11.0
    } else {
        0.0
    };
    if bidir_shift != 0.0 {
        s += normal * bidir_shift;
        e += normal * bidir_shift;
    }
    let label_pos = s.lerp(e, 0.5) + normal * (if bidir_shift != 0.0 { 11.0 } else { -12.0 });
    Some((s, e, label_pos))
}

fn design_rect(position: Vec2, size: Vec2, canvas: Rect) -> Rect {
    let scale = (canvas.width() / DESIGN_WIDTH).min(canvas.height() / DESIGN_HEIGHT);
    let offset =
        canvas.center() - Vec2::new(DESIGN_WIDTH * scale * 0.5, DESIGN_HEIGHT * scale * 0.5);
    Rect::from_min_size(
        Pos2::new(offset.x + position.x * scale, offset.y + position.y * scale),
        size * scale,
    )
}

fn draw_diagram_canvas(
    ui: &mut egui::Ui,
    studio: &mut DiagramStudioState,
    palette: crate::theme::Palette,
    canvas_size: Vec2,
) {
    let (response, painter) = ui.allocate_painter(canvas_size, Sense::click());
    let canvas = response.rect.shrink(4.0);
    let canvas_bg = Color32::from_rgb(
        palette.bg.r().saturating_sub(6),
        palette.bg.g().saturating_sub(6),
        palette.bg.b().saturating_sub(5),
    );
    painter.rect_filled(canvas, 6.0, canvas_bg);
    painter.rect_stroke(
        canvas,
        6.0,
        Stroke::new(1.0, palette.stroke),
        egui::StrokeKind::Inside,
    );

    if studio.show_grid {
        let dot_color = Color32::from_rgba_unmultiplied(
            palette.text_dim.r(),
            palette.text_dim.g(),
            palette.text_dim.b(),
            42,
        );
        let spacing = 22.0_f32;
        let mut x = canvas.left() + spacing;
        while x < canvas.right() - 8.0 {
            let mut y = canvas.top() + spacing;
            while y < canvas.bottom() - 8.0 {
                painter.circle_filled(Pos2::new(x, y), 1.0, dot_color);
                y += spacing;
            }
            x += spacing;
        }
    }

    let Some(model) = studio.model.as_mut() else {
        painter.text(
            canvas.center() - Vec2::new(0.0, 10.0),
            Align2::CENTER_CENTER,
            "No diagram loaded yet",
            FontId::proportional(16.0),
            palette.text,
        );
        painter.text(
            canvas.center() + Vec2::new(0.0, 14.0),
            Align2::CENTER_CENTER,
            "Pick a diagram type and click Template, or open Mermaid Code to import markup.",
            FontId::proportional(12.0),
            palette.text_dim,
        );
        return;
    };

    let scale = (canvas.width() / DESIGN_WIDTH).min(canvas.height() / DESIGN_HEIGHT);
    let offset =
        canvas.center() - Vec2::new(DESIGN_WIDTH * scale * 0.5, DESIGN_HEIGHT * scale * 0.5);

    // Draw Sequence Diagram dashed vertical lifelines behind edges & nodes.
    if model.kind == DiagramKind::UmlSequence {
        let lifeline_stroke = Stroke::new(
            1.2,
            Color32::from_rgba_unmultiplied(
                palette.text_dim.r(),
                palette.text_dim.g(),
                palette.text_dim.b(),
                125,
            ),
        );
        for item in &model.nodes {
            let rect = design_rect(item.position, item.size, canvas);
            let y_top = rect.bottom() + 2.0;
            let y_bottom = (canvas.bottom() - 18.0).max(y_top + 40.0);
            draw_dashed_vertical_line(&painter, rect.center().x, y_top, y_bottom, lifeline_stroke);
        }
    }

    // Hit-test edges for hover, click-select, and right-click context menu.
    let pointer_pos = ui.input(|i| i.pointer.hover_pos());
    let mut hovered_edge: Option<u64> = None;
    let mut best_dist = 10.0_f32;
    let edge_geoms: Vec<(u64, Pos2, Pos2, Pos2)> = model
        .edges
        .iter()
        .enumerate()
        .filter_map(|(idx, item)| {
            let (s, e, lp) =
                edge_screen_geometry(model, idx, item, canvas, scale, offset.to_vec2())?;
            Some((item.id, s, e, lp))
        })
        .collect();

    if let Some(p) = pointer_pos
        && canvas.contains(p)
    {
        let over_node = model
            .nodes
            .iter()
            .any(|n| design_rect(n.position, n.size, canvas).contains(p));
        if !over_node {
            for &(edge_id, s, e, lp) in &edge_geoms {
                let d_line = dist_to_segment(p, s, e);
                let d_lbl = p.distance(lp).min(f32::MAX);
                let d = if d_lbl < 26.0 {
                    d_line.min(6.0)
                } else {
                    d_line
                };
                if d < best_dist {
                    best_dist = d;
                    hovered_edge = Some(edge_id);
                }
            }
        }
    }

    // Handle edge clicks on the canvas background response.
    let mut pending_edge_action: Option<(u64, &'static str)> = None;
    if response.clicked() {
        if let Some(eid) = hovered_edge {
            studio.selected_edge = Some(eid);
            studio.selected_node = None;
        } else {
            studio.selected_edge = None;
            studio.selected_node = None;
        }
    }

    // Draw edges & pill labels.
    let show_numbers = studio.show_numbers;
    for (idx, item) in model.edges.iter().enumerate() {
        let Some(&(edge_id, screen_start, screen_end, label_pos)) =
            edge_geoms.iter().find(|g| g.0 == item.id)
        else {
            continue;
        };
        let is_selected = studio.selected_edge == Some(edge_id);
        let is_hovered = hovered_edge == Some(edge_id);
        let color = if is_selected {
            palette.accent
        } else if is_hovered {
            Color32::from_rgb(138, 190, 255)
        } else {
            Color32::from_rgb(148, 160, 178)
        };
        if is_selected || is_hovered {
            painter.line_segment(
                [screen_start, screen_end],
                Stroke::new(
                    if is_selected { 6.5 } else { 5.0 },
                    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 48),
                ),
            );
        }
        let stroke = Stroke::new(if is_selected { 2.4 } else { 1.6 }, color);
        painter.line_segment([screen_start, screen_end], stroke);
        let direction = (screen_end - screen_start).normalized();
        if direction.length_sq() > 0.0 {
            let normal = Vec2::new(-direction.y, direction.x);
            let arrow_len = if is_selected { 10.5 } else { 9.0 };
            let arrow_half = if is_selected { 4.8 } else { 4.2 };
            let base = screen_end - direction * arrow_len;
            painter.add(egui::Shape::convex_polygon(
                vec![
                    screen_end,
                    base + normal * arrow_half,
                    base - normal * arrow_half,
                ],
                color,
                Stroke::NONE,
            ));
        }
        let step_badge = if show_numbers { Some(idx + 1) } else { None };
        draw_edge_pill(
            &painter,
            label_pos,
            &item.label,
            step_badge,
            is_selected,
            is_hovered,
            palette,
        );
    }

    if let Some(eid) = hovered_edge
        && response.hovered()
    {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        if ui.input(|i| i.pointer.secondary_clicked()) {
            studio.selected_edge = Some(eid);
            studio.selected_node = None;
        }
    }

    // Right-click context menu on the canvas / selected edge.
    let sel_edge = studio.selected_edge;
    response.context_menu(|ui| {
        if let Some(eid) = sel_edge {
            if let Some(edge) = model.edges.iter().find(|e| e.id == eid) {
                let title = if edge.label.trim().is_empty() {
                    format!(
                        "{} → {}",
                        node_display_label(model, edge.from),
                        node_display_label(model, edge.to)
                    )
                } else {
                    edge.label.clone()
                };
                ui.label(egui::RichText::new(title).strong().small());
                ui.separator();
            }
            if ui.button("Reverse Direction").clicked() {
                pending_edge_action = Some((eid, "reverse"));
                ui.close();
            }
            if ui.button("Delete Connector").clicked() {
                pending_edge_action = Some((eid, "delete"));
                ui.close();
            }
        } else {
            ui.label(egui::RichText::new("Canvas").strong().small());
            ui.separator();
            if ui.button("Add Process Node").clicked() {
                let new_id = add_node_of_kind(model, DiagramNodeKind::Process);
                studio.selected_node = Some(new_id);
                studio.selected_edge = None;
                studio.issues = validate_diagram(model);
                studio.status = "Added new process node.".to_owned();
                ui.close();
            }
            if ui.button("Add Decision Node").clicked() {
                let new_id = add_node_of_kind(model, DiagramNodeKind::Decision);
                studio.selected_node = Some(new_id);
                studio.selected_edge = None;
                studio.issues = validate_diagram(model);
                studio.status = "Added new decision node.".to_owned();
                ui.close();
            }
            if ui.button("Auto Layout").clicked() {
                apply_layered_layout(model);
                studio.status = "Applied auto layout.".to_owned();
                ui.close();
            }
        }
    });

    if let Some((eid, act)) = pending_edge_action {
        match act {
            "reverse" => {
                if reverse_connector(model, eid) {
                    studio.issues = validate_diagram(model);
                    studio.status = "Reversed connector direction.".to_owned();
                }
            }
            "delete" if remove_connector(model, eid) => {
                studio.selected_edge = None;
                studio.issues = validate_diagram(model);
                studio.status = "Removed connector.".to_owned();
            }
            _ => {}
        }
    }

    // Draw & interact with nodes.
    let mut pending_node_action: Option<(u64, &'static str)> = None;
    let node_ids_in_order: Vec<u64> = model.nodes.iter().map(|n| n.id).collect();
    for (order_idx, item) in model.nodes.iter_mut().enumerate() {
        let rect = design_rect(item.position, item.size, canvas);
        let node_resp = ui.interact(
            rect,
            ui.make_persistent_id(("diagram-studio-node", item.id)),
            Sense::click_and_drag(),
        );
        if node_resp.clicked() {
            studio.selected_node = Some(item.id);
            studio.selected_edge = None;
        }
        if node_resp.dragged()
            && let Some(pointer) = node_resp.interact_pointer_pos()
        {
            item.position = Vec2::new(
                ((pointer.x - offset.x) / scale - item.size.x * 0.5)
                    .clamp(0.0, DESIGN_WIDTH - item.size.x),
                ((pointer.y - offset.y) / scale - item.size.y * 0.5)
                    .clamp(0.0, DESIGN_HEIGHT - item.size.y),
            );
            studio.selected_node = Some(item.id);
            studio.selected_edge = None;
        }
        if node_resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }

        let is_subprocess = item.kind == DiagramNodeKind::Subprocess;
        let node_id = item.id;
        let node_label = item.label.clone();
        node_resp.context_menu(|ui| {
            ui.label(
                egui::RichText::new(format!("#{} {}", order_idx + 1, node_label))
                    .strong()
                    .small(),
            );
            ui.separator();
            if ui.button("Duplicate Node").clicked() {
                pending_node_action = Some((node_id, "duplicate"));
                ui.close();
            }
            if is_subprocess && ui.button("Open / Create Subprocess").clicked() {
                pending_node_action = Some((node_id, "subprocess"));
                ui.close();
            }
            ui.separator();
            if ui.button("Delete Node").clicked() {
                pending_node_action = Some((node_id, "delete"));
                ui.close();
            }
        });

        let selected = studio.selected_node == Some(item.id);
        let hovered = node_resp.hovered();
        let fill = node_color(item.kind);
        let border = if selected {
            palette.accent
        } else if hovered {
            Color32::from_rgb(104, 158, 232)
        } else {
            node_border(item.kind)
        };
        let stroke = Stroke::new(
            if selected {
                2.5
            } else if hovered {
                1.8
            } else {
                1.2
            },
            border,
        );
        let shadow_rect = rect.translate(Vec2::new(0.0, 2.5));
        let shadow_fill = Color32::from_rgba_unmultiplied(0, 0, 0, 62);
        match item.kind {
            DiagramNodeKind::Start | DiagramNodeKind::End | DiagramNodeKind::Topic => {
                painter.rect_filled(shadow_rect, rect.height() * 0.45, shadow_fill);
                painter.rect_filled(rect, rect.height() * 0.45, fill);
                painter.rect_stroke(rect, rect.height() * 0.45, stroke, egui::StrokeKind::Inside);
            }
            DiagramNodeKind::Decision => {
                let pts_shadow = vec![
                    shadow_rect.center_top(),
                    shadow_rect.right_center(),
                    shadow_rect.center_bottom(),
                    shadow_rect.left_center(),
                ];
                painter.add(egui::Shape::convex_polygon(
                    pts_shadow,
                    shadow_fill,
                    Stroke::NONE,
                ));
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        rect.center_top(),
                        rect.right_center(),
                        rect.center_bottom(),
                        rect.left_center(),
                    ],
                    fill,
                    stroke,
                ));
            }
            DiagramNodeKind::Person => {
                painter.rect_filled(shadow_rect, 7.0, shadow_fill);
                painter.rect_filled(rect, 7.0, fill);
                painter.rect_stroke(rect, 7.0, stroke, egui::StrokeKind::Inside);
            }
            _ => {
                painter.rect_filled(shadow_rect, 4.0, shadow_fill);
                painter.rect_filled(rect, 4.0, fill);
                painter.rect_stroke(rect, 4.0, stroke, egui::StrokeKind::Inside);
                if item.kind == DiagramNodeKind::Subprocess {
                    painter.rect_stroke(rect.shrink(5.0), 1.0, stroke, egui::StrokeKind::Inside);
                }
            }
        }
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            &item.label,
            FontId::proportional(12.0),
            Color32::from_rgb(28, 32, 39),
        );
        if show_numbers {
            let badge_center = Pos2::new(rect.left() + 8.0, rect.top() + 8.0);
            painter.circle_filled(badge_center, 8.5, border);
            painter.text(
                badge_center,
                Align2::CENTER_CENTER,
                format!("{}", order_idx + 1),
                FontId::proportional(9.5),
                Color32::WHITE,
            );
        }
    }

    if let Some((nid, act)) = pending_node_action {
        match act {
            "duplicate" => {
                if let Some(new_id) = duplicate_node(model, nid) {
                    studio.selected_node = Some(new_id);
                    studio.selected_edge = None;
                    studio.issues = validate_diagram(model);
                    studio.status = "Duplicated node.".to_owned();
                }
            }
            "delete" => {
                if remove_node(model, nid) {
                    if studio.selected_node == Some(nid) {
                        studio.selected_node = None;
                    }
                    if let Some(se) = studio.selected_edge
                        && !model.edges.iter().any(|e| e.id == se)
                    {
                        studio.selected_edge = None;
                    }
                    studio.issues = validate_diagram(model);
                    studio.status = "Deleted node and its connected edges.".to_owned();
                }
            }
            "subprocess" => {
                studio.selected_node = Some(nid);
                open_selected_subprocess(studio);
            }
            _ => {}
        }
    }
    let _ = node_ids_in_order;
}

pub fn show_window(ctx: &egui::Context, app: &mut FireCraft) {
    if !app.code_workspace.extension_enabled(EXTENSION_ID) {
        app.code_workspace.diagram_studio.open = false;
        return;
    }
    if !app.code_workspace.diagram_studio.open {
        return;
    }

    let palette = app.palette;
    let screen = ctx.content_rect();

    // Minimized floating bar anchored bottom-right.
    if app.code_workspace.diagram_studio.minimized {
        let mut restore = false;
        let mut close = false;
        let title = app
            .code_workspace
            .diagram_studio
            .model
            .as_ref()
            .map_or("Diagram Studio", |m| m.title.as_str())
            .to_owned();
        egui::Window::new("diagram-studio-minimized")
            .id(egui::Id::unique("firecraft-diagram-studio-min"))
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .fixed_pos(Pos2::new(
                (screen.right() - 340.0).max(16.0),
                screen.bottom() - 62.0,
            ))
            .frame(
                egui::Frame::new()
                    .fill(palette.panel)
                    .stroke(Stroke::new(1.0, palette.accent))
                    .corner_radius(8.0)
                    .inner_margin(egui::Margin::symmetric(10, 6)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(palette.accent, "◈");
                    ui.label(
                        egui::RichText::new(format!("Diagram Studio · {title}"))
                            .strong()
                            .small(),
                    );
                    if ui.small_button("Restore").clicked() {
                        restore = true;
                    }
                    if ui.small_button("×").on_hover_text("Close").clicked() {
                        close = true;
                    }
                });
            });
        if restore {
            app.code_workspace.diagram_studio.minimized = false;
        }
        if close {
            app.code_workspace.diagram_studio.minimized = false;
            app.code_workspace.diagram_studio.open = false;
        }
        return;
    }

    let fullscreen = app.code_workspace.diagram_studio.fullscreen;
    let clamped_float_size = Vec2::new(
        app.code_workspace
            .diagram_studio
            .floating_size
            .x
            .clamp(720.0, (screen.width() - 24.0).max(720.0)),
        app.code_workspace
            .diagram_studio
            .floating_size
            .y
            .clamp(480.0, (screen.height() - 32.0).max(480.0)),
    );
    let mut win = egui::Window::new("Diagram Studio")
        .id(egui::Id::unique("firecraft-diagram-studio-window"))
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .constrain(true)
        .frame(
            egui::Frame::new()
                .fill(palette.panel)
                .stroke(Stroke::new(
                    1.0,
                    if fullscreen {
                        palette.accent
                    } else {
                        palette.stroke
                    },
                ))
                .corner_radius(if fullscreen { 2.0 } else { 8.0 })
                .inner_margin(egui::Margin::same(0)),
        );

    if fullscreen {
        let full_rect = screen.shrink(6.0);
        win = win
            .fixed_pos(full_rect.min)
            .fixed_size(full_rect.size())
            .max_size(full_rect.size());
    } else {
        let default_pos = Pos2::new(
            (screen.center().x - clamped_float_size.x * 0.5).max(screen.left() + 16.0),
            (screen.center().y - clamped_float_size.y * 0.5).max(screen.top() + 28.0),
        );
        let raw_pos = app
            .code_workspace
            .diagram_studio
            .floating_pos
            .unwrap_or(default_pos);
        let clamped_pos = Pos2::new(
            raw_pos.x.clamp(
                screen.left(),
                (screen.right() - clamped_float_size.x).max(screen.left()),
            ),
            raw_pos
                .y
                .clamp(screen.top(), (screen.bottom() - 40.0).max(screen.top())),
        );
        app.code_workspace.diagram_studio.floating_pos = Some(clamped_pos);
        win = win
            .fixed_pos(clamped_pos)
            .fixed_size(clamped_float_size)
            .max_size(clamped_float_size);
    }

    let _ = win.show(ctx, |ui| render_window(ui, app, screen));
}

fn render_window(ui: &mut egui::Ui, app: &mut FireCraft, _screen: Rect) {
    let mut insert_requested = false;
    let palette = app.palette;

    // Keyboard Delete / Backspace deletes selected connector or node when no text field is focused.
    let wants_kb = ui.ctx().egui_wants_keyboard_input();
    if !wants_kb
        && ui.input(|i| i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace))
    {
        let studio = &mut app.code_workspace.diagram_studio;
        if let Some(eid) = studio.selected_edge
            && let Some(model) = studio.model.as_mut()
            && remove_connector(model, eid)
        {
            studio.selected_edge = None;
            studio.issues = validate_diagram(model);
            studio.status = "Removed selected connector.".to_owned();
        } else if let Some(nid) = studio.selected_node
            && let Some(model) = studio.model.as_mut()
            && remove_node(model, nid)
        {
            studio.selected_node = None;
            studio.issues = validate_diagram(model);
            studio.status = "Deleted selected node and connected edges.".to_owned();
        }
    }

    {
        let studio = &mut app.code_workspace.diagram_studio;

        // ── Custom Title Bar (double-click toggles fullscreen, drag moves when floating) ──
        let title_height = 34.0;
        let (title_rect, title_resp) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), title_height),
            Sense::click_and_drag(),
        );
        ui.painter().rect_filled(title_rect, 0.0, palette.well);
        ui.painter().line_segment(
            [title_rect.left_bottom(), title_rect.right_bottom()],
            Stroke::new(1.0, palette.stroke),
        );
        if title_resp.double_clicked() {
            studio.fullscreen = !studio.fullscreen;
            studio.status = if studio.fullscreen {
                "Expanded Diagram Studio to full screen (double-click bar to restore).".to_owned()
            } else {
                "Restored Diagram Studio to floating size.".to_owned()
            };
        }
        if !studio.fullscreen && title_resp.dragged() {
            let delta = title_resp.drag_delta();
            if let Some(pos) = studio.floating_pos.as_mut() {
                *pos += delta;
            }
        }

        let mut bar_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(title_rect.shrink2(Vec2::new(10.0, 4.0)))
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        bar_ui.horizontal(|ui| {
            ui.colored_label(palette.accent, egui::RichText::new("◈").size(15.0));
            ui.label(egui::RichText::new("Diagram Studio").strong().size(13.0));
            if let Some(model) = studio.model.as_ref() {
                ui.colored_label(palette.text_dim, "·");
                ui.label(
                    egui::RichText::new(&model.title)
                        .color(palette.text_dim)
                        .small(),
                );
                let err_count = studio
                    .issues
                    .iter()
                    .filter(|i| i.severity == ValidationSeverity::Error)
                    .count();
                let (badge_text, badge_color) = if err_count > 0 {
                    (
                        format!("{err_count} error(s)"),
                        Color32::from_rgb(235, 110, 110),
                    )
                } else if !studio.issues.is_empty() {
                    (
                        format!("{} warn", studio.issues.len()),
                        Color32::from_rgb(228, 178, 84),
                    )
                } else {
                    ("Valid".to_owned(), Color32::from_rgb(92, 198, 132))
                };
                ui.colored_label(badge_color, egui::RichText::new(badge_text).small());
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .small_button("×")
                    .on_hover_text("Close Diagram Studio")
                    .clicked()
                {
                    studio.open = false;
                }
                let fs_icon = if studio.fullscreen { "❐" } else { "□" };
                let fs_tip = if studio.fullscreen {
                    "Restore floating size (or double-click title bar)"
                } else {
                    "Maximize to full screen (or double-click title bar)"
                };
                if ui.small_button(fs_icon).on_hover_text(fs_tip).clicked() {
                    studio.fullscreen = !studio.fullscreen;
                    studio.status = if studio.fullscreen {
                        "Expanded Diagram Studio to full screen (double-click bar to restore)."
                            .to_owned()
                    } else {
                        "Restored Diagram Studio to floating size.".to_owned()
                    };
                }
                if ui
                    .small_button("–")
                    .on_hover_text("Minimize to bottom-right pill")
                    .clicked()
                {
                    studio.minimized = true;
                }
            });
        });

        // ── Menu Bar ──
        let menu_frame = egui::Frame::new()
            .fill(palette.panel)
            .inner_margin(egui::Margin::symmetric(10, 3));
        menu_frame.show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.menu_button("File", |ui| {
                    ui.menu_button("New from Template", |ui| {
                        for kind in DiagramKind::ALL {
                            if ui.button(kind.label()).clicked() {
                                studio.selected_kind = kind;
                                studio.model = Some(starter_template(kind));
                                studio.parent_models.clear();
                                studio.child_diagrams.clear();
                                studio.selected_node = None;
                                studio.selected_edge = None;
                                studio.issues = studio
                                    .model
                                    .as_ref()
                                    .map_or_else(Vec::new, validate_diagram);
                                studio.status = format!("Created {} template.", kind.label());
                                ui.close();
                            }
                        }
                    });
                    ui.menu_button("Import Mermaid Sample", |ui| {
                        for (lbl, sample) in [
                            ("Flowchart", mermaid::SAMPLE_FLOWCHART),
                            ("Sequence Diagram", mermaid::SAMPLE_SEQUENCE),
                            ("State Machine", mermaid::SAMPLE_STATE),
                            ("ER Diagram", mermaid::SAMPLE_ER),
                            ("Class Diagram", mermaid::SAMPLE_CLASS),
                        ] {
                            if ui.button(lbl).clicked() {
                                studio.mermaid_code = sample.to_owned();
                                studio.mermaid_open = true;
                                match mermaid::parse_mermaid(sample) {
                                    Ok(parsed) => {
                                        studio.selected_kind = parsed.kind;
                                        studio.issues = validate_diagram(&parsed);
                                        studio.status = format!(
                                            "Imported Mermaid {lbl} ({} nodes, {} edges).",
                                            parsed.nodes.len(),
                                            parsed.edges.len()
                                        );
                                        studio.model = Some(parsed);
                                        studio.selected_node = None;
                                        studio.selected_edge = None;
                                        studio.mermaid_error = None;
                                    }
                                    Err(err) => studio.mermaid_error = Some(err),
                                }
                                ui.close();
                            }
                        }
                    });
                    ui.separator();
                    if ui
                        .add_enabled(
                            studio.model.is_some(),
                            egui::Button::new("Copy Mermaid Markup"),
                        )
                        .clicked()
                        && let Some(model) = studio.model.as_ref()
                    {
                        let code = mermaid::export_mermaid(model);
                        ui.ctx().copy_text(code);
                        studio.status = "Copied Mermaid markup to clipboard.".to_owned();
                        ui.close();
                    }
                    let has_errors = studio
                        .issues
                        .iter()
                        .any(|i| i.severity == ValidationSeverity::Error);
                    if ui
                        .add_enabled(
                            studio.model.is_some() && !has_errors,
                            egui::Button::new("Insert as Vector Group"),
                        )
                        .clicked()
                    {
                        insert_requested = true;
                        ui.close();
                    }
                    ui.separator();
                    if ui
                        .add_enabled(studio.model.is_some(), egui::Button::new("Clear Diagram"))
                        .clicked()
                    {
                        studio.model = None;
                        studio.selected_node = None;
                        studio.selected_edge = None;
                        studio.issues.clear();
                        studio.status = "Cleared diagram.".to_owned();
                        ui.close();
                    }
                });

                ui.menu_button("Edit", |ui| {
                    ui.menu_button("Add Node", |ui| {
                        for kind in DiagramNodeKind::ALL {
                            if ui
                                .add_enabled(
                                    studio.model.is_some(),
                                    egui::Button::new(kind.label()),
                                )
                                .clicked()
                                && let Some(model) = studio.model.as_mut()
                            {
                                let nid = add_node_of_kind(model, kind);
                                studio.selected_node = Some(nid);
                                studio.selected_edge = None;
                                studio.issues = validate_diagram(model);
                                studio.status = format!("Added {} node.", kind.label());
                                ui.close();
                            }
                        }
                    });
                    if ui
                        .add_enabled(
                            studio.selected_node.is_some(),
                            egui::Button::new("Duplicate Selected Node"),
                        )
                        .clicked()
                        && let Some(nid) = studio.selected_node
                        && let Some(model) = studio.model.as_mut()
                        && let Some(new_id) = duplicate_node(model, nid)
                    {
                        studio.selected_node = Some(new_id);
                        studio.issues = validate_diagram(model);
                        studio.status = "Duplicated selected node.".to_owned();
                        ui.close();
                    }
                    ui.separator();
                    if ui
                        .add_enabled(
                            studio.selected_edge.is_some(),
                            egui::Button::new("Reverse Selected Connector"),
                        )
                        .clicked()
                        && let Some(eid) = studio.selected_edge
                        && let Some(model) = studio.model.as_mut()
                        && reverse_connector(model, eid)
                    {
                        studio.issues = validate_diagram(model);
                        studio.status = "Reversed connector direction.".to_owned();
                        ui.close();
                    }
                    if ui
                        .add_enabled(
                            studio.selected_edge.is_some(),
                            egui::Button::new("Delete Selected Connector (Del)"),
                        )
                        .clicked()
                        && let Some(eid) = studio.selected_edge
                        && let Some(model) = studio.model.as_mut()
                        && remove_connector(model, eid)
                    {
                        studio.selected_edge = None;
                        studio.issues = validate_diagram(model);
                        studio.status = "Removed selected connector.".to_owned();
                        ui.close();
                    }
                    if ui
                        .add_enabled(
                            studio.selected_node.is_some(),
                            egui::Button::new("Delete Selected Node (Del)"),
                        )
                        .clicked()
                        && let Some(nid) = studio.selected_node
                        && let Some(model) = studio.model.as_mut()
                        && remove_node(model, nid)
                    {
                        studio.selected_node = None;
                        studio.issues = validate_diagram(model);
                        studio.status = "Deleted selected node.".to_owned();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Clear Selection").clicked() {
                        studio.selected_node = None;
                        studio.selected_edge = None;
                        ui.close();
                    }
                });

                ui.menu_button("Layout", |ui| {
                    if ui
                        .add_enabled(
                            studio.model.is_some(),
                            egui::Button::new("Smart Auto Layout"),
                        )
                        .clicked()
                        && let Some(model) = studio.model.as_mut()
                    {
                        if apply_layered_layout(model) {
                            studio.status = "Applied smart auto layout.".to_owned();
                        } else {
                            apply_grid_layout(model);
                            studio.status =
                                "Applied grid layout (graph contains cycles or no edges)."
                                    .to_owned();
                        }
                        ui.close();
                    }
                    if ui
                        .add_enabled(studio.model.is_some(), egui::Button::new("Horizontal Row"))
                        .clicked()
                        && let Some(model) = studio.model.as_mut()
                    {
                        apply_sequence_layout(model);
                        studio.status = "Arranged nodes in a horizontal row.".to_owned();
                        ui.close();
                    }
                    if ui
                        .add_enabled(studio.model.is_some(), egui::Button::new("Even Grid"))
                        .clicked()
                        && let Some(model) = studio.model.as_mut()
                    {
                        apply_grid_layout(model);
                        studio.status = "Arranged nodes in an even grid.".to_owned();
                        ui.close();
                    }
                });

                ui.menu_button("View", |ui| {
                    ui.checkbox(&mut studio.mermaid_open, "Mermaid Code Editor");
                    ui.checkbox(&mut studio.inspector_open, "Inspector Sidebar");
                    ui.checkbox(&mut studio.show_grid, "Grid Dots");
                    ui.checkbox(&mut studio.show_numbers, "Step & Node Numbers");
                    ui.separator();
                    if ui
                        .button(if studio.fullscreen {
                            "Exit Full Screen"
                        } else {
                            "Full Screen"
                        })
                        .clicked()
                    {
                        studio.fullscreen = !studio.fullscreen;
                        ui.close();
                    }
                    if ui.button("Minimize").clicked() {
                        studio.minimized = true;
                        ui.close();
                    }
                });
            });
        });

        ui.separator();

        // ── Compact Action Toolbar ──
        egui::Frame::new()
            .fill(palette.well)
            .inner_margin(egui::Margin::symmetric(10, 5))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    egui::ComboBox::from_id_salt("diagram-studio-kind")
                        .width(132.0)
                        .selected_text(studio.selected_kind.label())
                        .show_ui(ui, |ui| {
                            for kind in DiagramKind::ALL {
                                ui.selectable_value(&mut studio.selected_kind, kind, kind.label());
                            }
                        });
                    if ui.button("Template").clicked() {
                        studio.model = Some(starter_template(studio.selected_kind));
                        studio.parent_models.clear();
                        studio.child_diagrams.clear();
                        studio.selected_node = None;
                        studio.selected_edge = None;
                        studio.connector_target = None;
                        studio.connector_label.clear();
                        studio.issues = studio
                            .model
                            .as_ref()
                            .map_or_else(Vec::new, validate_diagram);
                        studio.status =
                            format!("Created {} starter template.", studio.selected_kind.label());
                    }
                    ui.separator();
                    if ui
                        .add_enabled(studio.model.is_some(), egui::Button::new("+ Step"))
                        .clicked()
                        && let Some(model) = studio.model.as_mut()
                    {
                        let id = add_node_of_kind(model, DiagramNodeKind::Process);
                        studio.selected_node = Some(id);
                        studio.selected_edge = None;
                        studio.issues = validate_diagram(model);
                        studio.status = "Added new step node.".to_owned();
                    }
                    if ui
                        .add_enabled(studio.model.is_some(), egui::Button::new("+ Decision"))
                        .clicked()
                        && let Some(model) = studio.model.as_mut()
                    {
                        let id = add_node_of_kind(model, DiagramNodeKind::Decision);
                        studio.selected_node = Some(id);
                        studio.selected_edge = None;
                        studio.issues = validate_diagram(model);
                        studio.status = "Added decision node.".to_owned();
                    }
                    ui.separator();
                    if ui
                        .add_enabled(studio.model.is_some(), egui::Button::new("Auto Layout"))
                        .clicked()
                        && let Some(model) = studio.model.as_mut()
                    {
                        if apply_layered_layout(model) {
                            studio.status = "Applied deterministic layout.".to_owned();
                        } else {
                            apply_grid_layout(model);
                            studio.status = "Applied grid layout.".to_owned();
                        }
                    }
                    if ui
                        .add_enabled(studio.model.is_some(), egui::Button::new("Validate"))
                        .clicked()
                        && let Some(model) = studio.model.as_ref()
                    {
                        studio.issues = validate_diagram(model);
                        studio.status =
                            format!("Validation found {} issue(s).", studio.issues.len());
                    }
                    ui.separator();
                    if ui
                        .selectable_label(studio.mermaid_open, "Mermaid Code")
                        .on_hover_text("Toggle bidirectional Mermaid chart/code/markup editor")
                        .clicked()
                    {
                        studio.mermaid_open = !studio.mermaid_open;
                        if studio.mermaid_open
                            && studio.mermaid_code.trim().is_empty()
                            && let Some(model) = studio.model.as_ref()
                        {
                            studio.mermaid_code = mermaid::export_mermaid(model);
                        }
                    }
                    if ui
                        .selectable_label(studio.inspector_open, "Inspector")
                        .on_hover_text("Toggle right-side node, connector, and outline inspector")
                        .clicked()
                    {
                        studio.inspector_open = !studio.inspector_open;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let has_errors = studio
                            .issues
                            .iter()
                            .any(|i| i.severity == ValidationSeverity::Error);
                        if ui
                            .add_enabled(
                                studio.model.is_some() && !has_errors,
                                egui::Button::new(
                                    egui::RichText::new("Insert Vectors")
                                        .strong()
                                        .color(Color32::WHITE),
                                )
                                .fill(palette.accent),
                            )
                            .on_hover_text(
                                "Insert this diagram onto the canvas as an editable vector group",
                            )
                            .clicked()
                        {
                            insert_requested = true;
                        }
                    });
                });
            });

        // ── Optional Inline Mermaid Markup Editor ──
        if studio.mermaid_open {
            egui::Frame::new()
                .fill(palette.well)
                .stroke(Stroke::new(1.0, palette.stroke))
                .inner_margin(egui::Margin::symmetric(10, 6))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            egui::RichText::new("Mermaid Markup")
                                .strong()
                                .color(palette.accent),
                        );
                        if ui
                            .small_button("Apply to Diagram")
                            .on_hover_text("Parse Mermaid markup into editable diagram nodes")
                            .clicked()
                        {
                            match mermaid::parse_mermaid(&studio.mermaid_code) {
                                Ok(parsed) => {
                                    studio.selected_kind = parsed.kind;
                                    studio.issues = validate_diagram(&parsed);
                                    studio.status = format!(
                                        "Imported Mermaid {} ({} nodes, {} edges).",
                                        parsed.kind.label(),
                                        parsed.nodes.len(),
                                        parsed.edges.len()
                                    );
                                    studio.model = Some(parsed);
                                    studio.selected_node = None;
                                    studio.selected_edge = None;
                                    studio.mermaid_error = None;
                                }
                                Err(err) => {
                                    studio.mermaid_error = Some(err);
                                }
                            }
                        }
                        if ui
                            .add_enabled(
                                studio.model.is_some(),
                                egui::Button::new("Generate from Diagram").small(),
                            )
                            .on_hover_text("Export the current diagram back into Mermaid markup")
                            .clicked()
                            && let Some(model) = studio.model.as_ref()
                        {
                            studio.mermaid_code = mermaid::export_mermaid(model);
                            studio.mermaid_error = None;
                            studio.status = "Generated Mermaid markup from diagram.".to_owned();
                        }
                        if ui.small_button("Copy").clicked() {
                            ui.ctx().copy_text(studio.mermaid_code.clone());
                            studio.status = "Copied Mermaid markup to clipboard.".to_owned();
                        }
                        ui.menu_button("Sample ▾", |ui| {
                            for (lbl, sample) in [
                                ("Flowchart", mermaid::SAMPLE_FLOWCHART),
                                ("Sequence Diagram", mermaid::SAMPLE_SEQUENCE),
                                ("State Machine", mermaid::SAMPLE_STATE),
                                ("ER Diagram", mermaid::SAMPLE_ER),
                                ("Class Diagram", mermaid::SAMPLE_CLASS),
                            ] {
                                if ui.button(lbl).clicked() {
                                    studio.mermaid_code = sample.to_owned();
                                    studio.mermaid_error = None;
                                    ui.close();
                                }
                            }
                        });
                    });
                    if let Some(err) = studio.mermaid_error.as_deref() {
                        ui.colored_label(Color32::from_rgb(245, 118, 118), format!("Error: {err}"));
                    }
                    egui::ScrollArea::vertical()
                        .id_salt("diagram_studio_mermaid_scroll")
                        .max_height(126.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut studio.mermaid_code)
                                    .id_salt("diagram_studio_mermaid_edit")
                                    .code_editor()
                                    .desired_rows(5)
                                    .desired_width(f32::INFINITY)
                                    .font(FontId::monospace(11.5)),
                            );
                        });
                });
        }

        // ── Main Workspace: Canvas + Optional Right Inspector ──
        let status_height = 28.0;
        let main_h = (ui.available_height() - status_height - 4.0).max(260.0);
        let inspector_w = if studio.inspector_open { 256.0 } else { 0.0 };
        let gap = if studio.inspector_open { 8.0 } else { 0.0 };
        let canvas_w = (ui.available_width() - inspector_w - gap - 16.0).max(320.0);

        ui.horizontal_top(|ui| {
            ui.add_space(8.0);
            ui.vertical(|ui| {
                if !studio.parent_models.is_empty() {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "Subprocess depth: {}",
                                studio.parent_models.len()
                            ))
                            .small()
                            .color(palette.accent),
                        );
                        if ui.small_button("← Back to parent").clicked() {
                            return_to_parent(studio);
                        }
                    });
                }
                let canvas_h = if !studio.parent_models.is_empty() {
                    (main_h - 24.0).max(220.0)
                } else {
                    main_h
                };
                draw_diagram_canvas(ui, studio, palette, Vec2::new(canvas_w, canvas_h));
            });

            if studio.inspector_open {
                ui.add_space(gap);
                ui.allocate_ui_with_layout(
                    Vec2::new(inspector_w, main_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        egui::Frame::new()
                            .fill(palette.well)
                            .stroke(Stroke::new(1.0, palette.stroke))
                            .corner_radius(6.0)
                            .inner_margin(egui::Margin::same(10))
                            .show(ui, |ui| {
                                ui.set_min_height((main_h - 22.0).max(200.0));
                                egui::ScrollArea::vertical()
                                    .id_salt("diagram_studio_inspector_scroll")
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        draw_inspector(ui, studio, palette);
                                    });
                            });
                    },
                );
            }
        });

        // ── Bottom Status Bar ──
        ui.separator();
        egui::Frame::new()
            .fill(palette.well)
            .inner_margin(egui::Margin::symmetric(10, 4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(&studio.status)
                            .color(palette.text_dim)
                            .small(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(model) = studio.model.as_ref() {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} nodes · {} connectors · Click connector to edit/remove · Del deletes",
                                    model.nodes.len(),
                                    model.edges.len()
                                ))
                                .color(palette.text_dim)
                                .small(),
                            );
                        }
                    });
                });
            });
    }

    if insert_requested {
        insert_current_diagram(app);
    }
}

fn draw_inspector(
    ui: &mut egui::Ui,
    studio: &mut DiagramStudioState,
    palette: crate::theme::Palette,
) {
    let Some(model) = studio.model.as_mut() else {
        ui.label(egui::RichText::new("Inspector").strong());
        ui.separator();
        ui.label(
            egui::RichText::new(studio.selected_kind.description())
                .color(palette.text_dim)
                .small(),
        );
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new(format!(
                "{} starter types available.",
                DiagramKind::ALL.len()
            ))
            .color(palette.text_dim)
            .small(),
        );
        return;
    };

    // ── Selected Connector Inspector ──
    if let Some(edge_id) = studio.selected_edge {
        if let Some(idx) = model.edges.iter().position(|e| e.id == edge_id) {
            let (cur_from, cur_to) = (model.edges[idx].from, model.edges[idx].to);
            let node_options: Vec<(u64, String)> = model
                .nodes
                .iter()
                .map(|n| (n.id, node_display_label(model, n.id)))
                .collect();

            ui.label(
                egui::RichText::new(format!("Connector #{}", idx + 1))
                    .strong()
                    .color(palette.accent),
            );
            ui.separator();
            ui.label(egui::RichText::new("Label").small().color(palette.text_dim));
            ui.add(
                egui::TextEdit::singleline(&mut model.edges[idx].label)
                    .hint_text("Connector label")
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(4.0);
            ui.label(egui::RichText::new("From").small().color(palette.text_dim));
            let mut new_from = cur_from;
            egui::ComboBox::from_id_salt("ds-edge-from")
                .width(ui.available_width())
                .selected_text(node_display_label(model, cur_from))
                .show_ui(ui, |ui| {
                    for (id, lbl) in &node_options {
                        ui.selectable_value(&mut new_from, *id, lbl);
                    }
                });
            if new_from != cur_from && new_from != cur_to {
                model.edges[idx].from = new_from;
                studio.issues = validate_diagram(model);
            }
            ui.add_space(2.0);
            ui.label(egui::RichText::new("To").small().color(palette.text_dim));
            let mut new_to = cur_to;
            egui::ComboBox::from_id_salt("ds-edge-to")
                .width(ui.available_width())
                .selected_text(node_display_label(model, cur_to))
                .show_ui(ui, |ui| {
                    for (id, lbl) in &node_options {
                        ui.selectable_value(&mut new_to, *id, lbl);
                    }
                });
            if new_to != cur_to && new_to != model.edges[idx].from {
                model.edges[idx].to = new_to;
                studio.issues = validate_diagram(model);
            }
            ui.add_space(8.0);
            if ui.button("⇄ Reverse Direction").clicked() {
                reverse_connector(model, edge_id);
                studio.issues = validate_diagram(model);
                studio.status = "Reversed connector direction.".to_owned();
            }
            ui.add_space(4.0);
            if ui
                .add(
                    egui::Button::new(
                        egui::RichText::new("× Remove Connector")
                            .color(Color32::from_rgb(255, 196, 196)),
                    )
                    .fill(Color32::from_rgb(104, 42, 42)),
                )
                .clicked()
            {
                remove_connector(model, edge_id);
                studio.selected_edge = None;
                studio.issues = validate_diagram(model);
                studio.status = "Removed connector.".to_owned();
            }
            return;
        }
        studio.selected_edge = None;
    }

    // ── Selected Node Inspector ──
    if let Some(selected_id) = studio.selected_node {
        if let Some(order_idx) = model.nodes.iter().position(|n| n.id == selected_id) {
            let total_nodes = model.nodes.len();
            let node_kind = model.nodes[order_idx].kind;
            ui.label(
                egui::RichText::new(format!(
                    "Node #{} of {} · {}",
                    order_idx + 1,
                    total_nodes,
                    node_kind.label()
                ))
                .strong()
                .color(palette.accent),
            );
            ui.separator();
            ui.label(egui::RichText::new("Label").small().color(palette.text_dim));
            ui.add(
                egui::TextEdit::singleline(&mut model.nodes[order_idx].label)
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(4.0);
            ui.label(egui::RichText::new("Shape").small().color(palette.text_dim));
            let mut new_kind = node_kind;
            egui::ComboBox::from_id_salt("ds-node-kind")
                .width(ui.available_width())
                .selected_text(node_kind.label())
                .show_ui(ui, |ui| {
                    for k in DiagramNodeKind::ALL {
                        ui.selectable_value(&mut new_kind, k, k.label());
                    }
                });
            if new_kind != node_kind {
                model.nodes[order_idx].kind = new_kind;
                studio.issues = validate_diagram(model);
            }
            ui.add_space(6.0);
            let mut deleted_node = false;
            ui.horizontal(|ui| {
                if ui.small_button("Duplicate").clicked()
                    && let Some(new_id) = duplicate_node(model, selected_id)
                {
                    studio.selected_node = Some(new_id);
                    studio.issues = validate_diagram(model);
                    studio.status = "Duplicated node.".to_owned();
                }
                if ui
                    .add(
                        egui::Button::new(
                            egui::RichText::new("Delete").color(Color32::from_rgb(255, 196, 196)),
                        )
                        .fill(Color32::from_rgb(104, 42, 42))
                        .small(),
                    )
                    .clicked()
                {
                    remove_node(model, selected_id);
                    studio.selected_node = None;
                    studio.issues = validate_diagram(model);
                    studio.status = "Deleted node.".to_owned();
                    deleted_node = true;
                }
            });
            if deleted_node {
                return;
            }
            if node_kind == DiagramNodeKind::Subprocess {
                ui.add_space(4.0);
                if ui.button("Open / create subprocess").clicked() {
                    open_selected_subprocess(studio);
                    return;
                }
            }

            ui.separator();
            ui.label(egui::RichText::new("Add Connector").strong().small());
            let default_target = model
                .nodes
                .iter()
                .find(|n| n.id != selected_id)
                .map(|n| n.id);
            if studio.connector_target.is_none()
                || studio.connector_target == Some(selected_id)
                || !model
                    .nodes
                    .iter()
                    .any(|n| Some(n.id) == studio.connector_target)
            {
                studio.connector_target = default_target;
            }
            if model.nodes.len() >= 2 {
                egui::ComboBox::from_id_salt("diagram-studio-connector-target")
                    .width(ui.available_width())
                    .selected_text(
                        studio
                            .connector_target
                            .map(|id| node_display_label(model, id))
                            .unwrap_or_else(|| "Choose target".to_owned()),
                    )
                    .show_ui(ui, |ui| {
                        for n in &model.nodes {
                            if n.id != selected_id {
                                ui.selectable_value(
                                    &mut studio.connector_target,
                                    Some(n.id),
                                    node_display_label(model, n.id),
                                );
                            }
                        }
                    });
                ui.add(
                    egui::TextEdit::singleline(&mut studio.connector_label)
                        .hint_text("Optional label")
                        .desired_width(f32::INFINITY),
                );
                let can_connect = studio.connector_target.is_some_and(|t| t != selected_id);
                if ui
                    .add_enabled(can_connect, egui::Button::new("+ Connect").small())
                    .clicked()
                    && let Some(target) = studio.connector_target
                    && add_connector(model, selected_id, target, &studio.connector_label)
                {
                    studio.issues = validate_diagram(model);
                    studio.status = format!(
                        "Connected {} → {}.",
                        node_display_label(model, selected_id),
                        node_display_label(model, target)
                    );
                    studio.connector_label.clear();
                }
            }

            // Connected edges with instant inline remove button.
            ui.separator();
            ui.label(egui::RichText::new("Connected Edges").strong().small());
            let touched: Vec<(u64, String)> = model
                .edges
                .iter()
                .filter(|e| e.from == selected_id || e.to == selected_id)
                .map(|e| {
                    let text = if e.from == selected_id {
                        let lbl = if e.label.is_empty() {
                            ""
                        } else {
                            e.label.as_str()
                        };
                        format!("→ {} {lbl}", node_display_label(model, e.to))
                    } else {
                        let lbl = if e.label.is_empty() {
                            ""
                        } else {
                            e.label.as_str()
                        };
                        format!("← {} {lbl}", node_display_label(model, e.from))
                    };
                    (e.id, text.trim().to_owned())
                })
                .collect();
            if touched.is_empty() {
                ui.label(
                    egui::RichText::new("No connectors attached.")
                        .color(palette.text_dim)
                        .small(),
                );
            } else {
                let mut remove_edge_id: Option<u64> = None;
                for (eid, desc) in touched {
                    ui.horizontal(|ui| {
                        if ui
                            .small_button("×")
                            .on_hover_text("Remove connector")
                            .clicked()
                        {
                            remove_edge_id = Some(eid);
                        }
                        if ui.selectable_label(false, desc).clicked() {
                            studio.selected_edge = Some(eid);
                            studio.selected_node = None;
                        }
                    });
                }
                if let Some(eid) = remove_edge_id
                    && remove_connector(model, eid)
                {
                    studio.issues = validate_diagram(model);
                    studio.status = "Removed connector.".to_owned();
                }
            }
            return;
        }
        studio.selected_node = None;
    }

    // ── Diagram Overview (nothing selected) ──
    ui.label(egui::RichText::new("Diagram Overview").strong());
    ui.separator();
    ui.label(egui::RichText::new("Title").small().color(palette.text_dim));
    ui.add(egui::TextEdit::singleline(&mut model.title).desired_width(f32::INFINITY));

    ui.add_space(8.0);
    ui.label(
        egui::RichText::new(format!("Nodes ({})", model.nodes.len()))
            .strong()
            .small(),
    );
    let node_rows: Vec<(u64, String)> = model
        .nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.id, format!("#{} {}", i + 1, n.label)))
        .collect();
    for (nid, lbl) in node_rows {
        if ui.selectable_label(false, lbl).clicked() {
            studio.selected_node = Some(nid);
            studio.selected_edge = None;
        }
    }

    ui.add_space(8.0);
    ui.label(
        egui::RichText::new(format!("Connectors ({})", model.edges.len()))
            .strong()
            .small(),
    );
    let edge_rows: Vec<(u64, String)> = model
        .edges
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let from_i = node_display_index(model, e.from).unwrap_or(0);
            let to_i = node_display_index(model, e.to).unwrap_or(0);
            let lbl = if e.label.trim().is_empty() {
                format!("{}. #{from_i} → #{to_i}", i + 1)
            } else {
                format!("{}. #{from_i} → #{to_i}: {}", i + 1, e.label)
            };
            (e.id, lbl)
        })
        .collect();
    let mut remove_edge_id: Option<u64> = None;
    for (eid, lbl) in edge_rows {
        ui.horizontal(|ui| {
            if ui
                .small_button("×")
                .on_hover_text("Remove connector")
                .clicked()
            {
                remove_edge_id = Some(eid);
            }
            if ui.selectable_label(false, lbl).clicked() {
                studio.selected_edge = Some(eid);
                studio.selected_node = None;
            }
        });
    }
    if let Some(eid) = remove_edge_id
        && remove_connector(model, eid)
    {
        studio.issues = validate_diagram(model);
        studio.status = "Removed connector.".to_owned();
    }

    if !studio.issues.is_empty() {
        ui.add_space(8.0);
        ui.separator();
        ui.label(egui::RichText::new("Validation").strong().small());
        for issue in &studio.issues {
            let color = match issue.severity {
                ValidationSeverity::Error => Color32::from_rgb(235, 110, 110),
                ValidationSeverity::Warning => Color32::from_rgb(228, 178, 84),
            };
            ui.colored_label(
                color,
                egui::RichText::new(format!("{} · {}", issue.code, issue.message)).small(),
            );
        }
    }
}

fn apply_sequence_layout(model: &mut DiagramModel) {
    let count = model.nodes.len();
    if count == 0 {
        return;
    }
    let margin_x = 36.0;
    let gap = 24.0;
    let usable_w =
        (DESIGN_WIDTH - margin_x * 2.0 - gap * (count.saturating_sub(1) as f32)).max(120.0);
    let node_w = (usable_w / count as f32).clamp(112.0, 190.0);
    let total_w = node_w * count as f32 + gap * (count.saturating_sub(1) as f32);
    let start_x = ((DESIGN_WIDTH - total_w) * 0.5).max(16.0);
    for (idx, item) in model.nodes.iter_mut().enumerate() {
        item.size = Vec2::new(node_w, 56.0);
        item.position = Vec2::new(start_x + idx as f32 * (node_w + gap), 44.0);
    }
}

fn apply_grid_layout(model: &mut DiagramModel) {
    let cols = ((model.nodes.len() as f32).sqrt().ceil() as usize).max(1);
    let cell_w = (DESIGN_WIDTH - 80.0) / cols as f32;
    let rows = model.nodes.len().div_ceil(cols).max(1);
    let cell_h = (DESIGN_HEIGHT - 80.0) / rows as f32;
    for (i, item) in model.nodes.iter_mut().enumerate() {
        let col = i % cols;
        let row = i / cols;
        let x = 40.0 + col as f32 * cell_w + (cell_w - item.size.x) * 0.5;
        let y = 40.0 + row as f32 * cell_h + (cell_h - item.size.y) * 0.5;
        item.position = Vec2::new(
            x.clamp(0.0, DESIGN_WIDTH - item.size.x),
            y.clamp(0.0, DESIGN_HEIGHT - item.size.y),
        );
    }
}

fn apply_layered_layout(model: &mut DiagramModel) -> bool {
    if model.nodes.is_empty() {
        return false;
    }
    if model.kind == DiagramKind::UmlSequence {
        apply_sequence_layout(model);
        return true;
    }
    if model.edges.is_empty() {
        return false;
    }

    let known_ids: HashSet<u64> = model.nodes.iter().map(|node| node.id).collect();
    let mut indegree: HashMap<u64, usize> = model.nodes.iter().map(|node| (node.id, 0)).collect();
    let mut outgoing: HashMap<u64, Vec<u64>> = HashMap::new();

    for connector in &model.edges {
        if !known_ids.contains(&connector.from) || !known_ids.contains(&connector.to) {
            return false;
        }
        *indegree.entry(connector.to).or_insert(0) += 1;
        outgoing
            .entry(connector.from)
            .or_default()
            .push(connector.to);
    }

    let mut roots: Vec<u64> = indegree
        .iter()
        .filter_map(|(id, degree)| (*degree == 0).then_some(*id))
        .collect();
    roots.sort_unstable();

    let mut queue = VecDeque::from(roots);
    let mut ranks: HashMap<u64, usize> = HashMap::new();
    let mut visited = 0usize;

    while let Some(current) = queue.pop_front() {
        visited += 1;
        let current_rank = ranks.get(&current).copied().unwrap_or(0);
        if let Some(targets) = outgoing.get(&current) {
            let mut targets = targets.clone();
            targets.sort_unstable();
            for target in targets {
                let target_rank = ranks.entry(target).or_insert(0);
                *target_rank = (*target_rank).max(current_rank.saturating_add(1));
                if let Some(degree) = indegree.get_mut(&target) {
                    *degree = degree.saturating_sub(1);
                    if *degree == 0 {
                        queue.push_back(target);
                    }
                }
            }
        }
    }

    if visited != model.nodes.len() {
        return false;
    }

    let max_rank = ranks.values().copied().max().unwrap_or(0);
    let mut layers: HashMap<usize, Vec<u64>> = HashMap::new();
    for node in &model.nodes {
        layers
            .entry(ranks.get(&node.id).copied().unwrap_or(0))
            .or_default()
            .push(node.id);
    }
    for ids in layers.values_mut() {
        ids.sort_unstable();
    }

    let vertical_span = DESIGN_HEIGHT - 120.0;
    let vertical_step = if max_rank == 0 {
        0.0
    } else {
        vertical_span / max_rank as f32
    };
    let positions: HashMap<u64, Vec2> = layers
        .iter()
        .flat_map(|(rank, ids)| {
            ids.iter().enumerate().filter_map(|(index, id)| {
                let item = model.nodes.iter().find(|node| node.id == *id)?;
                let x_center = DESIGN_WIDTH * (index + 1) as f32 / (ids.len() + 1) as f32;
                let y_center = 60.0 + *rank as f32 * vertical_step + 30.0;
                Some((
                    *id,
                    Vec2::new(
                        (x_center - item.size.x * 0.5).clamp(0.0, DESIGN_WIDTH - item.size.x),
                        (y_center - item.size.y * 0.5).clamp(0.0, DESIGN_HEIGHT - item.size.y),
                    ),
                ))
            })
        })
        .collect();

    for item in &mut model.nodes {
        if let Some(position) = positions.get(&item.id) {
            item.position = *position;
        }
    }
    true
}

fn add_connector(model: &mut DiagramModel, source_id: u64, target_id: u64, label: &str) -> bool {
    if source_id == target_id
        || !model.nodes.iter().any(|node| node.id == source_id)
        || !model.nodes.iter().any(|node| node.id == target_id)
        || model
            .edges
            .iter()
            .any(|edge| edge.from == source_id && edge.to == target_id)
    {
        return false;
    }

    let id = model
        .edges
        .iter()
        .map(|edge| edge.id)
        .max()
        .unwrap_or(0)
        .saturating_add(1);
    model.edges.push(edge(id, source_id, target_id, label));
    true
}

fn edge_intersection(from: &DiagramNode, to: &DiagramNode) -> (Vec2, Vec2) {
    let a = node_center(from);
    let b = node_center(to);
    let direction = (b - a).normalized();
    let half_a = (from.size.x * 0.5 / direction.x.abs().max(0.0001))
        .min(from.size.y * 0.5 / direction.y.abs().max(0.0001));
    let half_b = (to.size.x * 0.5 / direction.x.abs().max(0.0001))
        .min(to.size.y * 0.5 / direction.y.abs().max(0.0001));
    (a + direction * half_a, b - direction * half_b)
}

fn diagram_to_vector_group(model: &DiagramModel, page_size: Vec2) -> Obj {
    let margin = 48.0;
    let scale = ((page_size.x - margin * 2.0) / DESIGN_WIDTH)
        .min((page_size.y - margin * 2.0) / DESIGN_HEIGHT)
        .clamp(0.1, 4.0);
    let offset = Vec2::new(
        (page_size.x - DESIGN_WIDTH * scale) * 0.5,
        (page_size.y - DESIGN_HEIGHT * scale) * 0.5,
    );
    let transform = |point: Vec2| offset + point * scale;
    let mut children = Vec::new();
    let connector_color = Color32::from_rgb(80, 89, 104);

    if model.kind == DiagramKind::UmlSequence {
        let lifeline_color = Color32::from_rgb(120, 128, 142);
        for item in &model.nodes {
            let x = transform(Vec2::new(item.position.x + item.size.x * 0.5, 0.0)).x;
            let y1 = transform(Vec2::new(0.0, item.position.y + item.size.y)).y;
            let y2 = transform(Vec2::new(0.0, DESIGN_HEIGHT - 30.0)).y;
            children.push(Obj::new(
                Shape::Line {
                    a: Vec2::new(x, y1),
                    b: Vec2::new(x, y2),
                },
                None,
                Some(lifeline_color),
            ));
        }
    }

    for (edge_idx, item) in model.edges.iter().enumerate() {
        let (Some(from), Some(to)) = (find_node(model, item.from), find_node(model, item.to))
        else {
            continue;
        };
        let (start, end, label_at) = if model.kind == DiagramKind::UmlSequence {
            let y_top = (from.position.y + from.size.y).max(to.position.y + to.size.y) + 20.0;
            let y_bot = DESIGN_HEIGHT - 40.0;
            let y = sequence_message_y(edge_idx, model.edges.len(), y_top, y_bot);
            let s = transform(Vec2::new(from.position.x + from.size.x * 0.5, y));
            let e = transform(Vec2::new(to.position.x + to.size.x * 0.5, y));
            (s, e, (s + e) * 0.5 + Vec2::new(0.0, -12.0 * scale))
        } else {
            let (from_point, to_point) = edge_intersection(from, to);
            let mut s = transform(from_point);
            let mut e = transform(to_point);
            let dir = (e - s).normalized();
            let normal = Vec2::new(-dir.y, dir.x);
            if has_reverse_edge(model, item) {
                s += normal * 10.0 * scale;
                e += normal * 10.0 * scale;
            }
            let lat = (s + e) * 0.5 + Vec2::new(5.0, -10.0) * scale;
            (s, e, lat)
        };
        children.push(Obj::new(
            Shape::Line { a: start, b: end },
            None,
            Some(connector_color),
        ));
        let direction = (end - start).normalized();
        if direction.length_sq() > 0.0 {
            let normal = Vec2::new(-direction.y, direction.x);
            let base = end - direction * 10.0 * scale;
            let points = vec![
                end,
                base + normal * 4.0 * scale,
                base - normal * 4.0 * scale,
            ];
            children.push(Obj::new(
                Shape::Path {
                    points,
                    closed: true,
                    handles: Vec::new(),
                },
                Some(connector_color),
                Some(connector_color),
            ));
        }
        if !item.label.is_empty() {
            children.push(Obj::new(
                Shape::Text {
                    at: label_at,
                    text: item.label.clone(),
                    size: 11.0 * scale,
                    bold: false,
                    italic: false,
                    font_family: "Sans-Serif".to_owned(),
                },
                Some(Color32::from_rgb(52, 59, 70)),
                None,
            ));
        }
    }

    for item in &model.nodes {
        let transformed = transform(item.position);
        let rect = Rect::from_min_size(Pos2::new(transformed.x, transformed.y), item.size * scale);
        let fill = node_color(item.kind);
        let border = node_border(item.kind);
        let shape = match item.kind {
            DiagramNodeKind::Start | DiagramNodeKind::End | DiagramNodeKind::Topic => {
                Shape::Ellipse {
                    center: rect.center().to_vec2(),
                    radius: rect.size() * 0.5,
                    filled: true,
                }
            }
            DiagramNodeKind::Decision => Shape::Path {
                points: vec![
                    rect.center_top().to_vec2(),
                    rect.right_center().to_vec2(),
                    rect.center_bottom().to_vec2(),
                    rect.left_center().to_vec2(),
                ],
                closed: true,
                handles: Vec::new(),
            },
            _ => Shape::Rect {
                min: rect.min.to_vec2(),
                max: rect.max.to_vec2(),
                corner_radius: if item.kind == DiagramNodeKind::Person {
                    7.0 * scale
                } else {
                    2.0 * scale
                },
                filled: true,
            },
        };
        let mut body = Obj::new(shape, Some(fill), Some(border));
        body.name = format!("{} — {}", item.kind_label(), item.label);
        if item.kind == DiagramNodeKind::Subprocess {
            let inset = rect.shrink(5.0 * scale);
            children.push(Obj::new(
                Shape::Rect {
                    min: inset.min.to_vec2(),
                    max: inset.max.to_vec2(),
                    corner_radius: 1.0,
                    filled: false,
                },
                None,
                Some(border),
            ));
        }
        children.push(body);
        children.push(Obj::new(
            Shape::Text {
                at: rect.min.to_vec2() + Vec2::new(8.0, rect.height() * 0.5 - 7.0),
                text: item.label.clone(),
                size: 12.0 * scale,
                bold: item.kind == DiagramNodeKind::Person || item.kind == DiagramNodeKind::Class,
                italic: false,
                font_family: "Sans-Serif".to_owned(),
            },
            Some(Color32::from_rgb(35, 39, 46)),
            None,
        ));
    }

    let mut group = Obj::new(Shape::Group { children }, None, None);
    group.name = format!("Diagram Studio — {}", model.title);
    group
}

impl DiagramNode {
    fn kind_label(&self) -> &'static str {
        match self.kind {
            DiagramNodeKind::Start => "Start",
            DiagramNodeKind::Process => "Process",
            DiagramNodeKind::Decision => "Decision",
            DiagramNodeKind::End => "End",
            DiagramNodeKind::Subprocess => "Subprocess",
            DiagramNodeKind::Person => "Person",
            DiagramNodeKind::Topic => "Topic",
            DiagramNodeKind::Device => "Device",
            DiagramNodeKind::Class => "Class",
            DiagramNodeKind::Entity => "Entity",
            DiagramNodeKind::Room => "Room",
            DiagramNodeKind::DataStore => "Data store",
            DiagramNodeKind::Service => "Service",
        }
    }
}

fn insert_current_diagram(app: &mut FireCraft) {
    let Some(model) = app.code_workspace.diagram_studio.model.clone() else {
        app.status = "Create a diagram template before inserting it.".to_owned();
        return;
    };
    let page = app.doc().page();
    let group = diagram_to_vector_group(&model, Vec2::new(page.width, page.height));
    app.push_undo("Diagram Studio: Insert vector diagram");
    let index = app.push_object(group);
    app.select_single(Some(index));
    app.status = format!("Inserted '{}' as an editable vector group.", model.title);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_starter_template_has_unique_nodes_and_valid_edge_references() {
        for kind in DiagramKind::ALL {
            let model = starter_template(kind);
            let issues = validate_diagram(&model);
            assert!(
                !issues
                    .iter()
                    .any(|issue| issue.severity == ValidationSeverity::Error),
                "{} starter template has errors: {:?}",
                kind.label(),
                issues
                    .iter()
                    .map(|issue| (&issue.code, &issue.message))
                    .collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn flowchart_requires_a_reachable_end_and_decision_outcomes() {
        let mut model = starter_template(DiagramKind::Flowchart);
        model.edges.retain(|item| !matches!(item.id, 3..=6));
        let issues = validate_diagram(&model);
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == "flowchart.decision-branches")
        );
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == "flowchart.end-unreachable")
        );
    }

    #[test]
    fn org_chart_rejects_reporting_cycles() {
        let mut model = starter_template(DiagramKind::OrgChart);
        model.edges.push(edge(99, 4, 1, "invalid loop"));
        let issues = validate_diagram(&model);
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == "orgchart.reporting-cycle")
        );
    }

    #[test]
    fn generic_validation_rejects_duplicate_ids_and_dangling_edges() {
        let mut model = starter_template(DiagramKind::MindMap);
        model.nodes.push(model.nodes[0].clone());
        model.edges.push(edge(99, 1, 9999, "missing"));
        let issues = validate_diagram(&model);
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == "graph.duplicate-node-id")
        );
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == "graph.dangling-edge")
        );
    }

    #[test]
    fn layered_layout_is_deterministic_and_rejects_cycles() {
        let mut model = starter_template(DiagramKind::Flowchart);
        assert!(apply_layered_layout(&mut model));
        let first_positions: Vec<(u64, Vec2)> = model
            .nodes
            .iter()
            .map(|node| (node.id, node.position))
            .collect();
        assert!(apply_layered_layout(&mut model));
        let second_positions: Vec<(u64, Vec2)> = model
            .nodes
            .iter()
            .map(|node| (node.id, node.position))
            .collect();
        assert_eq!(first_positions, second_positions);

        let mut cyclic = starter_template(DiagramKind::OrgChart);
        cyclic.edges.push(edge(99, 4, 1, "cycle"));
        assert!(!apply_layered_layout(&mut cyclic));
    }

    #[test]
    fn connector_controls_model_adds_a_labeled_edge_and_validation_updates() {
        let mut model = starter_template(DiagramKind::MindMap);
        assert!(add_connector(&mut model, 2, 1, "owns"));
        assert!(
            model
                .edges
                .iter()
                .any(|item| item.from == 2 && item.to == 1 && item.label == "owns")
        );
        assert!(!add_connector(&mut model, 1, 2, "duplicate"));
        assert!(!add_connector(&mut model, 1, 1, "self"));
        assert!(!add_connector(&mut model, 1, 9999, "missing"));
        assert!(
            !validate_diagram(&model)
                .iter()
                .any(|issue| issue.code == "graph.dangling-edge")
        );
    }

    #[test]
    fn subprocess_drill_down_and_back_preserve_child_edits_in_session() {
        let mut state = DiagramStudioState {
            model: Some(starter_template(DiagramKind::Flowchart)),
            selected_node: Some(5),
            ..DiagramStudioState::default()
        };

        assert!(open_selected_subprocess(&mut state));
        assert_eq!(state.parent_models.len(), 1);
        let child_id = state.model.as_ref().unwrap().id.clone();
        assert!(
            state
                .model
                .as_ref()
                .unwrap()
                .title
                .contains("Provision access")
        );

        state.model.as_mut().unwrap().title.push_str(" — edited");
        assert!(return_to_parent(&mut state));
        assert_eq!(state.selected_node, Some(5));
        assert!(
            state.model.as_ref().unwrap().nodes[4]
                .child_diagram_id
                .is_some()
        );
        assert!(state.child_diagrams.contains_key(&child_id));

        assert!(open_selected_subprocess(&mut state));
        assert!(state.model.as_ref().unwrap().title.contains("edited"));
    }

    #[test]
    fn disabled_window_request_is_revoked() {
        let mut app = FireCraft::new(None);
        app.code_workspace.diagram_studio.open = true;
        show_window(&egui::Context::default(), &mut app);
        assert!(!app.code_workspace.diagram_studio.open);
    }

    #[test]
    fn vector_output_is_a_single_group_with_native_vector_children() {
        let model = starter_template(DiagramKind::Flowchart);
        let object = diagram_to_vector_group(&model, Vec2::new(1200.0, 900.0));
        match object.kind {
            Shape::Group { children } => {
                assert!(children.len() >= model.nodes.len() * 2);
                assert_eq!(object.name, "Diagram Studio — Flowchart — starter");
            }
            _ => panic!("diagram export should be one grouped vector object"),
        }
    }

    #[test]
    fn inserting_diagram_is_one_undoable_vector_group() {
        let mut app = FireCraft::new(None);
        app.code_workspace.set_extension_enabled(EXTENSION_ID, true);
        app.code_workspace.diagram_studio.model = Some(starter_template(DiagramKind::Flowchart));
        let before = app.doc().page().layers[0].objects.len();

        insert_current_diagram(&mut app);
        let objects = &app.doc().page().layers[0].objects;
        assert_eq!(objects.len(), before + 1);
        assert!(matches!(
            objects.last().map(|object| &object.kind),
            Some(Shape::Group { .. })
        ));

        app.undo_action();
        assert_eq!(app.doc().page().layers[0].objects.len(), before);
        app.redo_action();
        let objects = &app.doc().page().layers[0].objects;
        assert_eq!(objects.len(), before + 1);
        assert!(matches!(
            objects.last().map(|object| &object.kind),
            Some(Shape::Group { .. })
        ));
    }

    #[test]
    fn sequence_layout_places_participants_in_one_horizontal_row() {
        let mut model = mermaid::parse_mermaid(mermaid::SAMPLE_SEQUENCE).expect("sequence parses");
        assert!(apply_layered_layout(&mut model));
        let first_y = model.nodes[0].position.y;
        for n in &model.nodes {
            assert!(
                (n.position.y - first_y).abs() < 0.5,
                "participant '{}' wrapped to y={} instead of y={}",
                n.label,
                n.position.y,
                first_y
            );
        }
        assert!(model.nodes[0].position.x < model.nodes[1].position.x);
        assert!(model.nodes[1].position.x < model.nodes[2].position.x);
    }

    #[test]
    fn connector_remove_reverse_and_node_delete_clean_up_edges() {
        let mut model = starter_template(DiagramKind::Flowchart);
        let initial_edges = model.edges.len();
        let first_edge = model.edges[0].clone();
        assert!(reverse_connector(&mut model, first_edge.id));
        assert_eq!(model.edges[0].from, first_edge.to);
        assert_eq!(model.edges[0].to, first_edge.from);
        assert!(remove_connector(&mut model, first_edge.id));
        assert_eq!(model.edges.len(), initial_edges - 1);
        assert!(!remove_connector(&mut model, 9999));

        let dup_id = duplicate_node(&mut model, 2).expect("duplicates node");
        assert!(model.nodes.iter().any(|n| n.id == dup_id));
        assert!(remove_node(&mut model, 3));
        assert!(!model.edges.iter().any(|e| e.from == 3 || e.to == 3));
    }

    #[test]
    fn hit_testing_bidirectional_detection_and_display_index() {
        let model = starter_template(DiagramKind::UmlSequence);
        assert_eq!(node_display_index(&model, 1), Some(1));
        assert_eq!(node_display_index(&model, 4), Some(4));
        assert_eq!(node_display_index(&model, 999), None);

        let e2 = model
            .edges
            .iter()
            .find(|e| e.from == 2 && e.to == 3)
            .unwrap();
        assert!(has_reverse_edge(&model, e2));
        let e1 = model
            .edges
            .iter()
            .find(|e| e.from == 1 && e.to == 2)
            .unwrap();
        assert!(!has_reverse_edge(&model, e1));

        let d_on = dist_to_segment(
            Pos2::new(50.0, 2.0),
            Pos2::new(0.0, 0.0),
            Pos2::new(100.0, 0.0),
        );
        assert!((d_on - 2.0).abs() < 0.001);
        let d_end = dist_to_segment(
            Pos2::new(110.0, 0.0),
            Pos2::new(0.0, 0.0),
            Pos2::new(100.0, 0.0),
        );
        assert!((d_end - 10.0).abs() < 0.001);
    }
}
