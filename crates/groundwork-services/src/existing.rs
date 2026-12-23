//! A project that already exists: what it has, which stages are missing, and what to do next:
//! add the missing stages, or add, edit or remove a feature.

use anyhow::{Result, anyhow};
use groundwork_contracts::state::BASE_DIR;
use groundwork_contracts::{Prompter, Step, Workspace};
use groundwork_domain::answers::validate;
use groundwork_domain::catalog::Catalog;
use groundwork_domain::features;
use groundwork_domain::labels::Labels;
use groundwork_domain::stage::{Choice, Question, QuestionKind, Stage};
use serde_json::{Map, Value, json};

use crate::ask::{Asked, Scope, ask_stage};
use crate::catalog::load_catalog;
use crate::init::{InitOptions, init, load_state, save_state, write};
use crate::merge::hash;
use crate::{CATALOG_VERSION, Ports, versions};

/// What an existing project has.
#[derive(Debug, Default, PartialEq)]
pub struct Inspection {
    /// Whether groundwork has worked on it (it has groundwork.yaml).
    pub groundwork: bool,
    /// The stages answered, and those still missing, by title.
    pub done: Vec<String>,
    pub missing: Vec<String>,
    /// The technologies its files show.
    pub tech: Vec<String>,
    /// Its features: name and prefix.
    pub features: Vec<(String, String)>,
}

/// A file that names a technology, and the words inside it that name more.
type Marker = (&'static str, &'static str, &'static [(&'static str, &'static str)]);

const MARKERS: &[Marker] = &[
    (
        "package.json",
        "Node.js",
        &[
            ("\"react\"", "React"),
            ("\"vite\"", "Vite"),
            ("\"next\"", "Next.js"),
            ("\"vue\"", "Vue"),
            ("\"svelte\"", "Svelte"),
            ("\"@angular/core\"", "Angular"),
            ("\"typescript\"", "TypeScript"),
            ("\"express\"", "Express"),
            ("\"three\"", "three.js"),
            ("\"tailwindcss\"", "Tailwind CSS"),
            ("\"vitest\"", "Vitest"),
            ("\"jest\"", "Jest"),
            ("\"prisma\"", "Prisma"),
            ("\"pg\"", "PostgreSQL"),
            ("\"better-sqlite3\"", "SQLite"),
        ],
    ),
    (
        "pyproject.toml",
        "Python",
        &[
            ("fastapi", "FastAPI"),
            ("django", "Django"),
            ("flask", "Flask"),
            ("sqlalchemy", "SQLAlchemy"),
            ("psycopg", "PostgreSQL"),
            ("pytest", "pytest"),
        ],
    ),
    ("requirements.txt", "Python", &[("fastapi", "FastAPI"), ("django", "Django"), ("flask", "Flask")]),
    ("Cargo.toml", "Rust", &[("axum", "axum"), ("actix-web", "Actix Web"), ("clap", "clap"), ("sqlx", "SQLx")]),
    ("go.mod", "Go", &[]),
    ("pom.xml", "Java (Maven)", &[]),
    ("build.gradle", "Java or Kotlin (Gradle)", &[]),
    ("build.gradle.kts", "Kotlin (Gradle)", &[]),
    ("Gemfile", "Ruby", &[]),
    ("composer.json", "PHP", &[]),
    ("Dockerfile", "Docker", &[]),
    ("compose.yaml", "Docker Compose", &[]),
    ("docker-compose.yml", "Docker Compose", &[]),
    ("justfile", "just", &[]),
    (".github/workflows", "GitHub Actions", &[]),
];

/// The technologies the project's files show, at its root and in its apps.
pub fn detect(ws: &dyn Workspace, apps: &[String]) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut add = |name: &str| {
        if !found.iter().any(|f| f == name) {
            found.push(name.to_string());
        }
    };
    let bases: Vec<String> = std::iter::once(String::new()).chain(apps.iter().map(|a| format!("apps/{a}/"))).collect();
    for base in &bases {
        for (file, tech, inside) in MARKERS {
            let path = format!("{base}{file}");
            if !ws.exists(&path) {
                continue;
            }
            add(tech);
            let text = ws.read(&path).unwrap_or_default().to_lowercase();
            for (word, name) in *inside {
                if text.contains(word) {
                    add(name);
                }
            }
        }
    }
    found
}

