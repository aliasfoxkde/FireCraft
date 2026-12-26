//! Bidirectional Mermaid markup codec for Diagram Studio.
//!
//! Supports importing and exporting:
//! - `flowchart` / `graph` (`TD`, `TB`, `LR`, `RL`, `BT`)
//! - `sequenceDiagram`
//! - `stateDiagram` / `stateDiagram-v2`
//! - `classDiagram`
//! - `erDiagram`

use super::{
    DiagramEdge, DiagramKind, DiagramModel, DiagramNode, DiagramNodeKind, apply_layered_layout,
    edge, node,
};
use eframe::egui::Vec2;
use std::collections::HashMap;

pub const SAMPLE_FLOWCHART: &str = "\
flowchart TD
    A([Start]) --> B[Draft Concept]
    B --> C{Review Passed?}
    C -->|Yes| D[[Export Assets]]
    C -->|No| B
    D --> E[(Asset Library)]
    E --> F((Done))
";

pub const SAMPLE_SEQUENCE: &str = "\
sequenceDiagram
    participant User
    participant App as FireCraft App
    participant Store as Asset Store
    User->>App: Open Diagram Studio
    App->>Store: Load Template
    Store-->>App: Semantic Nodes
    App-->>User: Render Editable Diagram
";

pub const SAMPLE_STATE: &str = "\
stateDiagram-v2
    [*] --> Idle
    Idle --> Editing : select tool
    Editing --> Validating : run validate
    Validating --> Exporting : no errors
    Validating --> Editing : fix issues
    Exporting --> [*]
";

