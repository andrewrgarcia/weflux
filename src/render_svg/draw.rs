use crate::ast::{Edge, NodeKind};
use crate::layout::PositionedNode;
use std::collections::HashMap;
use svg::node::element::*;
use svg::Document;

use super::geom::NodeGeom;

/* =========================
   Micro SVG Helpers
   ========================= */

fn line(x1: f32, y1: f32, x2: f32, y2: f32) -> Line {
    Line::new()
        .set("x1", x1)
        .set("y1", y1)
        .set("x2", x2)
        .set("y2", y2)
        .set("stroke", "black")
}

fn arrow_line(x1: f32, y1: f32, x2: f32, y2: f32) -> Line {
    line(x1, y1, x2, y2).set("marker-end", "url(#arrow)")
}

/* =========================
   Edges
   ========================= */

fn draw_edge_straight(mut doc: Document, g_from: &NodeGeom, g_to: &NodeGeom) -> Document {
    let (sx, sy) = g_from.clip_toward(g_to.cx, g_to.cy);
    let (tx, ty) = g_to.clip_toward(g_from.cx, g_from.cy);

    doc = doc.add(arrow_line(sx, sy, tx, ty));
    doc
}

fn draw_edge_decision_no(mut doc: Document, g_from: &NodeGeom, g_to: &NodeGeom) -> Document {
    let elbow_x = g_to.cx;

    let (sx, sy) = g_from.clip_toward(g_from.cx, g_to.cy);
    let (tx, ty) = g_to.clip_toward(elbow_x, sy);

    doc = doc.add(line(sx, sy, elbow_x, sy));
    doc = doc.add(arrow_line(elbow_x, sy, tx, ty));
    doc
}

pub(crate) fn add_edges(mut doc: Document, nodes: &[PositionedNode], edges: &[Edge]) -> Document {
    let geom: HashMap<&str, NodeGeom> = nodes
        .iter()
        .map(|n| (n.node.id.as_str(), NodeGeom::from_node(n)))
        .collect();

    for e in edges {
        let g_from = &geom[e.from.as_str()];
        let g_to = &geom[e.to.as_str()];

        if matches!(g_from.kind, NodeKind::Decision) && e.label.as_deref() == Some("no") {
            doc = draw_edge_decision_no(doc, g_from, g_to);
        } else {
            doc = draw_edge_straight(doc, g_from, g_to);
        }
    }

    doc
}

/* =========================
   Nodes
   ========================= */

fn node_shape_from_geom(g: &NodeGeom) -> Element {
    match g.kind {
        NodeKind::Start | NodeKind::End => Circle::new()
            .set("cx", g.cx)
            .set("cy", g.cy)
            .set("r", g.rx)
            .set("fill", "white")
            .set("stroke", "black")
            .into(),

        NodeKind::Process => Rectangle::new()
            .set("x", g.cx - g.rx)
            .set("y", g.cy - g.ry)
            .set("width", 2.0 * g.rx)
            .set("height", 2.0 * g.ry)
            .set("rx", 8)
            .set("fill", "white")
            .set("stroke", "black")
            .into(),

        NodeKind::Decision => {
            let pts = format!(
                "{},{} {},{} {},{} {},{}",
                g.cx,
                g.cy - g.ry,
                g.cx + g.rx,
                g.cy,
                g.cx,
                g.cy + g.ry,
                g.cx - g.rx,
                g.cy
            );

            Polygon::new()
                .set("points", pts)
                .set("fill", "white")
                .set("stroke", "black")
                .into()
        }

        NodeKind::Io => Rectangle::new()
            .set("x", g.cx - g.rx)
            .set("y", g.cy - g.ry)
            .set("width", 2.0 * g.rx)
            .set("height", 2.0 * g.ry)
            .set("transform", "skewX(-10)")
            .set("fill", "white")
            .set("stroke", "black")
            .into(),
    }
}

pub(crate) fn add_nodes(mut doc: Document, nodes: &[PositionedNode]) -> Document {
    for n in nodes {
        let g = NodeGeom::from_node(n);

        doc = doc.add(node_shape_from_geom(&g));

        if let Some(label) = &n.node.label {
            doc = doc.add(
                Text::new()
                    .add(svg::node::Text::new(label.clone()))
                    .set("x", g.cx)
                    .set("y", g.cy + 5.0)
                    .set("text-anchor", "middle")
                    .set("font-size", 12)
                    .set("font-family", "DejaVu Sans"),
            );
        }
    }

    doc
}
