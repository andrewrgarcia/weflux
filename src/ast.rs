#[derive(Debug, Clone)]
pub enum NodeKind {
    Start,
    End,
    Process,
    Decision,
    Io,
}

#[derive(Debug, Clone)]
pub struct Node {
    pub id: String,
    pub kind: NodeKind,
    pub label: Option<String>,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub label: Option<String>,
}

#[derive(Debug)]
#[allow(dead_code)]
pub struct Weflux {
    pub name: String,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}
