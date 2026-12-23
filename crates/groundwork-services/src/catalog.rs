//! Loading the catalog's YAML into domain types.

use std::collections::BTreeMap;

use anyhow::{Context, Result, anyhow};
use groundwork_contracts::{CatalogStore, Yaml};
use groundwork_domain::catalog::{Catalog, Foundation, Stack};
use groundwork_domain::stage::Stage;
use groundwork_domain::suggest::Suggestion;
use serde_json::Value;

fn load<T: serde::de::DeserializeOwned>(store: &dyn CatalogStore, yaml: &dyn Yaml, path: &str) -> Result<T> {
    let text = store.read(path).ok_or_else(|| anyhow!("the catalog has no {path}"))?;
    let value = yaml.parse(path, &text)?;
    serde_json::from_value(value).with_context(|| format!("catalog/{path}"))
}

/// The entries of a folder: `stacks/` → [`fastapi`, `sqlite`, …], from the paths under it.
fn entries(store: &dyn CatalogStore, folder: &str, file: &str) -> Vec<String> {
    let mut ids: Vec<String> = store
        .list(folder)
        .iter()
        .filter_map(|p| p.strip_prefix(folder))
        .filter_map(|rest| rest.strip_suffix(&format!("/{file}")))
        .filter(|id| !id.contains('/'))
        .map(str::to_string)
        .collect();
    ids.sort();
    ids.dedup();
    ids
}

pub fn load_catalog(store: &dyn CatalogStore, yaml: &dyn Yaml) -> Result<Catalog> {
    let mut stages: Vec<Stage> = Vec::new();
    for path in store.list("stages/") {
        if path.ends_with(".yaml") {
            stages.push(load(store, yaml, &path)?);
        }
    }
    stages.sort_by_key(|s| s.number);
    if stages.is_empty() {
        return Err(anyhow!("the catalog has no stages: {}", store.describe()));
    }

    let mut stacks = BTreeMap::new();
    for id in entries(store, "stacks/", "stack.yaml") {
        let stack: Stack = load(store, yaml, &format!("stacks/{id}/stack.yaml"))?;
        stacks.insert(id, stack);
    }
    let mut hosts = BTreeMap::new();
    for id in entries(store, "hosts/", "host.yaml") {
        let host: Value = load(store, yaml, &format!("hosts/{id}/host.yaml"))?;
        hosts.insert(id, host);
    }
    let foundation: Foundation = load(store, yaml, "foundation/foundation.yaml")?;

    #[derive(serde::Deserialize)]
    struct SuggestFile {
        suggestions: Vec<Suggestion>,
    }
    let mut suggestions = BTreeMap::new();
    for path in store.list("suggest/") {
        if let Some(name) = path.strip_prefix("suggest/").and_then(|p| p.strip_suffix(".yaml")) {
            let file: SuggestFile = load(store, yaml, &path)?;
            suggestions.insert(name.to_string(), file.suggestions);
        }
    }
    let feature = match store.read("feature.yaml") {
        Some(_) => Some(load(store, yaml, "feature.yaml")?),
        None => None,
    };
    Ok(Catalog { stages, stacks, hosts, foundation, suggestions, feature })
}
