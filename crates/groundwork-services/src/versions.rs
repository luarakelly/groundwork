//! Version lookups: Research's tools, the chosen stacks' pins, `groundwork versions` and
//! `groundwork catalog outdated`. Offline, a version is "not checked", never guessed.

use groundwork_contracts::Registry;
use groundwork_domain::catalog::{Catalog, Tool};
use serde_json::{Value, json};

/// `npm:react` → (`npm`, `react`); a bare name is looked up on npm.
pub fn split(spec: &str) -> (String, String) {
    match spec.split_once(':') {
        Some((registry, name)) if ["npm", "pypi", "crates", "github"].contains(&registry) => {
            if registry == "github" {
                (format!("github:{name}"), name.to_string())
            } else {
                (registry.to_string(), name.to_string())
            }
        }
        _ => ("npm".to_string(), spec.to_string()),
    }
}

/// (version, checked): the latest version and the date, or why it isn't known.
pub fn check(registry: &dyn Registry, offline: bool, reg: &str, name: &str, today: &str) -> (Option<String>, String) {
    if offline {
        return (None, "not checked (offline)".into());
    }
    if reg == "none" {
        return (None, "not on a registry".into());
    }
    match registry.latest(reg, name) {
        Ok(v) => (Some(v), today.to_string()),
        Err(e) => (None, format!("not checked: {e}")),
    }
}

/// Research: every tool named, with its current version.
pub fn research(registry: &dyn Registry, offline: bool, specs: &[String], today: &str) -> Value {
    let rows: Vec<Value> = specs
        .iter()
        .map(|spec| {
            let (reg, name) = split(spec);
            let (version, checked) = check(registry, offline, &reg, &name, today);
            json!({"name": name, "registry": reg, "version": version.unwrap_or_else(|| "?".into()), "checked": checked})
        })
        .collect();
    Value::Array(rows)
}

/// The chosen stacks' tools: pinned and current.
pub fn pinned(registry: &dyn Registry, offline: bool, tools: &[&Tool], today: &str) -> Value {
    let rows: Vec<Value> = tools
        .iter()
        .map(|t| {
            let (version, checked) = check(registry, offline, &t.registry, &t.name, today);
            json!({
                "name": t.name, "registry": t.registry, "pinned": t.version,
                "current": version.unwrap_or_else(|| t.version.clone()), "checked": checked,
            })
        })
        .collect();
    Value::Array(rows)
}

/// A pin that isn't the latest version, for `catalog outdated`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outdated {
    pub entry: String,
    pub tool: String,
    pub pinned: String,
    pub latest: String,
    pub hold: Option<String>,
}

/// Every pin in the catalog compared with its registry. Lookups that fail are returned apart.
pub fn outdated(registry: &dyn Registry, catalog: &Catalog) -> (Vec<Outdated>, Vec<String>) {
    let mut entries: Vec<(String, &Tool)> =
        catalog.foundation.tools.iter().map(|t| ("foundation".to_string(), t)).collect();
    for (id, stack) in &catalog.stacks {
        entries.extend(stack.tools.iter().map(|t| (format!("stacks/{id}"), t)));
    }
    let mut out = Vec::new();
    let mut failed = Vec::new();
    for (entry, tool) in entries {
        if tool.registry == "none" {
            continue;
        }
        match registry.latest(&tool.registry, &tool.name) {
            Ok(latest) if normalize(&latest) != normalize(&tool.version) => out.push(Outdated {
                entry,
                tool: tool.name.clone(),
                pinned: tool.version.clone(),
                latest,
                hold: tool.hold.clone(),
            }),
            Ok(_) => {}
            Err(e) => failed.push(format!("{} ({}): {e}", tool.name, tool.registry)),
        }
    }
    (out, failed)
}

/// `v4` and `v4.0.0` name the same action release.
fn normalize(v: &str) -> String {
    v.trim_start_matches('v').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn specs_name_a_registry() {
        assert_eq!(split("pypi:fastapi"), ("pypi".into(), "fastapi".into()));
        assert_eq!(split("@sparkjsdev/spark"), ("npm".into(), "@sparkjsdev/spark".into()));
        assert_eq!(split("github:astral-sh/uv"), ("github:astral-sh/uv".into(), "astral-sh/uv".into()));
    }

    struct Offline;
    impl Registry for Offline {
        fn latest(&self, _: &str, _: &str) -> anyhow::Result<String> {
            Err(anyhow::anyhow!("offline"))
        }
    }

    #[test]
    fn offline_versions_are_not_guessed() {
        let rows = research(&Offline, true, &["npm:react".into()], "2026-12-22");
        assert_eq!(rows[0]["version"], "?");
        assert_eq!(rows[0]["checked"], "not checked (offline)");
    }
}
