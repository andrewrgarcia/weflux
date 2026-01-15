use crate::layout::PositionedNode;
use crate::ast::{NodeKind, Edge};
use std::collections::HashMap;
use svg::node::element::*;
use svg::Document;

pub fn render(
    nodes: &[PositionedNode],
    pos: &HashMap<String, (f32, f32)>,
    edges: &[Edge],
) -> Document {
    let (min_x, min_y, width, height) = compute_bounds(nodes);

    let doc = Document::new()
        .set("viewBox", (min_x, min_y, width, height))
        .set("width", width)
        .set("height", height);

    let doc = add_background(doc, min_x, min_y, width, height);
    let doc = add_arrow_marker(doc);
    let doc = add_edges(doc, pos, edges, nodes);
    let doc = add_nodes(doc, nodes);

    doc
}


fn compute_bounds(nodes: &[PositionedNode]) -> (f32, f32, f32, f32) {
    let margin = 40.0;

    let min_x = nodes.iter().map(|n| n.x).fold(f32::INFINITY, f32::min) - 100.0;
    let max_x = nodes.iter().map(|n| n.x).fold(f32::NEG_INFINITY, f32::max) + 100.0;

    let min_y = nodes.iter().map(|n| n.y).fold(f32::INFINITY, f32::min) - 60.0;
    let max_y = nodes.iter().map(|n| n.y).fold(f32::NEG_INFINITY, f32::max) + 60.0;

    let width = max_x - min_x + margin;
    let height = max_y - min_y + margin;

    (min_x, min_y, width, height)
}

fn add_background(
    doc: Document,
    min_x: f32,
    min_y: f32,
    width: f32,
    height: f32,
) -> Document {
    doc.add(
        Rectangle::new()
            .set("x", min_x)
            .set("y", min_y)
            .set("width", width)
            .set("height", height)
            .set("fill", "white"),
    )
}

fn add_arrow_marker(doc: Document) -> Document {
    let arrow = Marker::new()
        .set("id", "arrow")
        .set("viewBox", "0 0 10 10")
        .set("refX", 5)
        .set("refY", 5)
        .set("markerWidth", 6)
        .set("markerHeight", 6)
        .set("orient", "auto")
        .add(
            Path::new()
                .set("d", "M 0 0 L 10 5 L 0 10 z")
                .set("fill", "black"),
        );

    doc.add(Definitions::new().add(arrow))
}

fn add_edges(
    mut doc: Document,
    pos: &HashMap<String, (f32, f32)>,
    edges: &[Edge],
    nodes: &[PositionedNode],
) -> Document {
    let out = outgoing_edges(edges);
    let kinds = build_kind_lookup(nodes);

    for e in edges {
        let (sx, sy) = pos[&e.from];
        let (tx, ty) = pos[&e.to];

        if is_decision_bifurcation(&kinds, &out, &e.from) {
            doc = draw_decision_edge(doc, e, sx, sy, ty);
        } else {
            doc = draw_fallback_edge(doc, sx, sy, tx, ty);
        }
    }

    doc
}

fn outgoing_edges<'a>(edges: &'a [Edge]) -> HashMap<&'a str, Vec<&'a Edge>> {
    let mut map: HashMap<&str, Vec<&Edge>> = HashMap::new();
    for e in edges {
        map.entry(&e.from).or_default().push(e);
    }
    map
}

fn build_kind_lookup(nodes: &[PositionedNode]) -> HashMap<&str, NodeKind> {
    nodes
        .iter()
        .map(|n| (n.node.id.as_str(), n.node.kind.clone()))
        .collect()
}

fn is_decision_bifurcation(
    kinds: &HashMap<&str, NodeKind>,
    out: &HashMap<&str, Vec<&Edge>>,
    from: &str,
) -> bool {
    matches!(kinds.get(from), Some(NodeKind::Decision))
        && out.get(from).map(|v| v.len()) == Some(2)
}

fn draw_fallback_edge(
    doc: Document,
    sx: f32,
    sy: f32,
    tx: f32,
    ty: f32,
) -> Document {
    doc.add(
        Line::new()
            .set("x1", sx)
            .set("y1", sy + 25.0)
            .set("x2", tx)
            .set("y2", ty - 25.0)
            .set("stroke", "black")
            .set("marker-end", "url(#arrow)"),
    )
}

fn draw_decision_edge(
    mut doc: Document,
    e: &Edge,
    sx: f32,
    sy: f32,
    ty: f32,
) -> Document {
    let label = e.label.as_deref().unwrap_or("");

    if label == "yes" {
        // YES → DOWN
        doc.add(
            Line::new()
                .set("x1", sx)
                .set("y1", sy + 30.0)
                .set("x2", sx)
                .set("y2", ty - 25.0)
                .set("stroke", "black")
                .set("marker-end", "url(#arrow)"),
        )
    } else {
        // NO → RIGHT
        let mid_x = sx + 80.0;

        doc = doc.add(
            Line::new()
                .set("x1", sx + 60.0)
                .set("y1", sy)
                .set("x2", mid_x)
                .set("y2", sy)
                .set("stroke", "black"),
        );

        doc.add(
            Line::new()
                .set("x1", mid_x)
                .set("y1", sy)
                .set("x2", mid_x)
                .set("y2", ty - 25.0)
                .set("stroke", "black")
                .set("marker-end", "url(#arrow)"),
        )
    }
}


fn add_nodes(mut doc: Document, nodes: &[PositionedNode]) -> Document {
    for n in nodes {
        doc = doc.add(node_shape(n));

        if let Some(label) = &n.node.label {
            doc = doc.add(
                Text::new()
                    .add(svg::node::Text::new(label.clone()))
                    .set("x", n.x)
                    .set("y", n.y + 5.0)
                    .set("text-anchor", "middle")
                    .set("font-size", 12)
                    .set("font-family", "DejaVu Sans"),
            );
        }
    }
    doc
}

fn node_shape(n: &PositionedNode) -> Element {
    match n.node.kind {
        NodeKind::Start | NodeKind::End => Circle::new()
            .set("cx", n.x)
            .set("cy", n.y)
            .set("r", 25)
            .set("fill", "white")
            .set("stroke", "black")
            .into(),

        NodeKind::Process => Rectangle::new()
            .set("x", n.x - 80.0)
            .set("y", n.y - 25.0)
            .set("width", 160)
            .set("height", 50)
            .set("rx", 8)
            .set("fill", "white")
            .set("stroke", "black")
            .into(),

        NodeKind::Decision => Polygon::new()
            .set(
                "points",
                format!(
                    "{},{} {},{} {},{} {},{}",
                    n.x,
                    n.y - 30.0,
                    n.x + 60.0,
                    n.y,
                    n.x,
                    n.y + 30.0,
                    n.x - 60.0,
                    n.y
                ),
            )
            .set("fill", "white")
            .set("stroke", "black")
            .into(),

        NodeKind::Io => Rectangle::new()
            .set("x", n.x - 80.0)
            .set("y", n.y - 25.0)
            .set("width", 160)
            .set("height", 50)
            .set("transform", "skewX(-10)")
            .set("fill", "white")
            .set("stroke", "black")
            .into(),
    }
}
