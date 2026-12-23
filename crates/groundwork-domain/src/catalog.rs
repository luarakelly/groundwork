//! The catalog's entries: stacks, hosts and the foundation. Their files are read through a port.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::stage::{Choice, Stage};
use crate::suggest::Suggestion;

/// A pinned tool. `catalog outdated` compares `version` with the registry.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Tool {
    pub name: String,
    /// `npm`, `pypi`, `crates`, `github:<owner>/<repo>` or `none`.
    pub registry: String,
    pub version: String,
    /// A range the pin is held in on purpose, with the reason in a comment beside it.
    #[serde(default)]
    pub hold: Option<String>,
}

/// One command of a recipe: plain, or only when the project has a part.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(untagged)]
pub enum RecipeCommand {
    Plain(String),
    When { run: String, when: String },
}

impl RecipeCommand {
    /// The command, if the project's parts allow it.
    pub fn applies(&self, parts: &BTreeMap<String, bool>) -> Option<&str> {
        match self {
            RecipeCommand::Plain(run) => Some(run.as_str()),
            RecipeCommand::When { run, when } => parts.get(when).copied().unwrap_or(false).then_some(run.as_str()),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Stack {
    pub id: String,
    /// `client`, `server` or `database`.
    pub part: String,
    pub label: String,
    #[serde(default)]
    pub reference: Option<String>,
    /// The platforms it fits.
    #[serde(default)]
    pub fits: Vec<String>,
    /// Stacks that must be chosen with it (SQLite's migrations run in the FastAPI server).
    #[serde(default)]
    pub requires: Vec<String>,
    /// Stacks whose files and tools come with it: PostgreSQL in production with SQLite in tests
    /// includes both adapters. Its own recipes replace theirs.
    #[serde(default)]
    pub includes: Vec<String>,
    #[serde(default)]
    pub tools: Vec<Tool>,
    #[serde(default)]
    pub recipes: BTreeMap<String, Vec<RecipeCommand>>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Foundation {
    pub recipe_order: Vec<String>,
    #[serde(default)]
    pub tools: Vec<Tool>,
}

/// Everything groundwork reads from the catalog, except the template files themselves.
#[derive(Debug, Clone)]
pub struct Catalog {
    pub stages: Vec<Stage>,
    pub stacks: BTreeMap<String, Stack>,
    /// Hosts stay loosely typed: their templates read whatever fields they need.
    pub hosts: BTreeMap<String, Value>,
    pub foundation: Foundation,
    /// `catalog/suggest/<name>.yaml`: what `suggest: <name>` offers.
    pub suggestions: BTreeMap<String, Vec<Suggestion>>,
    /// `catalog/feature.yaml`: a feature's own scope, asked when one is added to an existing project.
    pub feature: Option<Stage>,
}

impl Catalog {
    pub fn stage(&self, id: &str) -> Option<&Stage> {
        self.stages.iter().find(|s| s.id == id)
    }

    /// The stacks that fit a part, the platform, and the stacks already chosen.
    pub fn stacks_for(&self, part: &str, platform: &str, chosen: &[&str]) -> Vec<Choice> {
        self.stacks
            .values()
            .filter(|s| s.part == part)
            .filter(|s| s.fits.is_empty() || s.fits.iter().any(|f| f == platform))
            .filter(|s| s.requires.iter().all(|r| chosen.contains(&r.as_str())))
            .map(|s| Choice { value: s.id.clone(), label: s.label.clone() })
            .collect()
    }

    /// The hosts that can run the project: a server host when it has a server, a static host otherwise.
    pub fn hosts_for(&self, parts: &BTreeMap<String, bool>) -> Vec<Choice> {
        let has = |p: &str| parts.get(p).copied().unwrap_or(false);
        self.hosts
            .iter()
            .filter(|(_, h)| match h.get("for").and_then(Value::as_str) {
                Some("server") => has("server"),
                Some("static") => has("client") && !has("server"),
                _ => true,
            })
            .map(|(id, h)| Choice {
                value: id.clone(),
                label: h.get("label").and_then(Value::as_str).unwrap_or(id).to_string(),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(client: bool, server: bool) -> BTreeMap<String, bool> {
        BTreeMap::from([("client".into(), client), ("server".into(), server), ("database".into(), false)])
    }

    #[test]
    fn a_command_with_when_needs_its_part() {
        let cmd = RecipeCommand::When { run: "pnpm openapi".into(), when: "server".into() };
        assert_eq!(cmd.applies(&parts(true, true)), Some("pnpm openapi"));
        assert_eq!(cmd.applies(&parts(true, false)), None);
        assert_eq!(RecipeCommand::Plain("uv sync".into()).applies(&parts(false, false)), Some("uv sync"));
    }

    #[test]
    fn stacks_are_offered_only_where_they_fit() {
        let stack = |id: &str, part: &str, requires: &[&str]| Stack {
            id: id.into(),
            part: part.into(),
            label: id.into(),
            reference: None,
            fits: vec!["web-app".into()],
            requires: requires.iter().map(|r| r.to_string()).collect(),
            includes: vec![],
            tools: vec![],
            recipes: BTreeMap::new(),
        };
        let catalog = Catalog {
            stages: vec![],
            stacks: BTreeMap::from([
                ("fastapi".into(), stack("fastapi", "server", &[])),
                ("sqlite".into(), stack("sqlite", "database", &["fastapi"])),
            ]),
            hosts: BTreeMap::new(),
            foundation: Foundation { recipe_order: vec![], tools: vec![] },
            suggestions: BTreeMap::new(),
            feature: None,
        };
        assert_eq!(catalog.stacks_for("server", "web-app", &[]).len(), 1);
        assert!(catalog.stacks_for("server", "cli", &[]).is_empty());
        assert!(catalog.stacks_for("database", "web-app", &[]).is_empty());
        assert_eq!(catalog.stacks_for("database", "web-app", &["fastapi"]).len(), 1);
    }
}
