use std::collections::HashMap;
use crate::ast::*;

#[derive(Debug)]
pub struct PositionedNode {
    pub node: Node,
    pub x: f32,
    pub y: f32,
}

pub fn layout(flow: &Weflux) -> (Vec<PositionedNode>, HashMap<String, (f32, f32)>) {
    let mut y = 50.0;
    let mut nodes = Vec::new();
    let mut pos = HashMap::new();

    for node in &flow.nodes {
        let p = PositionedNode {
            node: node.clone(),
            x: 200.0,
            y,
        };

        pos.insert(node.id.clone(), (p.x, p.y));
        nodes.push(p);

        y += 120.0;
    }

    (nodes, pos)
}
