//! `groundwork status`: where the stages are, and which of groundwork's files you've changed.

use anyhow::{Result, anyhow};

use crate::Ports;
use crate::catalog::load_catalog;
use crate::init::load_state;
use crate::merge::hash;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageLine {
    pub number: u32,
    pub title: String,
    /// `passed`, `answered` (its gate not passed yet), `next` or `to do`.
    pub status: &'static str,
}

#[derive(Debug, Default)]
pub struct Status {
    pub stages: Vec<StageLine>,
    pub changed: Vec<String>,
    pub missing: Vec<String>,
}

pub fn status(ports: &Ports) -> Result<Status> {
    let catalog = load_catalog(ports.catalog, ports.yaml)?;
    let state = load_state(ports)?.ok_or_else(|| anyhow!("no groundwork.yaml here: run groundwork init"))?;
    let done = catalog.stages.iter().position(|s| s.id == state.stage);
    let mut next_marked = false;
    let stages = catalog
        .stages
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let status = if done.is_some_and(|d| i <= d) {
                "passed"
            } else if !next_marked {
                next_marked = true;
                if state.answers.contains_key(&s.id) { "answered" } else { "next" }
            } else {
                "to do"
            };
            StageLine { number: s.number, title: s.title.clone(), status }
        })
        .collect();
    let mut out = Status { stages, ..Default::default() };
    for (path, h) in &state.files {
        match ports.workspace.read(path) {
            None => out.missing.push(path.clone()),
            Some(text) if hash(&text) != *h => out.changed.push(path.clone()),
            Some(_) => {}
        }
    }
    Ok(out)
}