pub fn inspect(ports: &Ports, catalog: &Catalog) -> Result<Inspection> {
    let state = load_state(ports)?;
    let answers = state.as_ref().map(|s| s.answers.clone()).unwrap_or_default();
    let (done, missing): (Vec<&Stage>, Vec<&Stage>) =
        catalog.stages.iter().partition(|s| answers.contains_key(&s.id) || (s.tree && answers.contains_key("stack")));
    let apps: Vec<String> =
        answers.get("idea").and_then(|i| i["app"].as_str()).map(str::to_string).into_iter().collect();
    let features = answers
        .get("use-cases")
        .and_then(|u| u["features"].as_array())
        .into_iter()
        .flatten()
        .map(|f| (f["name"].as_str().unwrap_or("").to_string(), f["prefix"].as_str().unwrap_or("").to_string()))
        .collect();
    Ok(Inspection {
        groundwork: state.is_some(),
        done: done.iter().map(|s| s.title.clone()).collect(),
        missing: missing.iter().map(|s| s.title.clone()).collect(),
        tech: detect(ports.workspace, &apps),
        features,
    })
}

fn report(prompter: &mut dyn Prompter, ins: &Inspection) {
    let list = |v: &[String]| if v.is_empty() { "none".to_string() } else { v.join(", ") };
    prompter.say(&format!("\nWhat {} has", "this project"));
    prompter.say(&format!("  technologies: {}", list(&ins.tech)));
    if ins.groundwork {
        prompter.say(&format!("  stages done:  {}", list(&ins.done)));
        prompter.say(&format!("  missing:      {}", list(&ins.missing)));
        let names: Vec<String> = ins.features.iter().map(|(n, p)| format!("{n} ({p})")).collect();
        prompter.say(&format!("  features:     {}", list(&names)));
    } else {
        prompter.say("  no groundwork.yaml: none of the stages are recorded yet.");
    }
    if !ins.missing.is_empty() {
        prompter.say(&format!("  ! {} stage(s) missing: {}", ins.missing.len(), ins.missing.join(", ")));
    }
}

/// One action on the menu.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Action {
    AddStages,
    SkipStages,
    AddFeature,
    EditFeature,
    RemoveFeature,
    Done,
}

fn menu_question() -> Question {
    Question {
        id: "action".into(),
        kind: QuestionKind::Select,
        message: "What do you want to do?".into(),
        explain: Some(
            "One thing at a time: after each, this menu comes back until you choose Done. Missing stages \
             are asked like a new project's; a feature gets its own scope, use cases and stories."
                .into(),
        ),
        example: Some("Add a new feature: a booking modal on an existing site.".into()),
        ..Default::default()
    }
}

/// Inspects the project, says what it has and what's missing, then does what you choose.
pub fn run(ports: &Ports, prompter: &mut dyn Prompter, options: &InitOptions) -> Result<()> {
    let catalog = load_catalog(ports.catalog, ports.yaml)?;
    let mut skipped_stages = false;
    loop {
        let ins = inspect(ports, &catalog)?;
        report(prompter, &ins);
        let has_features = !ins.features.is_empty();
        let mut actions: Vec<(Action, String)> = Vec::new();
        if !ins.missing.is_empty() && !skipped_stages {
            actions.push((Action::AddStages, format!("Add the missing stages ({})", ins.missing.len())));
            actions.push((Action::SkipStages, "Don't add the missing stages".into()));
        }
        if ins.groundwork && !ins.missing.iter().any(|m| m == "Use cases") {
            actions.push((Action::AddFeature, "Add a new feature".into()));
            if has_features {
                actions.push((Action::EditFeature, "Edit an existing feature".into()));
                actions.push((Action::RemoveFeature, "Remove an existing feature".into()));
            }
        } else {
            prompter.say("  Features can be added once the stages up to Use cases are done.");
        }
        actions.push((Action::Done, "Done".into()));
        let choices: Vec<Choice> =
            actions.iter().map(|(a, label)| Choice { value: format!("{a:?}"), label: label.clone() }).collect();
        let Step::Answer(picked) = prompter.select(&menu_question(), &choices, Some(0), false)? else { continue };
        let action = actions.iter().find(|(a, _)| format!("{a:?}") == picked).map(|(a, _)| *a).unwrap_or(Action::Done);
        match action {
            Action::AddStages => {
                if !ins.groundwork {
                    prompter.say(
                        "Files that already exist are kept: groundwork's version of each goes beside it as \
                         <file>.groundwork-new.",
                    );
                }
                let outcome = init(ports, prompter, options)?;
                if !outcome.finished {
                    prompter.say("Stopped before the last stage: run groundwork init here again to continue.");
                }
            }
            Action::SkipStages => skipped_stages = true,
            Action::AddFeature => add_feature(ports, prompter, &catalog, options.offline)?,
            Action::EditFeature => edit_feature(ports, prompter, &catalog)?,
            Action::RemoveFeature => remove_feature(ports, prompter, &catalog)?,
            Action::Done => return Ok(()),
        }
    }
}

