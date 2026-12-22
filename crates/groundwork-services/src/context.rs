//! The context every template sees, built from the answers and the catalog.
//!
//! Its keys: each stage's answers (`scope`, `idea`, `use_cases`…), `project`, `app`, `app_py`,
//! `app_title`, `parts`, `stacks`, `databases` (the database engines its stacks bring: `sqlite`,
//! `postgres`), `host`, `v` (tool → pinned version), `recipes`, `dockerfile`,
//! `today`, `features`, `versions`, `decisions` and `stack_versions`.

use std::collections::BTreeMap;

use anyhow::Result;
use groundwork_contracts::Templates;
use groundwork_domain::answers::{Answers, complete, lookup};
use groundwork_domain::catalog::{Catalog, Stack};
use groundwork_domain::labels::Labels;
use groundwork_domain::text::{article, slug, title};
use groundwork_domain::{PARTS, features, stage_key};
use serde_json::{Map, Value, json};

/// The standard recipe names, plus the two halves of `dev`.
const RECIPES: [&str; 16] = [
    "setup",
    "dev",
    "contracts",
    "lint",
    "format",
    "typecheck",
    "test",
    "build",
    "db-up",
    "db-migrate",
    "docker-build",
    "docker-run",
    "secrets",
    "release",
    "dev-client",
    "dev-server",
];

fn s<'a>(v: &'a Value, path: &str) -> &'a str {
    lookup(v, path).and_then(Value::as_str).unwrap_or("")
}

/// Each stage's answers under its key, every question present.
pub fn answers_by_key(catalog: &Catalog, answers: &Answers) -> Map<String, Value> {
    catalog.stages.iter().map(|st| (stage_key(&st.id), complete(st, answers.get(&st.id)))).collect()
}

/// Which parts the project has, from the Options answers.
pub fn parts(options: &Value) -> BTreeMap<String, bool> {
    let platform = s(options, "platform");
    let yes = |k: &str| options.get(k).and_then(Value::as_bool).unwrap_or(false);
    BTreeMap::from([
        ("client".to_string(), !platform.is_empty() && platform != "server" && platform != "cli"),
        ("server".to_string(), platform == "server" || yes("server")),
        ("database".to_string(), yes("database")),
    ])
}

/// The chosen stacks, in the order their recipes merge: server, database, client.
pub fn chosen_stacks<'a>(catalog: &'a Catalog, stacks: &Map<String, Value>) -> Vec<&'a Stack> {
    ["server", "database", "client"]
        .iter()
        .filter_map(|p| stacks.get(*p).and_then(Value::as_str))
        .filter_map(|id| catalog.stacks.get(id))
        .collect()
}

