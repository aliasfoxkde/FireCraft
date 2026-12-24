//! Shared semantic diagram data and validation.
//!
//! This crate contains no UI or platform services. Diagram edits are data
//! transformations; callers commit their result through the canonical
//! `engine::Session`.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Current semantic workspace schema version.
pub const SCHEMA_VERSION: u32 = 1;
/// Maximum serialized semantic payload accepted from a file or document.
pub const MAX_PAYLOAD_BYTES: usize = 16 * 1024 * 1024;
/// Maximum pages in one semantic workspace.
pub const MAX_PAGES: usize = 1024;
/// Maximum diagrams in one semantic workspace.
pub const MAX_DIAGRAMS: usize = 1024;
/// Maximum layers in one semantic workspace.
pub const MAX_LAYERS: usize = 4096;
/// Maximum nodes in one semantic workspace.
pub const MAX_NODES: usize = 100_000;
/// Maximum edges in one semantic workspace.
pub const MAX_EDGES: usize = 200_000;
/// Maximum ports in one semantic workspace.
pub const MAX_PORTS: usize = 1_000_000;
/// Maximum nodes, edges and ports combined in one diagram workspace.
pub const MAX_RECORDS: usize = MAX_NODES + MAX_EDGES + MAX_PORTS;
/// Maximum UTF-8 bytes in a stable identifier.
pub const MAX_ID_BYTES: usize = 128;

/// Extension namespace stored in the canonical document.
pub const EXTENSION_NAMESPACE: &str = "core.diagram-studio";

/// A versioned container for one or more semantic diagrams.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DiagramWorkspace {
    /// Schema version used to encode this workspace.
    pub schema_version: u32,
    /// Stable identifier of the active diagram.
    pub active_diagram_id: String,
    /// Diagrams in stable display order.
    pub diagrams: Vec<DiagramDocument>,
    /// Unknown future workspace fields preserved during round trips.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// One semantic diagram document with stable pages, layers and graph records.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DiagramDocument {
    /// Stable document identifier.
    pub id: String,
    /// Human-readable title.
    pub title: String,
    /// Declared diagram family identifier, such as `flowchart` or `uml.class`.
    pub kind: String,
    /// Coordinate unit used by all page and node geometry.
    pub unit: DiagramUnit,
    /// Pages in stable display order.
    pub pages: Vec<DiagramPage>,
    /// Layers in stable display order.
    pub layers: Vec<DiagramLayer>,
    /// Semantic nodes.
    pub nodes: Vec<DiagramNode>,
    /// Semantic connectors and relationships.
    pub edges: Vec<DiagramEdge>,
    /// Semantic containers, groups, lanes and subprocess boundaries.
    pub containers: Vec<DiagramContainer>,
    /// Reusable style tokens.
    pub styles: Vec<DiagramStyle>,
    /// Reusable stencil/master definitions.
    pub masters: Vec<DiagramMaster>,
    /// Optional validation profile.
    pub rule_profile: Option<RuleProfile>,
    /// Optional local data snapshots. Credential material has no field here.
    pub data_sources: Vec<DataSourceSnapshot>,
    /// Typed bindings to local snapshot records and fields.
    pub bindings: Vec<DataBinding>,
    /// Diagram metadata retained as structured JSON.
    #[serde(default)]
    pub metadata: BTreeMap<String, Value>,
    /// Unknown future document fields preserved during round trips.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Explicit measurement unit for semantic geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagramUnit {
    /// CSS-like pixels at the document's declared scale.
    Pixel,
    /// Typographic points.
    Point,
    /// Millimeters.
    Millimeter,
    /// Inches.
    Inch,
}

