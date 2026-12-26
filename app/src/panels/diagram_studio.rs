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

#[derive(Clone, Debug)]
pub struct DiagramStudioState {
    pub open: bool,
    pub selected_kind: DiagramKind,
    pub model: Option<DiagramModel>,
    pub selected_node: Option<u64>,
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
            selected_kind: DiagramKind::Flowchart,
            model: None,
            selected_node: None,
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
                    120.0,
                    70.0,
                    150.0,
                    64.0,
                ),
                node(
                    2,
                    DiagramNodeKind::Service,
                    "Web app",
                    420.0,
                    70.0,
                    160.0,
                    64.0,
                ),
                node(3, DiagramNodeKind::Service, "API", 720.0, 70.0, 160.0, 64.0),
                node(
                    4,
                    DiagramNodeKind::DataStore,
                    "Database",
                    720.0,
                    470.0,
                    160.0,
                    64.0,
                ),
            ],
            vec![
                edge(1, 1, 2, "1. Submit"),
                edge(2, 2, 3, "2. Request"),
                edge(3, 3, 4, "3. Query"),
                edge(4, 4, 3, "4. Result"),
                edge(5, 3, 2, "5. Response"),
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

fn design_rect(position: Vec2, size: Vec2, canvas: Rect) -> Rect {
    let scale = (canvas.width() / DESIGN_WIDTH).min(canvas.height() / DESIGN_HEIGHT);
    let offset =
        canvas.center() - Vec2::new(DESIGN_WIDTH * scale * 0.5, DESIGN_HEIGHT * scale * 0.5);
    Rect::from_min_size(
        Pos2::new(offset.x + position.x * scale, offset.y + position.y * scale),
        size * scale,
    )
}

fn draw_diagram_canvas(ui: &mut egui::Ui, studio: &mut DiagramStudioState) {
    let (response, painter) = ui.allocate_painter(
        Vec2::new(ui.available_width().max(420.0), 430.0),
        Sense::hover(),
    );
    let canvas = response.rect.shrink(12.0);
    painter.rect_filled(canvas, 2.0, ui.visuals().extreme_bg_color);
    painter.rect_stroke(
        canvas,
        2.0,
        Stroke::new(1.0, ui.visuals().widgets.noninteractive.bg_stroke.color),
        egui::StrokeKind::Inside,
    );

    let Some(model) = studio.model.as_mut() else {
        painter.text(
            canvas.center(),
            Align2::CENTER_CENTER,
            "Choose a diagram type and create a starter template.",
            FontId::proportional(15.0),
            ui.visuals().text_color(),
        );
        return;
    };

    for item in &model.edges {
        let (Some(from), Some(to)) = (find_node(model, item.from), find_node(model, item.to))
        else {
            continue;
        };
        let (start, end) = edge_intersection(from, to);
        let screen_start = design_rect(start, Vec2::ZERO, canvas).min;
        let screen_end = design_rect(end, Vec2::ZERO, canvas).min;
        let stroke = Stroke::new(1.5, ui.visuals().widgets.inactive.fg_stroke.color);
        painter.line_segment([screen_start, screen_end], stroke);
        let direction = (screen_end - screen_start).normalized();
        if direction.length_sq() > 0.0 {
            let normal = Vec2::new(-direction.y, direction.x);
            let base = screen_end - direction * 9.0;
            painter.add(egui::Shape::convex_polygon(
                vec![screen_end, base + normal * 4.0, base - normal * 4.0],
                stroke.color,
                Stroke::NONE,
            ));
        }
        if !item.label.is_empty() {
            painter.text(
                screen_start.lerp(screen_end, 0.5) + Vec2::new(5.0, -9.0),
                Align2::LEFT_CENTER,
                &item.label,
                FontId::proportional(11.0),
                ui.visuals().text_color(),
            );
        }
    }

    let scale = (canvas.width() / DESIGN_WIDTH).min(canvas.height() / DESIGN_HEIGHT);
    let offset =
        canvas.center() - Vec2::new(DESIGN_WIDTH * scale * 0.5, DESIGN_HEIGHT * scale * 0.5);
    for item in &mut model.nodes {
        let rect = design_rect(item.position, item.size, canvas);
        let response = ui.interact(
            rect,
            ui.make_persistent_id(("diagram-studio-node", item.id)),
            Sense::click_and_drag(),
        );
        if response.clicked() {
            studio.selected_node = Some(item.id);
        }
        if response.dragged()
            && let Some(pointer) = response.interact_pointer_pos()
        {
            item.position = Vec2::new(
                ((pointer.x - offset.x) / scale - item.size.x * 0.5)
                    .clamp(0.0, DESIGN_WIDTH - item.size.x),
                ((pointer.y - offset.y) / scale - item.size.y * 0.5)
                    .clamp(0.0, DESIGN_HEIGHT - item.size.y),
            );
            studio.selected_node = Some(item.id);
        }

        let selected = studio.selected_node == Some(item.id);
        let fill = node_color(item.kind);
        let border = if selected {
            ui.visuals().selection.bg_fill
        } else {
            node_border(item.kind)
        };
        let stroke = Stroke::new(if selected { 2.5 } else { 1.2 }, border);
        match item.kind {
            DiagramNodeKind::Start | DiagramNodeKind::End | DiagramNodeKind::Topic => {
                painter.rect_filled(rect, rect.height() * 0.45, fill);
                painter.rect_stroke(rect, rect.height() * 0.45, stroke, egui::StrokeKind::Inside);
            }
            DiagramNodeKind::Decision => {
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
                painter.rect_filled(rect, 6.0, fill);
                painter.rect_stroke(rect, 6.0, stroke, egui::StrokeKind::Inside);
            }
            _ => {
                painter.rect_filled(rect, 2.0, fill);
                painter.rect_stroke(rect, 2.0, stroke, egui::StrokeKind::Inside);
                if item.kind == DiagramNodeKind::Subprocess {
                    painter.rect_stroke(rect.shrink(5.0), 0.0, stroke, egui::StrokeKind::Inside);
                }
            }
        }
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            &item.label,
            FontId::proportional(12.0),
            Color32::from_rgb(35, 39, 46),
        );
    }
    ui.label("Drag nodes to reposition them. Select a node to edit its label below.");
}