/// The chosen stacks and the stacks they include, once each: where the files and tools come from.
pub fn with_included<'a>(catalog: &'a Catalog, chosen: &[&'a Stack]) -> Vec<&'a Stack> {
    let mut out: Vec<&Stack> = Vec::new();
    for stack in chosen {
        for s in stack.includes.iter().filter_map(|id| catalog.stacks.get(id)).chain([*stack]) {
            if !out.iter().any(|o| o.id == s.id) {
                out.push(s);
            }
        }
    }
    out
}

pub fn build(
    catalog: &Catalog,
    answers: &Answers,
    today: &str,
    templates: &dyn Templates,
    labels: &Labels,
) -> Result<Value> {
    let by_key = answers_by_key(catalog, answers);
    let root = Value::Object(by_key.clone());
    let idea = &root["idea"];
    let parts = parts(&root["options"]);
    let has = |p: &str| parts.get(p).copied().unwrap_or(false);

    let mut stacks = Map::new();
    for p in PARTS {
        let id = s(&root, &format!("stack.{p}"));
        stacks.insert(p.to_string(), if has(p) && !id.is_empty() { json!(id) } else { Value::Null });
    }
    let chosen = chosen_stacks(catalog, &stacks);
    let all = with_included(catalog, &chosen);
    let databases: Vec<&str> =
        all.iter().filter(|s| s.part == "database" && s.includes.is_empty()).map(|s| s.id.as_str()).collect();
    let host_id = s(&root, "stack.host");
    let host =
        catalog.hosts.get(host_id).cloned().unwrap_or_else(|| json!({"id": "", "secrets": [], "dockerfile": false}));

    let mut v = Map::new();
    for t in catalog.foundation.tools.iter().chain(all.iter().flat_map(|st| st.tools.iter())) {
        v.insert(t.name.clone(), json!(t.version));
    }

    let name = s(idea, "name");
    let app = match s(idea, "app") {
        "" => "app",
        a => a,
    };
    let project_slug = match s(idea, "slug") {
        "" => slug(name),
        x => x.to_string(),
    };
    let mvp: Vec<String> = lookup(&root, "mvp_pages.mvp")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default();
    let features = features::derive(&root["use_cases"], &root["user_stories"], &mvp)?;
    let decisions = decisions(catalog, &root, &stacks, host_id, labels);

    let mut ctx = by_key;
    ctx.insert("project".into(), json!({"name": name, "slug": project_slug, "problem": s(idea, "problem")}));
    ctx.insert("app".into(), json!(app));
    ctx.insert("app_py".into(), json!(app.replace('-', "_")));
    ctx.insert("app_title".into(), json!(format!("{name} {}", title(app)).trim().to_string()));
    ctx.insert("parts".into(), json!(parts));
    ctx.insert("stacks".into(), Value::Object(stacks));
    ctx.insert("databases".into(), json!(databases));
    ctx.insert(
        "dockerfile".into(),
        json!(has("server") && host.get("dockerfile").and_then(Value::as_bool).unwrap_or(false)),
    );
    ctx.insert("host".into(), host);
    ctx.insert("v".into(), Value::Object(v));
    ctx.insert("today".into(), json!(today));
    ctx.insert("features".into(), Value::Array(features));
    ctx.insert("versions".into(), lookup(&root, "research.versions").cloned().unwrap_or(json!([])));
    ctx.insert("stack_versions".into(), lookup(&root, "stack.versions").cloned().unwrap_or(json!([])));
    ctx.insert("decisions".into(), Value::Array(decisions));

    // Recipes last: their commands are templates over everything above.
    let mut ctx = Value::Object(ctx);
    let mut recipes: BTreeMap<&str, Vec<String>> = RECIPES.iter().map(|r| (*r, Vec::new())).collect();
    for stack in &chosen {
        for (recipe, commands) in &stack.recipes {
            for command in commands {
                if let Some(run) = command.applies(&parts) {
                    let rendered = templates.render(&format!("stacks/{}/stack.yaml", stack.id), run, &ctx, labels)?;
                    recipes.entry(recipe.as_str()).or_default().push(rendered);
                }
            }
        }
    }
    ctx["recipes"] = json!(recipes);
    Ok(ctx)
}

/// One decision record per chosen stack and host, numbered in that order.
fn decisions(
    catalog: &Catalog,
    root: &Value,
    stacks: &Map<String, Value>,
    host_id: &str,
    labels: &Labels,
) -> Vec<Value> {
    let platform = labels.label(&root["options"]["platform"], "options.platform").to_lowercase();
    let name = s(root, "idea.name");
    let mut out = Vec::new();
    for p in PARTS.iter().copied().chain(["host"]) {
        let choice = if p == "host" { host_id } else { stacks.get(p).and_then(Value::as_str).unwrap_or("") };
        if choice.is_empty() || (p != "host" && !catalog.stacks.contains_key(choice)) {
            continue;
        }
        let number = format!("{:04}", out.len() + 1);
        let label = labels.label(&json!(choice), if p == "host" { "hosts" } else { "stacks" });
        let reason = match s(root, &format!("stack.{p}_reason")) {
            "" => "Not written yet.",
            r => r,
        };
        let needs = if p == "host" { "somewhere to run.".to_string() } else { format!("a {p}.") };
        let heading = if p == "host" { "Hosting".to_string() } else { title(p) };
        out.push(json!({
            "number": number,
            "file": format!("{number}-{p}-{choice}.md"),
            "title": format!("{heading}: {label}"),
            "context": format!("{name} is {} and needs {needs}", article(&platform)),
            "decision": format!("Use {label}."),
            "reason": reason,
        }));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_follow_the_platform() {
        let p = parts(&json!({"platform": "web-app", "server": true, "database": false}));
        assert_eq!((p["client"], p["server"], p["database"]), (true, true, false));
        let api = parts(&json!({"platform": "server", "server": null, "database": true}));
        assert_eq!((api["client"], api["server"], api["database"]), (false, true, true));
    }
}
