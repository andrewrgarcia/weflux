use std::collections::HashMap;

use crate::ast::*;

#[derive(Debug)]
pub struct PositionedNode {
    pub node: Node,
    pub x: f32,
    pub y: f32,
}

pub fn layout(flow: &Weflux) -> Vec<PositionedNode> {
    let mut y = 50.0;
    let mut map = HashMap::new();

    for node in &flow.nodes {
        map.insert(
            node.id.clone(),
            PositionedNode {
                node: node.clone(),
                x: 200.0,
                y,
            },
        );
        y += 120.0;
    }

    map.into_values().collect()
}