pub const SAMPLE_ER: &str = "\
erDiagram
    DOCUMENT ||--o{ PAGE : contains
    PAGE ||--o{ LAYER : stacks
    LAYER ||--o{ OBJECT : owns
    OBJECT }|--|| STYLE : uses
";

pub const SAMPLE_CLASS: &str = "\
classDiagram
    class Document
    class Page
    class Layer
    class Object
    Document --> Page : pages
    Page --> Layer : layers
    Layer --> Object : objects
";

/// Generates clean Mermaid markup from a semantic `DiagramModel`.
pub fn export_mermaid(model: &DiagramModel) -> String {
    let mut out = String::new();
    match model.kind {
        DiagramKind::UmlSequence => {
            out.push_str("sequenceDiagram\n");
            let mut id_to_alias: HashMap<u64, String> = HashMap::new();
            for n in &model.nodes {
                let alias = format!("P{}", n.id);
                let label = sanitize_label(&n.label);
                out.push_str(&format!("    participant {alias} as {label}\n"));
                id_to_alias.insert(n.id, alias);
            }
            for e in &model.edges {
                if let (Some(from), Some(to)) = (id_to_alias.get(&e.from), id_to_alias.get(&e.to)) {
                    let lbl = if e.label.trim().is_empty() {
                        "message".to_string()
                    } else {
                        sanitize_label(&e.label)
                    };
                    out.push_str(&format!("    {from}->>{to}: {lbl}\n"));
                }
            }
        }
        DiagramKind::StateMachine => {
            out.push_str("stateDiagram-v2\n");
            let mut id_to_name: HashMap<u64, String> = HashMap::new();
            for n in &model.nodes {
                let name = match n.kind {
                    DiagramNodeKind::Start | DiagramNodeKind::End => "[*]".to_string(),
                    _ => format!("S{}_{}", n.id, sanitize_ident(&n.label)),
                };
                if name != "[*]" {
                    out.push_str(&format!(
                        "    state \"{}\" as {name}\n",
                        sanitize_label(&n.label)
                    ));
                }
                id_to_name.insert(n.id, name);
            }
            for e in &model.edges {
                if let (Some(from), Some(to)) = (id_to_name.get(&e.from), id_to_name.get(&e.to)) {
                    if e.label.trim().is_empty() {
                        out.push_str(&format!("    {from} --> {to}\n"));
                    } else {
                        out.push_str(&format!(
                            "    {from} --> {to} : {}\n",
                            sanitize_label(&e.label)
                        ));
                    }
                }
            }
        }
        DiagramKind::EntityRelationship => {
            out.push_str("erDiagram\n");
            let mut id_to_name: HashMap<u64, String> = HashMap::new();
            for n in &model.nodes {
                let ident = sanitize_ident(&n.label).to_ascii_uppercase();
                let key = if ident.is_empty() {
                    format!("ENTITY_{}", n.id)
                } else {
                    ident
                };
                id_to_name.insert(n.id, key);
            }
            for e in &model.edges {
                if let (Some(from), Some(to)) = (id_to_name.get(&e.from), id_to_name.get(&e.to)) {
                    let lbl = if e.label.trim().is_empty() {
                        "relates"
                    } else {
                        e.label.trim()
                    };
                    out.push_str(&format!(
                        "    {from} ||--o{{ {to} : {}\n",
                        sanitize_label(lbl)
                    ));
                }
            }
            if model.edges.is_empty() {
                for key in id_to_name.values() {
                    out.push_str(&format!("    {key}\n"));
                }
            }
        }
        DiagramKind::UmlClass => {
            out.push_str("classDiagram\n");
            let mut id_to_name: HashMap<u64, String> = HashMap::new();
            for n in &model.nodes {
                let ident = sanitize_ident(&n.label);
                let key = if ident.is_empty() {
                    format!("Class{}", n.id)
                } else {
                    ident
                };
                out.push_str(&format!("    class {key}\n"));
                id_to_name.insert(n.id, key);
            }
            for e in &model.edges {
                if let (Some(from), Some(to)) = (id_to_name.get(&e.from), id_to_name.get(&e.to)) {
                    if e.label.trim().is_empty() {
                        out.push_str(&format!("    {from} --> {to}\n"));
                    } else {
                        out.push_str(&format!(
                            "    {from} --> {to} : {}\n",
                            sanitize_label(&e.label)
                        ));
                    }
                }
            }
        }
        _ => {
            out.push_str("flowchart TD\n");
            for n in &model.nodes {
                let nid = format!("N{}", n.id);
                let lbl = sanitize_label(&n.label);
                let def = match n.kind {
                    DiagramNodeKind::Start => format!("{nid}([{lbl}])"),
                    DiagramNodeKind::End => format!("{nid}(({lbl}))"),
                    DiagramNodeKind::Decision => format!("{nid}{{{lbl}}}"),
                    DiagramNodeKind::DataStore => format!("{nid}[({lbl})]"),
                    DiagramNodeKind::Subprocess => format!("{nid}[[{lbl}]]"),
                    _ => format!("{nid}[{lbl}]"),
                };
                out.push_str(&format!("    {def}\n"));
            }
            for e in &model.edges {
                if e.label.trim().is_empty() {
                    out.push_str(&format!("    N{} --> N{}\n", e.from, e.to));
                } else {
                    out.push_str(&format!(
                        "    N{} -->|{}| N{}\n",
                        e.from,
                        sanitize_label(&e.label),
                        e.to
                    ));
                }
            }
        }
    }
    out
}

/// Parses Mermaid markup into an editable semantic `DiagramModel`.
pub fn parse_mermaid(input: &str) -> Result<DiagramModel, String> {
    let lines: Vec<&str> = input
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && !l.starts_with("%%"))
        .collect();
    if lines.is_empty() {
        return Err("Mermaid input is empty.".to_string());
    }
    let header = lines[0].to_ascii_lowercase();
    let body = &lines[1..];

    let mut model = if header.starts_with("sequencediagram") {
        parse_sequence(body)?
    } else if header.starts_with("statediagram") {
        parse_state(body)?
    } else if header.starts_with("erdiagram") {
        parse_er(body)?
    } else if header.starts_with("classdiagram") {
        parse_class(body)?
    } else if header.starts_with("flowchart") || header.starts_with("graph") {
        parse_flowchart(body)?
    } else {
        // Default gracefully to flowchart parsing if the user omitted a header.
        parse_flowchart(&lines)?
    };

    if model.nodes.is_empty() {
        return Err("No nodes found in Mermaid markup.".to_string());
    }

    // Apply clean layered layout when graph is acyclic, otherwise fallback to a neat grid.
    if !apply_layered_layout(&mut model) {
        layout_fallback_grid(&mut model.nodes);
    }
    Ok(model)
}

struct GraphBuilder {
    nodes: Vec<DiagramNode>,
    edges: Vec<DiagramEdge>,
    id_map: HashMap<String, u64>,
    next_node_id: u64,
    next_edge_id: u64,
}

impl GraphBuilder {
    fn new() -> Self {
        Self {
            nodes: Vec::new(),
            edges: Vec::new(),
            id_map: HashMap::new(),
            next_node_id: 1,
            next_edge_id: 1,
        }
    }

    fn ensure_node(&mut self, key: &str, kind: DiagramNodeKind, label: Option<&str>) -> u64 {
        let trimmed = key.trim();
        if let Some(&existing) = self.id_map.get(trimmed) {
            if let Some(lbl) = label
                && !lbl.trim().is_empty()
                && let Some(n) = self.nodes.iter_mut().find(|n| n.id == existing)
            {
                n.label = lbl.trim().to_string();
                if kind != DiagramNodeKind::Process {
                    n.kind = kind;
                }
            }
            return existing;
        }
        let id = self.next_node_id;
        self.next_node_id += 1;
        let display = label
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(trimmed);
        let (w, h) = match kind {
            DiagramNodeKind::Decision => (168.0, 82.0),
            DiagramNodeKind::Start | DiagramNodeKind::End => (136.0, 52.0),
            _ => (176.0, 62.0),
        };
        self.nodes.push(node(id, kind, display, 80.0, 80.0, w, h));
        self.id_map.insert(trimmed.to_string(), id);
        id
    }

    fn add_edge(&mut self, from: u64, to: u64, label: &str) {
        let id = self.next_edge_id;
        self.next_edge_id += 1;
        self.edges.push(edge(id, from, to, label.trim()));
    }
}

fn parse_flowchart(lines: &[&str]) -> Result<DiagramModel, String> {
    let mut b = GraphBuilder::new();
    for &line in lines {
        if line.starts_with("subgraph ")
            || line == "end"
            || line.starts_with("style ")
            || line.starts_with("classDef ")
            || line.starts_with("class ")
            || line.starts_with("linkStyle ")
        {
            continue;
        }
        if let Some((lhs, edge_lbl, rhs)) = split_flowchart_edge(line) {
            let (lid, lkind, llbl) = parse_node_token(lhs);
            let (rid, rkind, rlbl) = parse_node_token(rhs);
            if lid.is_empty() || rid.is_empty() {
                continue;
            }
            let from = b.ensure_node(lid, lkind, llbl);
            let to = b.ensure_node(rid, rkind, rlbl);
            b.add_edge(from, to, edge_lbl);
        } else {
            let (nid, kind, lbl) = parse_node_token(line);
            if !nid.is_empty() {
                b.ensure_node(nid, kind, lbl);
            }
        }
    }
    Ok(DiagramModel {
        id: "mermaid-flowchart".to_string(),
        title: "Mermaid Flowchart".to_string(),
        kind: DiagramKind::Flowchart,
        nodes: b.nodes,
        edges: b.edges,
    })
}

fn parse_sequence(lines: &[&str]) -> Result<DiagramModel, String> {
    let mut b = GraphBuilder::new();
    for &line in lines {
        let lower = line.to_ascii_lowercase();
        if let Some(rest) = lower
            .strip_prefix("participant ")
            .or_else(|| lower.strip_prefix("actor "))
        {
            let offset = line.len() - rest.len();
            let raw = line[offset..].trim();
            if let Some((id_part, label_part)) = raw.split_once(" as ") {
                b.ensure_node(
                    id_part.trim(),
                    DiagramNodeKind::Person,
                    Some(label_part.trim()),
                );
            } else {
                b.ensure_node(raw, DiagramNodeKind::Person, Some(raw));
            }
            continue;
        }
        for op in ["-->>", "->>", "-->", "->", "->+", "-->-"] {
            if let Some((left, right)) = line.split_once(op) {
                let (target, msg) = right.split_once(':').unwrap_or((right, ""));
                let from = b.ensure_node(left.trim(), DiagramNodeKind::Person, None);
                let to = b.ensure_node(target.trim(), DiagramNodeKind::Person, None);
                b.add_edge(from, to, msg.trim());
                break;
            }
        }
    }
    Ok(DiagramModel {
        id: "mermaid-sequence".to_string(),
        title: "Mermaid Sequence Diagram".to_string(),
        kind: DiagramKind::UmlSequence,
        nodes: b.nodes,
        edges: b.edges,
    })
}

fn parse_state(lines: &[&str]) -> Result<DiagramModel, String> {
    let mut b = GraphBuilder::new();
    for &line in lines {
        if let Some(rest) = line.strip_prefix("state ")
            && let Some((label_raw, id_part)) = rest.split_once(" as ")
        {
            let lbl = label_raw.trim().trim_matches('"');
            b.ensure_node(id_part.trim(), DiagramNodeKind::Process, Some(lbl));
            continue;
        }
        if let Some((left, right)) = line.split_once("-->") {
            let (target, lbl) = right.split_once(':').unwrap_or((right, ""));
            let lkey = left.trim();
            let rkey = target.trim();
            let (l_id, l_kind, l_lbl) = if lkey == "[*]" {
                ("START", DiagramNodeKind::Start, Some("Start"))
            } else {
                (lkey, DiagramNodeKind::Process, None)
            };
            let (r_id, r_kind, r_lbl) = if rkey == "[*]" {
                ("END", DiagramNodeKind::End, Some("End"))
            } else {
                (rkey, DiagramNodeKind::Process, None)
            };
            let from = b.ensure_node(l_id, l_kind, l_lbl);
            let to = b.ensure_node(r_id, r_kind, r_lbl);
            b.add_edge(from, to, lbl.trim());
        }
    }
    Ok(DiagramModel {
        id: "mermaid-state".to_string(),
        title: "Mermaid State Diagram".to_string(),
        kind: DiagramKind::StateMachine,
        nodes: b.nodes,
        edges: b.edges,
    })
}

fn parse_er(lines: &[&str]) -> Result<DiagramModel, String> {
    let mut b = GraphBuilder::new();
    for &line in lines {
        let mut matched = false;
        for op in [
            "||--o{", "||--|{", "}|--||", "}o--||", "||--||", "}o--o{", "}|--|{", "--",
        ] {
            if let Some((left, right)) = line.split_once(op) {
                let (target, lbl) = right.split_once(':').unwrap_or((right, ""));
                let l = left.trim();
                let r = target.trim();
                if !l.is_empty() && !r.is_empty() {
                    let from = b.ensure_node(l, DiagramNodeKind::Entity, Some(l));
                    let to = b.ensure_node(r, DiagramNodeKind::Entity, Some(r));
                    b.add_edge(from, to, lbl.trim());
                    matched = true;
                }
                break;
            }
        }
        if !matched && !line.contains('{') && !line.contains('}') {
            let tok = line.trim();
            if !tok.is_empty() {
                b.ensure_node(tok, DiagramNodeKind::Entity, Some(tok));
            }
        }
    }
    Ok(DiagramModel {
        id: "mermaid-er".to_string(),
        title: "Mermaid ER Diagram".to_string(),
        kind: DiagramKind::EntityRelationship,
        nodes: b.nodes,
        edges: b.edges,
    })
}

fn parse_class(lines: &[&str]) -> Result<DiagramModel, String> {
    let mut b = GraphBuilder::new();
    for &line in lines {
        if let Some(rest) = line.strip_prefix("class ") {
            let name = rest.split_whitespace().next().unwrap_or("").trim();
            if !name.is_empty() {
                b.ensure_node(name, DiagramNodeKind::Class, Some(name));
            }
            continue;
        }
        for op in ["<|--", "--|>", "*--", "o--", "-->", "..>", "--"] {
            if let Some((left, right)) = line.split_once(op) {
                let (target, lbl) = right.split_once(':').unwrap_or((right, ""));
                let l = left.trim();
                let r = target.trim();
                if !l.is_empty() && !r.is_empty() {
                    let from = b.ensure_node(l, DiagramNodeKind::Class, Some(l));
                    let to = b.ensure_node(r, DiagramNodeKind::Class, Some(r));
                    b.add_edge(from, to, lbl.trim());
                }
                break;
            }
        }
    }
    Ok(DiagramModel {
        id: "mermaid-class".to_string(),
        title: "Mermaid Class Diagram".to_string(),
        kind: DiagramKind::UmlClass,
        nodes: b.nodes,
        edges: b.edges,
    })
}

fn split_flowchart_edge(line: &str) -> Option<(&str, &str, &str)> {
    for op in ["-.->", "==>", "-->", "---"] {
        if let Some((lhs, rest)) = line.split_once(op) {
            let rest = rest.trim();
            if let Some(after_bar) = rest.strip_prefix('|')
                && let Some((lbl, rhs)) = after_bar.split_once('|')
            {
                return Some((lhs.trim(), lbl.trim(), rhs.trim()));
            }
            return Some((lhs.trim(), "", rest));
        }
    }
    None
}

fn parse_node_token(raw: &str) -> (&str, DiagramNodeKind, Option<&str>) {
    let s = raw.trim().trim_end_matches(';');
    if let Some((id, rest)) = s.split_once("([")
        && let Some(lbl) = rest.strip_suffix("])")
    {
        return (id.trim(), DiagramNodeKind::Start, Some(lbl.trim()));
    }
    if let Some((id, rest)) = s.split_once("((")
        && let Some(lbl) = rest.strip_suffix("))")
    {
        return (id.trim(), DiagramNodeKind::End, Some(lbl.trim()));
    }
    if let Some((id, rest)) = s.split_once("[(")
        && let Some(lbl) = rest.strip_suffix(")]")
    {
        return (id.trim(), DiagramNodeKind::DataStore, Some(lbl.trim()));
    }
    if let Some((id, rest)) = s.split_once("[[")
        && let Some(lbl) = rest.strip_suffix("]]")
    {
        return (id.trim(), DiagramNodeKind::Subprocess, Some(lbl.trim()));
    }
    if let Some((id, rest)) = s.split_once('{')
        && let Some(lbl) = rest.strip_suffix('}')
    {
        return (id.trim(), DiagramNodeKind::Decision, Some(lbl.trim()));
    }
    if let Some((id, rest)) = s.split_once('[')
        && let Some(lbl) = rest.strip_suffix(']')
    {
        return (id.trim(), DiagramNodeKind::Process, Some(lbl.trim()));
    }
    if let Some((id, rest)) = s.split_once('(')
        && let Some(lbl) = rest.strip_suffix(')')
    {
        return (id.trim(), DiagramNodeKind::Start, Some(lbl.trim()));
    }
    (s, DiagramNodeKind::Process, None)
}

fn layout_fallback_grid(nodes: &mut [DiagramNode]) {
    let cols = ((nodes.len() as f32).sqrt().ceil() as usize).max(1);
    let cell_w = 220.0;
    let cell_h = 115.0;
    for (i, n) in nodes.iter_mut().enumerate() {
        let col = i % cols;
        let row = i / cols;
        n.position = Vec2::new(60.0 + col as f32 * cell_w, 55.0 + row as f32 * cell_h);
    }
}

fn sanitize_label(s: &str) -> String {
    s.replace(['\n', '\r', '|', '{', '}', '[', ']'], " ")
        .trim()
        .to_string()
}

fn sanitize_ident(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect::<String>()
        .trim_matches('_')
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::diagram_studio::starter_template;

    #[test]
    fn parse_and_export_mermaid_flowchart_round_trip() {
        let model = parse_mermaid(SAMPLE_FLOWCHART).expect("flowchart parses");
        assert!(model.nodes.len() >= 6);
        assert!(model.edges.len() >= 6);
        assert!(
            model
                .nodes
                .iter()
                .any(|n| n.kind == DiagramNodeKind::Decision)
        );
        assert!(
            model
                .nodes
                .iter()
                .any(|n| n.kind == DiagramNodeKind::DataStore)
        );
        assert!(
            model
                .nodes
                .iter()
                .any(|n| n.kind == DiagramNodeKind::Subprocess)
        );

        let exported = export_mermaid(&model);
        assert!(exported.starts_with("flowchart TD\n"));
        assert!(exported.contains("-->|Yes|"));
        let reparsed = parse_mermaid(&exported).expect("re-import succeeds");
        assert_eq!(reparsed.nodes.len(), model.nodes.len());
    }

    #[test]
    fn parse_sequence_state_er_and_class_mermaid() {
        let seq = parse_mermaid(SAMPLE_SEQUENCE).expect("sequence parses");
        assert_eq!(seq.kind, DiagramKind::UmlSequence);
        assert_eq!(seq.nodes.len(), 3);
        assert_eq!(seq.edges.len(), 4);
        assert!(export_mermaid(&seq).starts_with("sequenceDiagram\n"));

        let st = parse_mermaid(SAMPLE_STATE).expect("state parses");
        assert_eq!(st.kind, DiagramKind::StateMachine);
        assert!(st.nodes.iter().any(|n| n.kind == DiagramNodeKind::Start));
        assert!(st.nodes.iter().any(|n| n.kind == DiagramNodeKind::End));
        assert!(export_mermaid(&st).starts_with("stateDiagram-v2\n"));

        let er = parse_mermaid(SAMPLE_ER).expect("er parses");
        assert_eq!(er.kind, DiagramKind::EntityRelationship);
        assert_eq!(er.nodes.len(), 5);
        assert!(export_mermaid(&er).starts_with("erDiagram\n"));

        let cls = parse_mermaid(SAMPLE_CLASS).expect("class parses");
        assert_eq!(cls.kind, DiagramKind::UmlClass);
        assert_eq!(cls.nodes.len(), 4);
        assert!(export_mermaid(&cls).starts_with("classDiagram\n"));
    }

    #[test]
    fn export_starter_template_produces_valid_mermaid() {
        let model = starter_template(DiagramKind::Flowchart);
        let code = export_mermaid(&model);
        assert!(code.starts_with("flowchart TD\n"));
        let reparsed = parse_mermaid(&code).expect("starter export re-parses cleanly");
        assert_eq!(reparsed.nodes.len(), model.nodes.len());
    }
}