pub fn show_window(ctx: &egui::Context, app: &mut FireCraft) {
    if !app.code_workspace.extension_enabled(EXTENSION_ID) {
        app.code_workspace.diagram_studio.open = false;
        return;
    }
    let mut open = app.code_workspace.diagram_studio.open;
    egui::Window::new("Diagram Studio")
        .id(egui::Id::unique("firecraft-diagram-studio-window"))
        .open(&mut open)
        .default_size([980.0, 680.0])
        .resizable(true)
        .show(ctx, |ui| render_window(ui, app));
    app.code_workspace.diagram_studio.open = open;
}

fn render_window(ui: &mut egui::Ui, app: &mut FireCraft) {
    let mut insert_requested = false;
    let palette = app.palette;

    {
        let studio = &mut app.code_workspace.diagram_studio;
        ui.horizontal_wrapped(|ui| {
            ui.label("Diagram type");
            egui::ComboBox::from_id_salt("diagram-studio-kind")
                .selected_text(studio.selected_kind.label())
                .show_ui(ui, |ui| {
                    for kind in DiagramKind::ALL {
                        ui.selectable_value(&mut studio.selected_kind, kind, kind.label());
                    }
                });
            if ui.button("Create template").clicked() {
                studio.model = Some(starter_template(studio.selected_kind));
                studio.parent_models.clear();
                studio.child_diagrams.clear();
                studio.selected_node = None;
                studio.connector_target = None;
                studio.connector_label.clear();
                studio.issues = studio
                    .model
                    .as_ref()
                    .map_or_else(Vec::new, validate_diagram);
                studio.status =
                    format!("Created {} starter template.", studio.selected_kind.label());
            }
            if ui
                .add_enabled(
                    studio.model.is_some(),
                    egui::Button::new("Add process node"),
                )
                .clicked()
                && let Some(model) = studio.model.as_mut()
            {
                let id = model
                    .nodes
                    .iter()
                    .map(|n| n.id)
                    .max()
                    .unwrap_or(0)
                    .saturating_add(1);
                let y = model
                    .nodes
                    .iter()
                    .map(|n| n.position.y + n.size.y)
                    .fold(50.0_f32, f32::max)
                    + 28.0;
                model.nodes.push(node(
                    id,
                    DiagramNodeKind::Process,
                    "New process",
                    410.0,
                    y.min(560.0),
                    180.0,
                    64.0,
                ));
                studio.selected_node = Some(id);
                studio.issues = validate_diagram(model);
                studio.status =
                    "Added a process node. Select it and use Connect to to add an edge.".to_owned();
            }
            if ui
                .add_enabled(studio.model.is_some(), egui::Button::new("Validate"))
                .clicked()
                && let Some(model) = studio.model.as_ref()
            {
                studio.issues = validate_diagram(model);
                studio.status = format!("Validation found {} issue(s).", studio.issues.len());
            }
            if ui
                .add_enabled(
                    studio
                        .model
                        .as_ref()
                        .is_some_and(|model| !model.edges.is_empty()),
                    egui::Button::new("Auto layout"),
                )
                .clicked()
                && let Some(model) = studio.model.as_mut()
            {
                if apply_layered_layout(model) {
                    studio.status = "Applied deterministic layered layout.".to_owned();
                } else {
                    studio.status =
                        "Auto layout requires a connected acyclic graph with valid endpoints."
                            .to_owned();
                }
            }
            let has_errors = studio
                .issues
                .iter()
                .any(|i| i.severity == ValidationSeverity::Error);
            if ui
                .add_enabled(
                    studio.model.is_some() && !has_errors,
                    egui::Button::new("Insert as vector group"),
                )
                .clicked()
            {
                insert_requested = true;
            }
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
        });

        if studio.mermaid_open {
            ui.add_space(4.0);
            egui::Frame::new()
                .fill(palette.well)
                .stroke(Stroke::new(1.0, palette.stroke))
                .corner_radius(4.0)
                .inner_margin(egui::Margin::same(8))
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
                        .max_height(140.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut studio.mermaid_code)
                                    .id_salt("diagram_studio_mermaid_edit")
                                    .code_editor()
                                    .desired_rows(6)
                                    .desired_width(f32::INFINITY)
                                    .font(FontId::monospace(11.5)),
                            );
                        });
                });
        }

        ui.separator();
        ui.horizontal(|ui| {
            if let Some(model) = studio.model.as_ref() {
                ui.heading(&model.title);
                ui.label(format!(
                    "{} nodes · {} connectors",
                    model.nodes.len(),
                    model.edges.len()
                ));
            } else {
                ui.heading("Template library");
            }
        });
        ui.horizontal(|ui| {
            ui.label(studio.selected_kind.description());
            ui.label(format!("{} starter types", DiagramKind::ALL.len()));
        });
        draw_diagram_canvas(ui, studio);

        ui.horizontal_wrapped(|ui| {
            if !studio.parent_models.is_empty() {
                ui.label(format!("Subprocess depth: {}", studio.parent_models.len()));
                if ui.button("Back to parent").clicked() {
                    return_to_parent(studio);
                }
            }
            let selected_is_subprocess = studio
                .model
                .as_ref()
                .and_then(|model| {
                    studio
                        .selected_node
                        .and_then(|id| model.nodes.iter().find(|node| node.id == id))
                })
                .is_some_and(|node| node.kind == DiagramNodeKind::Subprocess);
            if selected_is_subprocess && ui.button("Open / create subprocess").clicked() {
                open_selected_subprocess(studio);
            }
        });

        if let Some(model) = studio.model.as_mut()
            && let Some(selected_id) = studio.selected_node
            && let Some(selected) = model.nodes.iter_mut().find(|node| node.id == selected_id)
        {
            ui.horizontal(|ui| {
                ui.label(format!("Node {}:", selected.id));
                ui.add(egui::TextEdit::singleline(&mut selected.label).desired_width(260.0));
                ui.label(format!("{:?}", selected.kind));
            });
        }

        draw_connector_controls(ui, studio);

        if !studio.status.is_empty() {
            ui.label(
                egui::RichText::new(&studio.status)
                    .color(palette.text_dim)
                    .small(),
            );
        }
        if !studio.issues.is_empty() {
            ui.separator();
            ui.label(egui::RichText::new("Validation").strong());
            egui::ScrollArea::vertical()
                .max_height(100.0)
                .show(ui, |ui| {
                    for issue in &studio.issues {
                        let color = match issue.severity {
                            ValidationSeverity::Error => Color32::from_rgb(190, 65, 65),
                            ValidationSeverity::Warning => Color32::from_rgb(178, 126, 42),
                        };
                        ui.colored_label(color, format!("{} · {}", issue.code, issue.message));
                    }
                });
        } else if studio.model.is_some() {
            ui.label(
                egui::RichText::new("No issues found by the current starter rule set.")
                    .color(palette.text_dim)
                    .small(),
            );
        }
    }

    if insert_requested {
        insert_current_diagram(app);
    }
}