/// The use-case stage cut down to one feature, asked on its own.
fn one_feature_stage(catalog: &Catalog, title: &str) -> Result<Stage> {
    let mut stage = catalog.stage("use-cases").ok_or_else(|| anyhow!("the catalog has no use-cases stage"))?.clone();
    let group = stage.questions.first_mut().ok_or_else(|| anyhow!("the use-cases stage has no questions"))?;
    group.repeat = false;
    group.message = title.to_string();
    stage.title = title.to_string();
    stage.gate.question = Some("Is this the feature, with its use cases?".into());
    Ok(stage)
}

/// Asks one feature (its use cases), checked against the project's other features. `None` if you stop.
fn ask_feature(
    prompter: &mut dyn Prompter,
    catalog: &Catalog,
    answers: &Map<String, Value>,
    index: Option<usize>,
    title: &str,
    mut previous: Option<Value>,
) -> Result<Option<Value>> {
    let stage = one_feature_stage(catalog, title)?;
    let full = catalog.stage("use-cases").ok_or_else(|| anyhow!("no use-cases stage"))?;
    loop {
        let mut scope = Scope::new(catalog, answers);
        let item = match ask_stage(
            prompter,
            &stage,
            &mut scope,
            previous.as_ref().map(|p| json!({"features": p})).as_ref(),
        )? {
            Asked::Saved(v) => v["features"].clone(),
            Asked::Stopped(_) => return Ok(None),
        };
        // The feature's own scope isn't one of the questions: carry it over.
        let mut item = item;
        if let (Some(obj), Some(scope)) = (item.as_object_mut(), previous.as_ref().and_then(|p| p.get("scope")))
            && !scope.is_null()
        {
            obj.insert("scope".into(), scope.clone());
        }
        let mut use_cases = answers.get("use-cases").cloned().unwrap_or_else(|| json!({"features": []}));
        let list = use_cases["features"].as_array_mut().ok_or_else(|| anyhow!("use-cases has no features"))?;
        match index {
            Some(i) => list[i] = item.clone(),
            None => list.push(item.clone()),
        }
        let problem = validate(full, &full.questions[0], &use_cases["features"])
            .err()
            .map(|e| e.to_string())
            .or_else(|| features::derive(&use_cases, &json!({}), &[]).err().map(|e| e.to_string()));
        match problem {
            None => return Ok(Some(use_cases)),
            Some(p) => {
                prompter.say(&format!("  ✗ {p}. Change it:"));
                previous = Some(item);
            }
        }
    }
}

/// The stories of the feature with `prefix`, asked with `previous` filled in. `None` if you stop.
fn ask_stories(
    prompter: &mut dyn Prompter,
    catalog: &Catalog,
    answers: &Map<String, Value>,
    previous: Vec<Value>,
) -> Result<Option<Vec<Value>>> {
    let Some(stage) = catalog.stage("user-stories") else { return Ok(Some(vec![])) };
    let mut scope = Scope::new(catalog, answers);
    let previous = (!previous.is_empty()).then(|| json!({"stories": previous}));
    Ok(match ask_stage(prompter, stage, &mut scope, previous.as_ref())? {
        Asked::Saved(v) => Some(v["stories"].as_array().cloned().unwrap_or_default()),
        Asked::Stopped(_) => None,
    })
}