/// Diagram page with stable dimensions and background.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DiagramPage {
    /// Stable page identifier.
    pub id: String,
    /// Human-readable page title.
    pub title: String,
    /// Width in the document's declared unit.
    pub width: f64,
    /// Height in the document's declared unit.
    pub height: f64,
    /// Optional background token.
    pub background: Option<String>,
    /// Unknown future page fields preserved during round trips.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Page-owned drawing layer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DiagramLayer {
    /// Stable layer identifier.
    pub id: String,
    /// Page owning this layer.
    pub page_id: String,
    /// Human-readable layer name.
    pub name: String,
    /// Whether the layer is visible.
    pub visible: bool,
    /// Whether edits are refused for this layer.
    pub locked: bool,
    /// Unknown future layer fields preserved during round trips.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Semantic node and its platform-neutral geometry.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DiagramNode {
    /// Stable node identifier.
    pub id: String,
    /// Page containing the node.
    pub page_id: String,
    /// Layer containing the node.
    pub layer_id: String,
    /// Stable semantic vocabulary identifier.
    pub kind: String,
    /// Optional stencil/master identifier.
    pub master_id: Option<String>,
    /// Position and positive dimensions in document units.
    pub bounds: DiagramBounds,
    /// Optional text displayed by the node.
    pub text: String,
    /// Named labels such as role, status, or category.
    #[serde(default)]
    pub labels: BTreeMap<String, String>,
    /// Typed connection ports.
    #[serde(default)]
    pub ports: Vec<DiagramPort>,
    /// Optional reusable style identifier.
    pub style_id: Option<String>,
    /// Optional semantic container membership.
    pub container_id: Option<String>,
    /// Optional child diagram identifier for subprocess drill-down.
    pub child_diagram_id: Option<String>,
    /// Optional data-binding identifier.
    pub binding_id: Option<String>,
    /// Unknown future node fields preserved during round trips.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Axis-aligned node bounds in document units.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct DiagramBounds {
    /// Left coordinate.
    pub x: f64,
    /// Top coordinate.
    pub y: f64,
    /// Positive width.
    pub width: f64,
    /// Positive height.
    pub height: f64,
}

/// Typed connection port attached to a node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DiagramPort {
    /// Stable port identifier, unique within the workspace.
    pub id: String,
    /// Direction permitted by this port.
    pub direction: PortDirection,
    /// Relationship kinds accepted by the port; empty accepts any kind.
    #[serde(default)]
    pub accepted_edge_kinds: Vec<String>,
    /// Optional maximum number of attached edges.
    pub capacity: Option<u32>,
    /// Normalized node-local anchor coordinates in the 0..=1 range.
    pub anchor: DiagramPoint,
    /// Unknown future port fields preserved during round trips.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Direction accepted by a semantic port.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortDirection {
    /// Incoming edges only.
    Input,
    /// Outgoing edges only.
    Output,
    /// Incoming or outgoing edges.
    Bidirectional,
}

/// A finite two-dimensional point.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct DiagramPoint {
    /// Horizontal coordinate.
    pub x: f64,
    /// Vertical coordinate.
    pub y: f64,
}

/// Semantic relationship between two node ports.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DiagramEdge {
    /// Stable edge identifier.
    pub id: String,
    /// Page containing the edge.
    pub page_id: String,
    /// Source node and optional port.
    pub source: DiagramEndpoint,
    /// Target node and optional port.
    pub target: DiagramEndpoint,
    /// Stable relationship vocabulary identifier.
    pub kind: String,
    /// Whether the relationship has a direction.
    pub directed: bool,
    /// Optional edge label.
    pub label: Option<String>,
    /// Manual intermediate route points in document units.
    #[serde(default)]
    pub waypoints: Vec<DiagramPoint>,
    /// Routing preference.
    pub routing: RoutingPreference,
    /// Optional reusable style identifier.
    pub style_id: Option<String>,
    /// Unknown future edge fields preserved during round trips.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// An edge endpoint attached to a node and optionally to one of its ports.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagramEndpoint {
    /// Stable node identifier.
    pub node_id: String,
    /// Optional stable port identifier on that node.
    pub port_id: Option<String>,
}

