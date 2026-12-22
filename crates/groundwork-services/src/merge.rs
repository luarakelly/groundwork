//! Writing the plan without losing your edits.
//!
//! For each file: if you haven't changed it since groundwork wrote it, the new version replaces it.
//! If you have, groundwork merges three versions (what it last wrote, yours, the new one), and stops
//! at a conflict with markers in the file. With no copy of what it last wrote (a fresh clone), a file
//! you changed is kept, and the new version is written beside it as `<file>.groundwork-new`.

use anyhow::Result;
use groundwork_contracts::ProjectState;
use groundwork_contracts::state::BASE_DIR;
use sha2::{Digest, Sha256};

use crate::Ports;
use crate::plan::{Plan, place_section};

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Report {
    pub created: Vec<String>,
    pub updated: Vec<String>,
    pub unchanged: Vec<String>,
    /// Your edits and the new version, merged cleanly.
    pub merged: Vec<String>,
    /// Merged with conflict markers: yours to resolve.
    pub conflicts: Vec<String>,
    /// Yours kept; the new version is beside it.
    pub kept: Vec<String>,
}

impl Report {
    pub fn summary(&self) -> String {
        let mut parts = Vec::new();
        for (n, what) in [
            (self.created.len(), "created"),
            (self.updated.len(), "updated"),
            (self.merged.len(), "merged with your edits"),
            (self.unchanged.len(), "unchanged"),
        ] {
            if n > 0 {
                parts.push(format!("{n} {what}"));
            }
        }
        if parts.is_empty() { "nothing to write".into() } else { parts.join(", ") }
    }
}

pub fn hash(text: &str) -> String {
    Sha256::digest(text.as_bytes()).iter().take(8).map(|b| format!("{b:02x}")).collect()
}

pub fn apply(ports: &Ports, plan: &Plan, state: &mut ProjectState) -> Result<Report> {
    let ws = ports.workspace;
    let mut report = Report::default();
    for (path, planned) in plan {
        let current = ws.read(path);
        let new = if planned.section { place_section(current.as_deref(), &planned.text) } else { planned.text.clone() };
        let base_path = format!("{BASE_DIR}/{path}");
        let base = ws.read(&base_path);
        let record = |state: &mut ProjectState| {
            state.files.insert(path.clone(), hash(&new));
        };

        match current {
            None => {
                ws.write(path, &new)?;
                report.created.push(path.clone());
            }
            Some(ref mine) if *mine == new => report.unchanged.push(path.clone()),
            Some(ref mine) => {
                let untouched = match (&base, state.files.get(path)) {
                    (Some(b), _) => b == mine,
                    (None, Some(h)) => *h == hash(mine),
                    (None, None) => false,
                };
                if untouched || planned.section {
                    ws.write(path, &new)?;
                    report.updated.push(path.clone());
                } else if let Some(base) = &base {
                    match diffy::merge(base, mine, &new) {
                        Ok(merged) => {
                            ws.write(path, &merged)?;
                            report.merged.push(path.clone());
                        }
                        Err(conflicted) => {
                            ws.write(path, &conflicted)?;
                            report.conflicts.push(path.clone());
                        }
                    }
                } else {
                    ws.write(&format!("{path}.groundwork-new"), &new)?;
                    report.kept.push(path.clone());
                    continue; // the base stays as it was: you haven't taken the new version yet
                }
            }
        }
        ws.write(&base_path, &new)?;
        record(state);
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_are_short_and_stable() {
        assert_eq!(hash("abc"), "ba7816bf8f01cfea");
    }

    #[test]
    fn three_way_merge_keeps_both_edits() {
        let base = "a\nb\nc\n";
        let mine = "a\nb (mine)\nc\n";
        let new = "a\nb\nc\nd\n";
        assert_eq!(diffy::merge(base, mine, new).unwrap(), "a\nb (mine)\nc\nd\n");
    }
}
