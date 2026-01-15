use crate::ast::NodeKind;
use crate::layout::PositionedNode;

#[derive(Clone)]
pub(crate) struct NodeGeom {
    pub(crate) kind: NodeKind,
    pub(crate) cx: f32,
    pub(crate) cy: f32,
    pub(crate) rx: f32,
    pub(crate) ry: f32,
}

impl NodeGeom {
    pub(crate) fn from_node(n: &PositionedNode) -> Self {
        match n.node.kind {
            NodeKind::Start | NodeKind::End => Self {
                kind: n.node.kind.clone(),
                cx: n.x,
                cy: n.y,
                rx: 25.0,
                ry: 25.0,
            },

            NodeKind::Process | NodeKind::Io => Self {
                kind: n.node.kind.clone(),
                cx: n.x,
                cy: n.y,
                rx: 80.0,
                ry: 25.0,
            },

            NodeKind::Decision => Self {
                kind: n.node.kind.clone(),
                cx: n.x,
                cy: n.y,
                rx: 60.0,
                ry: 30.0,
            },
        }
    }

    /// Clip a ray from this node's center toward (tx, ty)
    pub(crate) fn clip_toward(&self, tx: f32, ty: f32) -> (f32, f32) {
        let vx = tx - self.cx;
        let vy = ty - self.cy;

        let t_x = if vx.abs() < 1e-3 {
            f32::INFINITY
        } else {
            self.rx / vx.abs()
        };

        let t_y = if vy.abs() < 1e-3 {
            f32::INFINITY
        } else {
            self.ry / vy.abs()
        };

        let t = t_x.min(t_y);

        (self.cx + vx * t, self.cy + vy * t)
    }
}