/// Routing behavior requested for a connector.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoutingPreference {
    /// Direct straight segment.
    Direct,
    /// Orthogonal segments with right-angle turns.
    Orthogonal,
    /// Curved route.
    Curved,
    /// Let the selected layout provider choose.
    #[default]
    Automatic,
}

/// Semantic container such as a group, swimlane, package, or system boundary.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DiagramContainer {
    /// Stable container identifier.
    pub id: String,
    /// Page containing this container.
    pub page_id: String,
    /// Stable container vocabulary identifier.
    pub kind: String,
    /// Member node identifiers.
    pub members: Vec<String>,
    /// Optional parent container identifier.
    pub parent_id: Option<String>,
    /// Optional child diagram link.
    pub child_diagram_id: Option<String>,
    /// Unknown future container fields preserved during round trips.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Reusable semantic appearance tokens.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DiagramStyle {
    /// Stable style identifier.
    pub id: String,
    /// Optional fill token.
    pub fill: Option<String>,
    /// Optional stroke token.
    pub stroke: Option<String>,
    /// Optional text token.
    pub text: Option<String>,
    /// Unknown future style fields preserved during round trips.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Reusable master/stencil definition.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DiagramMaster {
    /// Stable master identifier.
    pub id: String,
    /// Semantic node kind instantiated by the master.
    pub kind: String,
    /// Default text and labels.
    pub text: String,
    /// Unknown future master fields preserved during round trips.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Named validation profile with per-rule severity overrides.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RuleProfile {
    /// Stable profile identifier.
    pub id: String,
    /// Rule identifier to severity override.
    #[serde(default)]
    pub severity_overrides: BTreeMap<String, ValidationSeverity>,
    /// Rule identifiers suppressed for this profile.
    #[serde(default)]
    pub suppressions: BTreeSet<String>,
    /// Unknown future profile fields preserved during round trips.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Severity for a validation issue or rule override.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValidationSeverity {
    /// Invalid data or relationship.
    Error,
    /// Potentially incomplete or ambiguous data.
    Warning,
    /// Informational guidance.
    Info,
}

/// Inert local data snapshot; no connection credentials are representable.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DataSourceSnapshot {
    /// Stable snapshot identifier.
    pub id: String,
    /// Adapter identifier such as `csv`, `json`, or `sqlite`.
    pub adapter: String,
    /// Optional source label, never a secret.
    pub label: String,
    /// Ordered typed field schema.
    pub fields: Vec<DataField>,
    /// Snapshot rows keyed by stable record identifier.
    pub records: Vec<DataRecord>,
    /// Source snapshot timestamp in RFC 3339 form, if known.
    pub captured_at: Option<String>,
    /// Unknown future snapshot fields preserved during round trips.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Typed snapshot field description.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataField {
    /// Stable field identifier.
    pub id: String,
    /// Human-readable field label.
    pub label: String,
    /// Declared value type.
    pub value_type: DataValueType,
}

/// Data value type declared by a snapshot schema.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataValueType {
    /// Text value.
    Text,
    /// Integer value.
    Integer,
    /// Decimal value.
    Number,
    /// Boolean value.
    Boolean,
    /// RFC 3339 date or timestamp string.
    DateTime,
    /// Explicit null value.
    Null,
}

/// One snapshot record with a stable key and typed values.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DataRecord {
    /// Stable record key.
    pub key: String,
    /// Field identifier to JSON scalar value.
    pub values: BTreeMap<String, Value>,
}

/// Stable mapping from a snapshot field to one diagram target property.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataBinding {
    /// Stable binding identifier.
    pub id: String,
    /// Source snapshot identifier.
    pub source_id: String,
    /// Stable source record key.
    pub record_key: String,
    /// Stable source field identifier.
    pub field_id: String,
    /// Stable target node identifier.
    pub target_node_id: String,
    /// Property identifier the binding updates.
    pub target_property: String,
}

