//! The plan: every file groundwork would write now, from the answers so far.
//!
//! Documents come from each answered stage's outputs. The project's own files (the foundation, the
//! stacks, the host) join once the Stack stage is answered, and the tree edit of stage 8 removes and
//! adds paths. `docs/filesystem.md` draws whatever remains.

use std::collections::BTreeMap;

use anyhow::{Context, Result, anyhow};
use groundwork_domain::answers::{Answers, lookup};
use groundwork_domain::catalog::Catalog;
use groundwork_domain::labels::Labels;
use groundwork_domain::tree;
use serde_json::Value;

use crate::Ports;
use crate::context::{chosen_stacks, with_included};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planned {
    pub text: String,
    /// Only the part between groundwork's markers is groundwork's.
    pub section: bool,
}

pub type Plan = BTreeMap<String, Planned>;

pub const SECTION_START: &str = "<!-- groundwork:start";
pub const SECTION_END: &str = "<!-- groundwork:end -->";

/// The paths the catalog would create, before the tree edit: what stage 8 shows in your editor.
pub fn suggested_paths(plan: &Plan) -> Vec<String> {
    plan.keys().cloned().collect()
}

pub fn build(
    ports: &Ports,
    catalog: &Catalog,
    answers: &Answers,
    ctx: &Value,
    labels: &Labels,
    with_tree_edit: bool,
) -> Result<Plan> {
    let mut plan = Plan::new();
    let render = |name: &str, source: &str, local: &Value| ports.templates.render(name, source, local, labels);

    for stage in catalog.stages.iter().filter(|st| answers.contains_key(&st.id)) {
        for output in &stage.outputs {
            let path = format!("docs/{}", output.template);
            let source = ports.catalog.read(&path).ok_or_else(|| anyhow!("the catalog has no {path}"))?;
            let items: Vec<Option<Value>> = match &output.each {
                None => vec![None],
                Some(each) => lookup(ctx, each)
                    .and_then(Value::as_array)
                    .map(|a| a.iter().cloned().map(Some).collect())
                    .unwrap_or_default(),
            };
            for item in items {
                let local = match item {
                    None => ctx.clone(),
                    Some(item) => {
                        let mut l = ctx.clone();
                        l["item"] = item;
                        l
                    }
                };
                let target = render(&format!("{} (path)", output.template), &output.path, &local)?;
                let text = render(&output.template, &source, &local)?;
                plan.insert(target, Planned { text, section: output.section });
            }
        }
    }

    if !answers.contains_key("stack") {
        return Ok(plan);
    }

    let stacks = ctx["stacks"].as_object().cloned().unwrap_or_default();
    let mut roots = vec!["foundation/files/".to_string()];
    let chosen = chosen_stacks(catalog, &stacks);
    roots.extend(with_included(catalog, &chosen).iter().map(|s| format!("stacks/{}/files/", s.id)));
    if let Some(host) = ctx["host"]["id"].as_str().filter(|h| !h.is_empty()) {
        roots.push(format!("hosts/{host}/files/"));
    }
    let app = ctx["app"].as_str().unwrap_or("app");
    let app_py = ctx["app_py"].as_str().unwrap_or("app");
    for root in &roots {
        for file in ports.catalog.list(root) {
            let Some(rel) = file.strip_prefix(root.as_str()) else { continue };
            let source =
                ports.catalog.read(&file).ok_or_else(|| anyhow!("the catalog lists {file} but can't read it"))?;
            let mut target = rel.replace("__app_py__", app_py).replace("__app__", app);
            let text = if let Some(stripped) = target.strip_suffix(".j2") {
                target = stripped.to_string();
                let text = render(&file, &source, ctx).with_context(|| format!("catalog/{file}"))?;
                // A template that renders to nothing doesn't apply to this project, except a package marker.
                if text.trim().is_empty() && !target.ends_with("__init__.py") {
                    continue;
                }
                text
            } else {
                source
            };
            plan.insert(target, Planned { text, section: false });
        }
    }

    if with_tree_edit {
        let edit = ctx.get("file_system").cloned().unwrap_or(Value::Null);
        for gone in strings(&edit, "removed") {
            let folder = format!("{}/", gone.trim_end_matches('/'));
            plan.retain(|path, _| *path != gone && !path.starts_with(&folder));
        }
        for extra in strings(&edit, "added") {
            let path = if extra.ends_with('/') { format!("{extra}.gitkeep") } else { extra };
            plan.entry(path).or_insert(Planned { text: String::new(), section: false });
        }
    }

    let fs_source = ports
        .catalog
        .read("docs/filesystem.md.j2")
        .ok_or_else(|| anyhow!("the catalog has no docs/filesystem.md.j2"))?;
    let mut paths = suggested_paths(&plan);
    paths.extend(["docs/filesystem.md".to_string(), groundwork_contracts::state::STATE_FILE.to_string()]);
    paths.sort();
    paths.dedup();
    let mut local = ctx.clone();
    local["tree"] = serde_json::json!(tree::lines(&paths));
    let text = render("filesystem.md.j2", &fs_source, &local)?;
    plan.insert("docs/filesystem.md".into(), Planned { text, section: false });
    Ok(plan)
}

fn strings(v: &Value, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default()
}

/// Puts groundwork's section into a file the rest of which is yours: between the markers if they're
/// there, at the top otherwise.
pub fn place_section(existing: Option<&str>, section: &str) -> String {
    let Some(existing) = existing else { return section.to_string() };
    match (existing.find(SECTION_START), existing.find(SECTION_END)) {
        (Some(start), Some(end)) if end > start => {
            let after = &existing[end + SECTION_END.len()..];
            let after = after.strip_prefix('\n').unwrap_or(after);
            format!("{}{}{}", &existing[..start], section, after)
        }
        _ => format!("{section}\n{existing}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_section_replaces_only_its_markers() {
        let section = "<!-- groundwork:start -->\nnew\n<!-- groundwork:end -->\n";
        let existing = "intro\n<!-- groundwork:start -->\nold\n<!-- groundwork:end -->\nmine\n";
        assert_eq!(place_section(Some(existing), section), format!("intro\n{section}mine\n"));
        assert_eq!(place_section(Some("mine\n"), section), format!("{section}\nmine\n"));
        assert_eq!(place_section(None, section), section);
    }
}