fn apply_layered_layout(model: &mut DiagramModel) -> bool {
    if model.nodes.is_empty() || model.edges.is_empty() {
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

fn draw_connector_controls(ui: &mut egui::Ui, studio: &mut DiagramStudioState) {
    let Some(source_id) = studio.selected_node else {
        return;
    };
    let Some(model) = studio.model.as_mut() else {
        return;
    };
    if model.nodes.len() < 2 || !model.nodes.iter().any(|node| node.id == source_id) {
        return;
    }

    let default_target = model
        .nodes
        .iter()
        .find(|node| node.id != source_id)
        .map(|node| node.id);
    if studio.connector_target.is_none()
        || studio.connector_target == Some(source_id)
        || !model
            .nodes
            .iter()
            .any(|node| Some(node.id) == studio.connector_target)
    {
        studio.connector_target = default_target;
    }

    ui.horizontal_wrapped(|ui| {
        ui.label("Connect to");
        egui::ComboBox::from_id_salt("diagram-studio-connector-target")
            .selected_text(
                studio
                    .connector_target
                    .and_then(|id| model.nodes.iter().find(|node| node.id == id))
                    .map(|node| format!("{} · {}", node.id, node.label))
                    .unwrap_or_else(|| "Choose target".to_owned()),
            )
            .show_ui(ui, |ui| {
                for node in &model.nodes {
                    if node.id != source_id {
                        ui.selectable_value(
                            &mut studio.connector_target,
                            Some(node.id),
                            format!("{} · {}", node.id, node.label),
                        );
                    }
                }
            });
        ui.add(
            egui::TextEdit::singleline(&mut studio.connector_label)
                .hint_text("Connector label")
                .desired_width(150.0),
        );
        let can_connect = studio
            .connector_target
            .is_some_and(|target| target != source_id);
        if ui
            .add_enabled(can_connect, egui::Button::new("Add connector"))
            .clicked()
            && let Some(target) = studio.connector_target
            && add_connector(model, source_id, target, &studio.connector_label)
        {
            studio.issues = validate_diagram(model);
            studio.status = format!("Added connector {source_id} → {target}.");
            studio.connector_label.clear();
        }
    });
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

    for item in &model.edges {
        let (Some(from), Some(to)) = (find_node(model, item.from), find_node(model, item.to))
        else {
            continue;
        };
        let (from_point, to_point) = edge_intersection(from, to);
        let start = transform(from_point);
        let end = transform(to_point);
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
            let at = (start + end) * 0.5 + Vec2::new(5.0, -10.0) * scale;
            children.push(Obj::new(
                Shape::Text {
                    at,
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
}