/// Stable issue emitted by generic semantic validation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidationIssue {
    /// Stable issue code.
    pub code: &'static str,
    /// Severity.
    pub severity: ValidationSeverity,
    /// Primary semantic record identifier, when available.
    pub record_id: Option<String>,
}

/// Schema or resource failure while decoding a semantic workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiagramError {
    /// Serialized bytes exceed the configured payload limit.
    PayloadTooLarge { actual: usize, maximum: usize },
    /// JSON could not be parsed.
    InvalidJson(String),
    /// Schema version is unsupported by this implementation.
    UnsupportedVersion(u32),
    /// Validation found one or more errors.
    InvalidWorkspace(Vec<ValidationIssue>),
}

impl std::fmt::Display for DiagramError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PayloadTooLarge { actual, maximum } => {
                write!(
                    formatter,
                    "diagram payload is {actual} bytes; limit is {maximum}"
                )
            }
            Self::InvalidJson(message) => write!(formatter, "invalid diagram JSON: {message}"),
            Self::UnsupportedVersion(version) => {
                write!(formatter, "unsupported diagram schema version {version}")
            }
            Self::InvalidWorkspace(issues) => {
                write!(
                    formatter,
                    "diagram workspace has {} validation errors",
                    issues.len()
                )
            }
        }
    }
}

impl std::error::Error for DiagramError {}

/// Decodes a bounded payload, checks its schema version and validates references.
pub fn decode_workspace(bytes: &[u8]) -> Result<DiagramWorkspace, DiagramError> {
    if bytes.len() > MAX_PAYLOAD_BYTES {
        return Err(DiagramError::PayloadTooLarge {
            actual: bytes.len(),
            maximum: MAX_PAYLOAD_BYTES,
        });
    }
    let workspace: DiagramWorkspace = serde_json::from_slice(bytes)
        .map_err(|error| DiagramError::InvalidJson(error.to_string()))?;
    if workspace.schema_version != SCHEMA_VERSION {
        return Err(DiagramError::UnsupportedVersion(workspace.schema_version));
    }
    let issues = validate_workspace(&workspace);
    if issues
        .iter()
        .any(|issue| issue.severity == ValidationSeverity::Error)
    {
        return Err(DiagramError::InvalidWorkspace(issues));
    }
    Ok(workspace)
}

/// Encodes a validated workspace to bounded JSON bytes.
pub fn encode_workspace(workspace: &DiagramWorkspace) -> Result<Vec<u8>, DiagramError> {
    if workspace.schema_version != SCHEMA_VERSION {
        return Err(DiagramError::UnsupportedVersion(workspace.schema_version));
    }
    let issues = validate_workspace(workspace);
    if issues
        .iter()
        .any(|issue| issue.severity == ValidationSeverity::Error)
    {
        return Err(DiagramError::InvalidWorkspace(issues));
    }
    let bytes = serde_json::to_vec(workspace)
        .map_err(|error| DiagramError::InvalidJson(error.to_string()))?;
    if bytes.len() > MAX_PAYLOAD_BYTES {
        return Err(DiagramError::PayloadTooLarge {
            actual: bytes.len(),
            maximum: MAX_PAYLOAD_BYTES,
        });
    }
    Ok(bytes)
}

