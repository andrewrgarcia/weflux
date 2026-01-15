use std::collections::{HashMap, VecDeque};

use crate::ast::*;

const BASE_X: f32 = 200.0;
const LANE_WIDTH: f32 = 220.0;
const V_SPACING: f32 = 120.0;

#[derive(Debug, Clone)]
pub struct PositionedNode {
    pub node: Node,
    pub x: f32,
    pub y: f32,
    #[allow(dead_code)]
    pub lane: usize,
}

type OutgoingMap<'a> = HashMap<&'a str, Vec<&'a Edge>>;
type IncomingCountMap<'a> = HashMap<&'a str, usize>;

fn build_graph_maps(flow: &Weflux) -> (OutgoingMap<'_>, IncomingCountMap<'_>) {
    let mut outgoing: OutgoingMap<'_> = HashMap::new();
    let mut incoming_count: IncomingCountMap<'_> = HashMap::new();

    for e in &flow.edges {
        outgoing.entry(e.from.as_str()).or_default().push(e);
        *incoming_count.entry(e.to.as_str()).or_insert(0) += 1;
    }

    (outgoing, incoming_count)
}

fn find_node<'a>(flow: &'a Weflux, id: &str) -> &'a Node {
    flow.nodes
        .iter()
        .find(|n| n.id == id)
        .unwrap_or_else(|| panic!("layout: missing node id referenced by edge: {id}"))
}

pub fn layout(flow: &Weflux) -> (Vec<PositionedNode>, HashMap<String, (f32, f32)>) {
    let (outgoing, incoming_count) = build_graph_maps(flow);

    let mut positioned: HashMap<String, PositionedNode> = HashMap::new();
    let mut queue: VecDeque<(Node, usize, f32)> = VecDeque::new();

    // assume first node is entry
    let entry = &flow.nodes[0];
    queue.push_back((entry.clone(), 0usize, 50.0));

    while let Some((node, lane, y)) = queue.pop_front() {
        if positioned.contains_key(&node.id) {
            continue;
        }

        let x = BASE_X + lane as f32 * LANE_WIDTH;

        positioned.insert(
            node.id.clone(),
            PositionedNode {
                node: node.clone(),
                x,
                y,
                lane,
            },
        );

        let next_y = y + V_SPACING;

        let edges = match outgoing.get(node.id.as_str()) {
            Some(v) => v,
            None => continue,
        };

        match node.kind {
            NodeKind::Decision if edges.len() == 2 => {
                for e in edges {
                    let target = find_node(flow, e.to.as_str()).clone();

                    match e.label.as_deref() {
                        Some("yes") => queue.push_back((target, lane, next_y)),
                        Some("no") => queue.push_back((target, lane + 1, next_y)),
                        _ => {}
                    }
                }
            }

            _ => {
                for e in edges {
                    let target_ref = find_node(flow, e.to.as_str());
                    let target = target_ref.clone();

                    // merge → reset to base lane
                    let next_lane = if incoming_count
                        .get(target_ref.id.as_str())
                        .copied()
                        .unwrap_or(0)
                        > 1
                    {
                        0
                    } else {
                        lane
                    };

                    queue.push_back((target, next_lane, next_y));
                }
            }
        }
    }

    let mut nodes: Vec<PositionedNode> = Vec::new();
    let mut pos: HashMap<String, (f32, f32)> = HashMap::new();

    for p in positioned.values() {
        nodes.push(p.clone());
        pos.insert(p.node.id.clone(), (p.x, p.y));
    }

    nodes.sort_by(|a, b| a.y.partial_cmp(&b.y).unwrap());

    (nodes, pos)
}