/// Whether a story or an MVP id belongs to the feature with `prefix`: UC-B2, US-B2.
fn belongs(id: &str, prefix: &str) -> bool {
    ["UC-", "US-"].iter().any(|kind| {
        id.strip_prefix(kind)
            .and_then(|rest| rest.strip_prefix(prefix))
            .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
    })
}

fn stories_without(answers: &Map<String, Value>, prefix: &str) -> (Vec<Value>, Vec<Value>) {
    answers
        .get("user-stories")
        .and_then(|s| s["stories"].as_array())
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .partition(|s| !belongs(s["use_case"].as_str().unwrap_or(""), prefix))
}

fn save(
    ports: &Ports,
    prompter: &mut dyn Prompter,
    catalog: &Catalog,
    state: &mut groundwork_contracts::ProjectState,
) -> Result<()> {
    let labels = Labels::from_catalog(catalog);
    let today = ports.clock.today();
    let report = write(ports, catalog, state, &labels, &today)?;
    save_state(ports, state)?;
    prompter.say(&format!("Saved: {}", report.summary()));
    Ok(())
}

fn add_feature(ports: &Ports, prompter: &mut dyn Prompter, catalog: &Catalog, offline: bool) -> Result<()> {
    let mut state = load_state(ports)?.ok_or_else(|| anyhow!("no groundwork.yaml"))?;
    let today = ports.clock.today();
    let feature_scope = match &catalog.feature {
        Some(stage) => {
            let mut scope = Scope::new(catalog, &state.answers);
            match ask_stage(prompter, stage, &mut scope, None)? {
                Asked::Saved(mut v) => {
                    let specs: Vec<String> = v["tools"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect();
                    v["versions"] = versions::research(ports.registry, offline, &specs, &today);
                    v
                }
                Asked::Stopped(_) => return Ok(()),
            }
        }
        None => Value::Null,
    };
    let previous = Some(json!({"scope": feature_scope}));
    let Some(use_cases) = ask_feature(prompter, catalog, &state.answers, None, "The new feature", previous)? else {
        return Ok(());
    };
    let mut answers = state.answers.clone();
    answers.insert("use-cases".into(), use_cases);
    if answers.contains_key("user-stories") {
        let Some(new) = ask_stories(prompter, catalog, &answers, vec![])? else { return Ok(()) };
        let (mut all, _) = stories_without(&answers, "\u{0}");
        all.extend(new);
        answers.insert("user-stories".into(), json!({"stories": all}));
    }
    state.answers = answers;
    save(ports, prompter, catalog, &mut state)
}

/// Which feature, by name; its index in the use cases.
fn pick_feature(prompter: &mut dyn Prompter, answers: &Map<String, Value>, message: &str) -> Result<Option<usize>> {
    let list = answers.get("use-cases").and_then(|u| u["features"].as_array()).cloned().unwrap_or_default();
    let choices: Vec<Choice> = list
        .iter()
        .enumerate()
        .map(|(i, f)| Choice {
            value: i.to_string(),
            label: format!("{} ({})", f["name"].as_str().unwrap_or(""), f["prefix"].as_str().unwrap_or("")),
        })
        .collect();
    let q =
        Question { id: "feature".into(), kind: QuestionKind::Select, message: message.into(), ..Default::default() };
    Ok(match prompter.select(&q, &choices, Some(0), true)? {
        Step::Answer(i) => i.parse().ok(),
        Step::Back => None,
    })
}

fn edit_feature(ports: &Ports, prompter: &mut dyn Prompter, catalog: &Catalog) -> Result<()> {
    let mut state = load_state(ports)?.ok_or_else(|| anyhow!("no groundwork.yaml"))?;
    let Some(i) = pick_feature(prompter, &state.answers, "Which feature?")? else { return Ok(()) };
    let item = state.answers["use-cases"]["features"][i].clone();
    let prefix = item["prefix"].as_str().unwrap_or("").to_string();
    let Some(use_cases) = ask_feature(prompter, catalog, &state.answers, Some(i), "The feature", Some(item))? else {
        return Ok(());
    };
    let mut answers = state.answers.clone();
    answers.insert("use-cases".into(), use_cases);
    if answers.contains_key("user-stories") {
        let (mut others, own) = stories_without(&answers, &prefix);
        let Some(edited) = ask_stories(prompter, catalog, &answers, own)? else { return Ok(()) };
        others.extend(edited);
        answers.insert("user-stories".into(), json!({"stories": others}));
    }
    state.answers = answers;
    save(ports, prompter, catalog, &mut state)
}

fn remove_feature(ports: &Ports, prompter: &mut dyn Prompter, catalog: &Catalog) -> Result<()> {
    let mut state = load_state(ports)?.ok_or_else(|| anyhow!("no groundwork.yaml"))?;
    let Some(i) = pick_feature(prompter, &state.answers, "Which feature do you want to remove?")? else {
        return Ok(());
    };
    let item = state.answers["use-cases"]["features"][i].clone();
    let name = item["name"].as_str().unwrap_or("").to_string();
    let prefix = item["prefix"].as_str().unwrap_or("").to_string();
    let slug = item["slug"].as_str().unwrap_or("").to_string();
    let (kept, own) = stories_without(&state.answers, &prefix);
    if !prompter.confirm(
        &format!(
            "Remove {name}, its use cases and its {} stories? Its documents are deleted unless you changed them.",
            own.len()
        ),
        false,
    )? {
        return Ok(());
    }
    if let Some(list) = state.answers.get_mut("use-cases").and_then(|u| u["features"].as_array_mut()) {
        list.remove(i);
    }
    if state.answers.contains_key("user-stories") {
        state.answers.insert("user-stories".into(), json!({"stories": kept}));
    }
    if let Some(mvp) = state.answers.get_mut("mvp-pages").and_then(|m| m["mvp"].as_array_mut()) {
        mvp.retain(|id| !belongs(id.as_str().unwrap_or(""), &prefix));
    }
    // Its documents: deleted when they're still as groundwork wrote them, kept when you changed them.
    let app = state.answers.get("idea").and_then(|i| i["app"].as_str()).unwrap_or("app").to_string();
    let folder = format!("apps/{app}/docs/features/{slug}/");
    let theirs: Vec<(String, String)> =
        state.files.iter().filter(|(p, _)| p.starts_with(&folder)).map(|(p, h)| (p.clone(), h.clone())).collect();
    for (path, recorded) in theirs {
        let untouched = ports.workspace.read(&path).is_none_or(|text| hash(&text) == recorded);
        if untouched {
            ports.workspace.remove(&path)?;
            ports.workspace.remove(&format!("{BASE_DIR}/{path}"))?;
            state.files.remove(&path);
        } else {
            prompter.say(&format!("  kept {path}: you changed it"));
        }
    }
    state.catalog = CATALOG_VERSION.to_string();
    save(ports, prompter, catalog, &mut state)
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::collections::BTreeMap;
    use std::path::Path;

    struct Files(BTreeMap<&'static str, &'static str>);

    impl Workspace for Files {
        fn root(&self) -> &Path {
            Path::new(".")
        }
        fn read(&self, rel: &str) -> Option<String> {
            self.0.get(rel).map(|t| t.to_string())
        }
        fn write(&self, _: &str, _: &str) -> Result<()> {
            Ok(())
        }
        fn exists(&self, rel: &str) -> bool {
            self.0.keys().any(|k| *k == rel || k.starts_with(&format!("{rel}/")))
        }
        fn remove(&self, _: &str) -> Result<()> {
            Ok(())
        }
    }

    #[test]
    fn the_files_name_the_technologies() {
        let ws = Files(BTreeMap::from([
            (
                "package.json",
                r#"{"devDependencies": {"vite": "7", "typescript": "5"}, "dependencies": {"react": "19"}}"#,
            ),
            (".github/workflows/ci.yml", "on: push"),
            ("apps/api/pyproject.toml", "dependencies = [\"fastapi\"]"),
        ]));
        assert_eq!(
            detect(&ws, &["api".into()]),
            ["Node.js", "React", "Vite", "TypeScript", "GitHub Actions", "Python", "FastAPI"]
        );
        assert!(detect(&Files(BTreeMap::new()), &[]).is_empty());
    }

    #[test]
    fn ids_belong_to_their_feature() {
        assert!(belongs("UC-B2", "B"));
        assert!(belongs("US-B12", "B"));
        assert!(!belongs("UC-BA1", "B"));
        assert!(!belongs("UC-A1", "B"));
        assert!(!belongs("UC-B", "B"));
    }
}