/// Validates workspace resource limits, identity, geometry and references.
#[must_use]
pub fn validate_workspace(workspace: &DiagramWorkspace) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    if workspace.diagrams.len() > MAX_DIAGRAMS {
        issues.push(issue("limit.diagrams", None));
    }
    if !workspace
        .diagrams
        .iter()
        .any(|diagram| diagram.id == workspace.active_diagram_id)
    {
        issues.push(issue(
            "reference.active-diagram",
            Some(workspace.active_diagram_id.clone()),
        ));
    }

    let mut diagram_ids = BTreeSet::new();
    let mut total_records = 0usize;
    for diagram in &workspace.diagrams {
        if !valid_id(&diagram.id) || !diagram_ids.insert(diagram.id.as_str()) {
            issues.push(issue("identity.diagram", Some(diagram.id.clone())));
        }
        if diagram.pages.len() > MAX_PAGES {
            issues.push(issue("limit.pages", Some(diagram.id.clone())));
        }
        if diagram.layers.len() > MAX_LAYERS {
            issues.push(issue("limit.layers", Some(diagram.id.clone())));
        }
        if diagram.nodes.len() > MAX_NODES {
            issues.push(issue("limit.nodes", Some(diagram.id.clone())));
        }
        if diagram.edges.len() > MAX_EDGES {
            issues.push(issue("limit.edges", Some(diagram.id.clone())));
        }

        total_records = total_records
            .saturating_add(diagram.nodes.len())
            .saturating_add(diagram.edges.len())
            .saturating_add(
                diagram
                    .nodes
                    .iter()
                    .map(|node| node.ports.len())
                    .sum::<usize>(),
            );
        let mut ids = BTreeSet::new();
        let page_ids: BTreeSet<&str> = diagram.pages.iter().map(|page| page.id.as_str()).collect();
        let layer_by_id: BTreeMap<&str, &str> = diagram
            .layers
            .iter()
            .map(|layer| (layer.id.as_str(), layer.page_id.as_str()))
            .collect();
        let node_by_id: BTreeMap<&str, &DiagramNode> = diagram
            .nodes
            .iter()
            .map(|node| (node.id.as_str(), node))
            .collect();

        for page in &diagram.pages {
            if !register_id(&mut ids, &page.id) {
                issues.push(issue("identity.duplicate", Some(page.id.clone())));
            }
            if !page.width.is_finite()
                || !page.height.is_finite()
                || page.width <= 0.0
                || page.height <= 0.0
            {
                issues.push(issue("geometry.page-bounds", Some(page.id.clone())));
            }
        }
        for layer in &diagram.layers {
            if !register_id(&mut ids, &layer.id) {
                issues.push(issue("identity.duplicate", Some(layer.id.clone())));
            }
            if !page_ids.contains(layer.page_id.as_str()) {
                issues.push(issue("reference.layer-page", Some(layer.id.clone())));
            }
        }
        for node in &diagram.nodes {
            if !register_id(&mut ids, &node.id) {
                issues.push(issue("identity.duplicate", Some(node.id.clone())));
            }
            if !page_ids.contains(node.page_id.as_str()) {
                issues.push(issue("reference.node-page", Some(node.id.clone())));
            }
            if layer_by_id.get(node.layer_id.as_str()) != Some(&node.page_id.as_str()) {
                issues.push(issue("reference.node-layer", Some(node.id.clone())));
            }
            if !valid_bounds(node.bounds) {
                issues.push(issue("geometry.node-bounds", Some(node.id.clone())));
            }
            for port in &node.ports {
                if !register_id(&mut ids, &port.id) {
                    issues.push(issue("identity.duplicate", Some(port.id.clone())));
                }
                if !valid_point(port.anchor)
                    || !(0.0..=1.0).contains(&port.anchor.x)
                    || !(0.0..=1.0).contains(&port.anchor.y)
                {
                    issues.push(issue("geometry.port-anchor", Some(port.id.clone())));
                }
            }
        }
        for edge in &diagram.edges {
            if !register_id(&mut ids, &edge.id) {
                issues.push(issue("identity.duplicate", Some(edge.id.clone())));
            }
            if !page_ids.contains(edge.page_id.as_str()) {
                issues.push(issue("reference.edge-page", Some(edge.id.clone())));
            }
            if edge.source.node_id == edge.target.node_id {
                issues.push(issue("edge.self-reference", Some(edge.id.clone())));
            }
            for endpoint in [&edge.source, &edge.target] {
                let Some(node) = node_by_id.get(endpoint.node_id.as_str()) else {
                    issues.push(issue("reference.edge-node", Some(edge.id.clone())));
                    continue;
                };
                if let Some(port_id) = &endpoint.port_id
                    && !node.ports.iter().any(|port| port.id == *port_id)
                {
                    issues.push(issue("reference.edge-port", Some(edge.id.clone())));
                }
            }
            if edge.waypoints.iter().any(|point| !valid_point(*point)) {
                issues.push(issue("geometry.edge-waypoint", Some(edge.id.clone())));
            }
        }
        for container in &diagram.containers {
            if !register_id(&mut ids, &container.id) {
                issues.push(issue("identity.duplicate", Some(container.id.clone())));
            }
            if !page_ids.contains(container.page_id.as_str()) {
                issues.push(issue(
                    "reference.container-page",
                    Some(container.id.clone()),
                ));
            }
            if container
                .members
                .iter()
                .any(|id| !node_by_id.contains_key(id.as_str()))
            {
                issues.push(issue(
                    "reference.container-member",
                    Some(container.id.clone()),
                ));
            }
        }
        for style in &diagram.styles {
            if !register_id(&mut ids, &style.id) {
                issues.push(issue("identity.duplicate", Some(style.id.clone())));
            }
        }
        for master in &diagram.masters {
            if !register_id(&mut ids, &master.id) {
                issues.push(issue("identity.duplicate", Some(master.id.clone())));
            }
        }
        for source in &diagram.data_sources {
            if !register_id(&mut ids, &source.id) {
                issues.push(issue("identity.duplicate", Some(source.id.clone())));
            }
        }
        for binding in &diagram.bindings {
            if !register_id(&mut ids, &binding.id) {
                issues.push(issue("identity.duplicate", Some(binding.id.clone())));
            }
            if !node_by_id.contains_key(binding.target_node_id.as_str()) {
                issues.push(issue("reference.binding-node", Some(binding.id.clone())));
            }
            if !diagram
                .data_sources
                .iter()
                .any(|source| source.id == binding.source_id)
            {
                issues.push(issue("reference.binding-source", Some(binding.id.clone())));
            }
        }
    }
    if total_records > MAX_RECORDS {
        issues.push(issue("limit.records", None));
    }
    issues
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_ID_BYTES
        && id.chars().all(|character| !character.is_control())
}

