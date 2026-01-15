use crate::ast::Edge;
use crate::layout::PositionedNode;
use svg::node::element::*;
use svg::Document;

mod draw;
mod geom;

/* =========================
   Public Entry
   ========================= */

pub fn render(nodes: &[PositionedNode], edges: &[Edge]) -> Document {
    let (min_x, min_y, width, height) = compute_bounds(nodes);

    let doc = Document::new()
        .set("viewBox", (min_x, min_y, width, height))
        .set("width", width)
        .set("height", height);

    let doc = add_background(doc, min_x, min_y, width, height);
    let doc = add_arrow_marker(doc);

    // draw edges first, nodes on top
    let doc = draw::add_edges(doc, nodes, edges);
    let doc = draw::add_nodes(doc, nodes);

    doc
}

/* =========================
   Scene Helpers
   ========================= */

fn compute_bounds(nodes: &[PositionedNode]) -> (f32, f32, f32, f32) {
    let margin = 40.0;

    let min_x = nodes.iter().map(|n| n.x).fold(f32::INFINITY, f32::min) - 120.0;
    let max_x = nodes
        .iter()
        .map(|n| n.x)
        .fold(f32::NEG_INFINITY, f32::max)
        + 120.0;

    let min_y = nodes.iter().map(|n| n.y).fold(f32::INFINITY, f32::min) - 80.0;
    let max_y = nodes
        .iter()
        .map(|n| n.y)
        .fold(f32::NEG_INFINITY, f32::max)
        + 80.0;

    (min_x, min_y, max_x - min_x + margin, max_y - min_y + margin)
}

fn add_background(doc: Document, min_x: f32, min_y: f32, width: f32, height: f32) -> Document {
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
