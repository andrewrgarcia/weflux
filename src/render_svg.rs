use crate::ast::NodeKind;
use crate::layout::PositionedNode;
use svg::node::element::*;
use svg::Document;

pub fn render(nodes: &[PositionedNode]) -> Document {
    let mut doc = Document::new().set("viewBox", (0, 0, 600, 1000));

    for n in nodes {
        let shape: Element = match n.node.kind {
            NodeKind::Start | NodeKind::End => {
                Circle::new()
                    .set("cx", n.x)
                    .set("cy", n.y)
                    .set("r", 25)
                    .set("fill", "white")
                    .set("stroke", "black")
                    .into()
            }

            NodeKind::Process => {
                Rectangle::new()
                    .set("x", n.x - 80.0)
                    .set("y", n.y - 25.0)
                    .set("width", 160)
                    .set("height", 50)
                    .set("rx", 8)
                    .set("fill", "white")
                    .set("stroke", "black")
                    .into()
            }

            NodeKind::Decision => {
                Polygon::new()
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
                    .into()
            }

            NodeKind::Io => {
                Rectangle::new()
                    .set("x", n.x - 80.0)
                    .set("y", n.y - 25.0)
                    .set("width", 160)
                    .set("height", 50)
                    .set("transform", "skewX(-10)")
                    .set("fill", "white")
                    .set("stroke", "black")
                    .into()
            }
        };

        doc = doc.add(shape);

        if let Some(label) = &n.node.label {
            doc = doc.add(
                Text::new()
                    .add(svg::node::Text::new(label.clone()))
                    .set("x", n.x)
                    .set("y", n.y + 5.0)
                    .set("text-anchor", "middle")
                    .set("font-size", 12)
                    .set("font-family", "DejaVu Sans")
            );
        }
    }

    doc
}