fn register_id(ids: &mut BTreeSet<String>, id: &str) -> bool {
    valid_id(id) && ids.insert(id.to_owned())
}

fn valid_bounds(bounds: DiagramBounds) -> bool {
    bounds.x.is_finite()
        && bounds.y.is_finite()
        && bounds.width.is_finite()
        && bounds.height.is_finite()
        && bounds.width > 0.0
        && bounds.height > 0.0
}

fn valid_point(point: DiagramPoint) -> bool {
    point.x.is_finite() && point.y.is_finite()
}

fn issue(code: &'static str, record_id: Option<String>) -> ValidationIssue {
    ValidationIssue {
        code,
        severity: ValidationSeverity::Error,
        record_id,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_diagram(id: &str) -> DiagramDocument {
        DiagramDocument {
            id: id.to_owned(),
            title: "Test diagram".to_owned(),
            kind: "flowchart".to_owned(),
            unit: DiagramUnit::Pixel,
            pages: vec![DiagramPage {
                id: "page-1".to_owned(),
                title: "Page 1".to_owned(),
                width: 800.0,
                height: 600.0,
                background: None,
                extra: BTreeMap::new(),
            }],
            layers: vec![DiagramLayer {
                id: "layer-1".to_owned(),
                page_id: "page-1".to_owned(),
                name: "Content".to_owned(),
                visible: true,
                locked: false,
                extra: BTreeMap::new(),
            }],
            nodes: Vec::new(),
            edges: Vec::new(),
            containers: Vec::new(),
            styles: Vec::new(),
            masters: Vec::new(),
            rule_profile: None,
            data_sources: Vec::new(),
            bindings: Vec::new(),
            metadata: BTreeMap::new(),
            extra: BTreeMap::new(),
        }
    }

    fn workspace(diagram: DiagramDocument) -> DiagramWorkspace {
        DiagramWorkspace {
            schema_version: SCHEMA_VERSION,
            active_diagram_id: diagram.id.clone(),
            diagrams: vec![diagram],
            extra: BTreeMap::new(),
        }
    }

    #[test]
    fn workspace_round_trip_retains_unknown_fields() {
        let mut value =
            serde_json::to_value(workspace(empty_diagram("diagram-1"))).unwrap_or(Value::Null);
        if let Some(root) = value.as_object_mut() {
            root.insert("future_workspace_flag".to_owned(), Value::Bool(true));
            if let Some(diagram) = root
                .get_mut("diagrams")
                .and_then(Value::as_array_mut)
                .and_then(|diagrams| diagrams.first_mut())
                .and_then(Value::as_object_mut)
            {
                diagram.insert(
                    "future_semantic_field".to_owned(),
                    serde_json::json!({"kept": 3}),
                );
            }
        }

        let bytes = serde_json::to_vec(&value).unwrap_or_default();
        let decoded = decode_workspace(&bytes);
        assert!(decoded.is_ok());
        if let Ok(decoded) = decoded {
            let encoded = encode_workspace(&decoded).unwrap_or_default();
            let result: Value = serde_json::from_slice(&encoded).unwrap_or(Value::Null);
            assert_eq!(result["future_workspace_flag"], Value::Bool(true));
            assert_eq!(result["diagrams"][0]["future_semantic_field"]["kept"], 3);
        }
    }

    #[test]
    fn decode_rejects_future_versions_and_payloads_over_budget() {
        let mut future = workspace(empty_diagram("diagram-1"));
        future.schema_version = SCHEMA_VERSION + 1;
        let bytes = serde_json::to_vec(&future).unwrap_or_default();
        assert_eq!(
            decode_workspace(&bytes),
            Err(DiagramError::UnsupportedVersion(2))
        );

        let oversized = vec![b' '; MAX_PAYLOAD_BYTES + 1];
        assert!(matches!(
            decode_workspace(&oversized),
            Err(DiagramError::PayloadTooLarge { .. })
        ));
    }

    #[test]
    fn generic_validation_rejects_bad_geometry_and_dangling_edge_ports() {
        let mut diagram = empty_diagram("diagram-1");
        diagram.nodes.push(DiagramNode {
            id: "node-1".to_owned(),
            page_id: "page-1".to_owned(),
            layer_id: "layer-1".to_owned(),
            kind: "process".to_owned(),
            master_id: None,
            bounds: DiagramBounds {
                x: f64::NAN,
                y: 0.0,
                width: 100.0,
                height: 50.0,
            },
            text: "A".to_owned(),
            labels: BTreeMap::new(),
            ports: Vec::new(),
            style_id: None,
            container_id: None,
            child_diagram_id: None,
            binding_id: None,
            extra: BTreeMap::new(),
        });
        diagram.edges.push(DiagramEdge {
            id: "edge-1".to_owned(),
            page_id: "page-1".to_owned(),
            source: DiagramEndpoint {
                node_id: "node-1".to_owned(),
                port_id: Some("missing-port".to_owned()),
            },
            target: DiagramEndpoint {
                node_id: "node-2".to_owned(),
                port_id: None,
            },
            kind: "sequence".to_owned(),
            directed: true,
            label: None,
            waypoints: Vec::new(),
            routing: RoutingPreference::Automatic,
            style_id: None,
            extra: BTreeMap::new(),
        });
        let issues = validate_workspace(&workspace(diagram));
        let codes: BTreeSet<&str> = issues.iter().map(|issue| issue.code).collect();
        assert!(codes.contains("geometry.node-bounds"));
        assert!(codes.contains("reference.edge-port"));
        assert!(codes.contains("reference.edge-node"));
    }
}
