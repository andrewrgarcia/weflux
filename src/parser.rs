use crate::ast::*;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ParseError {
    #[error("invalid syntax: {0}")]
    Syntax(String),
}

pub fn parse(source: &str) -> Result<Weflux, ParseError> {
    let mut name = None;
    let mut nodes = Vec::new();
    let mut edges = Vec::new();

    let mut auto_id = 1;

    for line in source.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }

        if line.starts_with("weflux ") {
            name = Some(line["weflux ".len()..].trim().to_string());
            continue;
        }

        if line.contains("->") {
            let parts: Vec<_> = line.split_whitespace().collect();
            match parts.len() {
                3 => edges.push(Edge {
                    from: parts[0].into(),
                    to: parts[2].into(),
                    label: None,
                }),
                4 => edges.push(Edge {
                    from: parts[0].into(),
                    label: Some(parts[1].into()),
                    to: parts[3].into(),
                }),
                _ => return Err(ParseError::Syntax(line.into())),
            }
            continue;
        }

        let mut parts = line.splitn(3, ' ');
        let kind = parts.next().unwrap();
        let rest = parts.next();

        let (id, label) = match rest {
            Some(r) if r.starts_with('"') => {
                let id = format!("N{}", auto_id);
                auto_id += 1;
                (id, Some(r.trim_matches('"').to_string()))
            }
            Some(r) => {
                let label = parts.next().map(|s| s.trim_matches('"').to_string());
                (r.to_string(), label)
            }
            None => {
                let id = format!("N{}", auto_id);
                auto_id += 1;
                (id, None)
            }
        };

        let kind = match kind {
            "start" => NodeKind::Start,
            "end" => NodeKind::End,
            "process" => NodeKind::Process,
            "decision" => NodeKind::Decision,
            "io" => NodeKind::Io,
            _ => return Err(ParseError::Syntax(kind.into())),
        };

        nodes.push(Node { id, kind, label });
    }

    Ok(Weflux {
        name: name.ok_or(ParseError::Syntax("missing weflux header".into()))?,
        nodes,
        edges,
    })
}

