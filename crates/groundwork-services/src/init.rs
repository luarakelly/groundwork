//! `groundwork init`: the stages in order, from nothing to a repository whose foundation passes.
//!
//! After each stage the answers are saved in groundwork.yaml and its documents are written, so you
//! can stop anywhere and run `groundwork init` again to continue.

use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use groundwork_contracts::state::STATE_FILE;
use groundwork_contracts::{ProjectState, Prompter};
use groundwork_domain::answers::{Answers, lookup, validate};
use groundwork_domain::catalog::Catalog;
use groundwork_domain::labels::Labels;
use groundwork_domain::stage::Stage;
use groundwork_domain::text::url_encode;
use groundwork_domain::{stage_key, tree};
use serde_json::{Value, json};

use crate::ask::{Asked, Scope, ask_stage};
use crate::catalog::load_catalog;
use crate::merge::{Report, apply};
use crate::plan::{build as build_plan, suggested_paths};
use crate::{CATALOG_VERSION, Ports, context, versions};

#[derive(Debug, Clone, Default)]
pub struct InitOptions {
    /// Answers given up front (an answers file): those stages aren't asked.
    pub answers: Answers,
    pub offline: bool,
    /// Don't run `just check` or touch GitHub (the tests use it).
    pub skip_gate: bool,
}

#[derive(Debug, Default)]
pub struct Outcome {
    pub reports: Vec<(String, Report)>,
    /// The last stage whose gate passed.
    pub reached: String,
    pub finished: bool,
}

pub fn load_state(ports: &Ports) -> Result<Option<ProjectState>> {
    let Some(text) = ports.workspace.read(STATE_FILE) else { return Ok(None) };
    let value = ports.yaml.parse(STATE_FILE, &text)?;
    Ok(Some(serde_json::from_value(value).context("groundwork.yaml")?))
}

pub fn save_state(ports: &Ports, state: &ProjectState) -> Result<()> {
    let body = ports.yaml.write(&serde_json::to_value(state)?)?;
    let header = "# groundwork's record of this project: your answers, the last stage passed, and a hash of each\n\
                  # file groundwork wrote. Change an answer with `groundwork stage <id>`, then `groundwork apply`.\n";
    ports.workspace.write(STATE_FILE, &format!("{header}{body}"))
}

/// Checks the answers given for a stage: every question that applies, with the answers before it.
fn check_given(stage: &Stage, given: &Value, scope_root: &Value) -> Result<()> {
    let mut root = scope_root.clone();
    root[stage_key(&stage.id)] = given.clone();
    root["parts"] = json!(context::parts(&root["options"]));
    for q in &stage.questions {
        if let Some(cond) = &q.when
            && !cond.holds_for(lookup(&root, &cond.answer).unwrap_or(&Value::Null))
        {
            continue;
        }
        let value = given.get(&q.id).cloned().unwrap_or_else(|| q.empty_value());
        validate(stage, q, &value)?;
    }
    Ok(())
}

pub fn init(ports: &Ports, prompter: &mut dyn Prompter, options: &InitOptions) -> Result<Outcome> {
    let catalog = load_catalog(ports.catalog, ports.yaml)?;
    let labels = Labels::from_catalog(&catalog);
    let mut state = load_state(ports)?.unwrap_or_else(|| ProjectState::new(CATALOG_VERSION));
    for (stage, given) in &options.answers {
        state.answers.insert(stage.clone(), given.clone());
    }
    let today = ports.clock.today();
    let done_index = catalog.stages.iter().position(|s| s.id == state.stage);
    let mut outcome = Outcome { reached: state.stage.clone(), ..Default::default() };

    for (index, stage) in catalog.stages.iter().enumerate() {
        let already_passed = done_index.is_some_and(|d| index <= d);
        let scope_root = Scope::new(&catalog, &state.answers).root;

        let mut answer = match state.answers.get(&stage.id) {
            Some(given) => {
                check_given(stage, given, &scope_root)?;
                given.clone()
            }
            None if stage.tree => json!({}),
            None => {
                let mut scope = Scope::new(&catalog, &state.answers);
                let draft = state.drafts.get(&stage.id).cloned();
                match ask_stage(prompter, stage, &mut scope, draft.as_ref())? {
                    Asked::Saved(answer) => {
                        state.drafts.remove(&stage.id);
                        answer
                    }
                    Asked::Stopped(draft) => {
                        state.drafts.insert(stage.id.clone(), draft);
                        save_state(ports, &state)?;
                        prompter.say(&format!(
                            "Your answers to {} are kept. Run groundwork init again to continue from them.",
                            stage.title
                        ));
                        return Ok(outcome);
                    }
                }
            }
        };

        look_up_versions(ports, prompter, &catalog, stage, &mut answer, options.offline, &today);

        if stage.tree && !state.answers.contains_key(&stage.id) {
            answer = edit_tree(ports, prompter, &catalog, &state, &labels, &today)?;
        }
        state.answers.insert(stage.id.clone(), answer);

        let report = write(ports, &catalog, &mut state, &labels, &today)?;
        prompter.say(&format!("{} · {}: {}", stage.number, stage.title, report.summary()));
        if stage.id == "research" && !already_passed {
            say_research_links(prompter, &state.answers[&stage.id]);
        }
        let stop = !report.conflicts.is_empty();
        for c in &report.conflicts {
            prompter.say(&format!("  conflict in {c}: resolve the markers, then run groundwork apply"));
        }
        for k in &report.kept {
            prompter.say(&format!("  {k}: you changed it, so groundwork's version is in {k}.groundwork-new"));
        }
        outcome.reports.push((stage.id.clone(), report));
        if stop {
            save_state(ports, &state)?;
            return Ok(outcome);
        }

        if !already_passed {
            let passed = match stage.gate.check.as_deref() {
                Some("foundation") if options.skip_gate => true,
                Some("foundation") => foundation_gate(ports, prompter, &state, &stage.id)?,
                _ => true,
            };
            // A stage with questions answered its gate at the review; the tree has no review.
            let agreed = passed
                && match &stage.gate.question {
                    Some(question) if stage.tree => prompter.confirm(question, true)?,
                    _ => true,
                };
            if !agreed {
                save_state(ports, &state)?;
                prompter.say(&format!(
                    "Stopped before the gate of {}. Run groundwork init again to continue.",
                    stage.title
                ));
                return Ok(outcome);
            }
            state.stage = stage.id.clone();
        }
        outcome.reached = state.stage.clone();
        save_state(ports, &state)?;
    }
    outcome.finished = true;
    Ok(outcome)
}

/// Where to start finding out each thing research named: a video search and an article search.
fn say_research_links(prompter: &mut dyn Prompter, research: &Value) {
    let unknowns: Vec<&str> = research["unknowns"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    if unknowns.is_empty() {
        return;
    }
    prompter.say("Where to start finding out (also in docs/research.md):");
    for u in unknowns {
        let q = url_encode(u);
        prompter.say(&format!(
            "  · {u}\n      videos:   https://www.youtube.com/results?search_query={q}\n      articles: https://www.google.com/search?q={q}"
        ));
    }
}

/// Research's tools and the Stack stage's pins get their current versions, once.
fn look_up_versions(
    ports: &Ports,
    prompter: &mut dyn Prompter,
    catalog: &Catalog,
    stage: &Stage,
    answer: &mut Value,
    offline: bool,
    today: &str,
) {
    match stage.lookup_versions.as_deref() {
        Some("tools") if answer.get("versions").is_none() => {
            let specs: Vec<String> = answer["tools"]
                .as_array()
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
                .unwrap_or_default();
            if !specs.is_empty() && !offline {
                prompter.say(&format!("Looking up {} versions…", specs.len()));
            }
            answer["versions"] = versions::research(ports.registry, offline, &specs, today);
        }
        Some("stacks") if answer.get("versions").is_none() => {
            let mut stacks = serde_json::Map::new();
            for p in ["client", "server", "database"] {
                stacks.insert(p.into(), answer.get(p).cloned().unwrap_or(Value::Null));
            }
            let chosen = context::chosen_stacks(catalog, &stacks);
            let tools: Vec<_> =
                context::with_included(catalog, &chosen).into_iter().flat_map(|s| s.tools.iter()).collect();
            if !offline {
                prompter.say(&format!("Looking up {} pinned versions…", tools.len()));
            }
            answer["versions"] = versions::pinned(ports.registry, offline, &tools, today);
        }
        _ => {}
    }
}

/// `groundwork stage <id>`: asks one stage again, then writes everything, merging with your edits.
pub fn restage(ports: &Ports, prompter: &mut dyn Prompter, stage_id: &str, offline: bool) -> Result<Report> {
    let catalog = load_catalog(ports.catalog, ports.yaml)?;
    let labels = Labels::from_catalog(&catalog);
    let mut state = load_state(ports)?.ok_or_else(|| anyhow!("no groundwork.yaml here: run groundwork init"))?;
    let stage = catalog.stage(stage_id).ok_or_else(|| {
        anyhow!(
            "no stage {stage_id}: the stages are {}",
            catalog.stages.iter().map(|s| s.id.as_str()).collect::<Vec<_>>().join(", ")
        )
    })?;
    let today = ports.clock.today();
    let mut answer = if stage.tree {
        edit_tree(ports, prompter, &catalog, &state, &labels, &today)?
    } else {
        let mut scope = Scope::new(&catalog, &state.answers);
        let previous = state.answers.get(&stage.id).cloned();
        match ask_stage(prompter, stage, &mut scope, previous.as_ref())? {
            Asked::Saved(answer) => answer,
            Asked::Stopped(_) => {
                prompter.say(&format!("{} is unchanged.", stage.title));
                return Ok(Report::default());
            }
        }
    };
    look_up_versions(ports, prompter, &catalog, stage, &mut answer, offline, &today);
    state.answers.insert(stage.id.clone(), answer);
    let report = write(ports, &catalog, &mut state, &labels, &today)?;
    save_state(ports, &state)?;
    Ok(report)
}

/// `groundwork apply`: writes everything again from groundwork.yaml (after you edit an answer there,
/// or after a new catalog), merging with your edits.
pub fn apply_all(ports: &Ports) -> Result<Report> {
    let catalog = load_catalog(ports.catalog, ports.yaml)?;
    let labels = Labels::from_catalog(&catalog);
    let mut state = load_state(ports)?.ok_or_else(|| anyhow!("no groundwork.yaml here: run groundwork init"))?;
    let today = ports.clock.today();
    let report = write(ports, &catalog, &mut state, &labels, &today)?;
    save_state(ports, &state)?;
    Ok(report)
}

/// Plans every file from the answers so far and writes it, merging with your edits.
pub fn write(
    ports: &Ports,
    catalog: &Catalog,
    state: &mut ProjectState,
    labels: &Labels,
    today: &str,
) -> Result<Report> {
    let ctx = context::build(catalog, &state.answers, today, ports.templates, labels)?;
    let plan = build_plan(ports, catalog, &state.answers, &ctx, labels, true)?;
    let report = apply(ports, &plan, state)?;
    state.catalog = CATALOG_VERSION.to_string();
    Ok(report)
}

/// Stage 8: the suggested tree in your editor; what you remove isn't created, what you add is.
fn edit_tree(
    ports: &Ports,
    prompter: &mut dyn Prompter,
    catalog: &Catalog,
    state: &ProjectState,
    labels: &Labels,
    today: &str,
) -> Result<Value> {
    let ctx = context::build(catalog, &state.answers, today, ports.templates, labels)?;
    let plan = build_plan(ports, catalog, &state.answers, &ctx, labels, false)?;
    let suggested = suggested_paths(&plan);
    let text = format!(
        "# The files groundwork will create. Delete a line to leave a file out, add a line (two spaces\n\
         # per level, a folder ends in /) to add one. Save and close the editor to go on.\n{}\n",
        tree::lines(&suggested).join("\n")
    );
    prompter.say("Opening the tree in your editor…");
    let edited = tree::parse(&ports.editor.edit(&text)?);
    let (removed, added) = tree::diff(&suggested, &edited);
    prompter.say(&format!("{} left out, {} added.", removed.len(), added.len()));
    Ok(json!({"removed": removed, "added": added}))
}

/// Stage 9's gate: `just setup` and `just check` pass, the foundation is committed, and, with a
/// repository named, the first pipeline on GitHub is green.
fn foundation_gate(ports: &Ports, prompter: &mut dyn Prompter, state: &ProjectState, stage: &str) -> Result<bool> {
    let dir = ports.workspace.root();
    let cmd = ports.commands;
    if !ports.workspace.exists(".git") && !cmd.run(dir, "git", &["init", "--initial-branch=main"])? {
        bail!("git init failed");
    }
    for recipe in ["setup", "check"] {
        prompter.say(&format!("Running just {recipe}…"));
        if !cmd.run(dir, "just", &[recipe])? {
            prompter.say(&format!("just {recipe} failed. Fix it, then run groundwork init again."));
            return Ok(false);
        }
    }
    // The commit records this stage as reached, so the tree is clean after a green pipeline. If the
    // push or the pipeline fails, init saves the earlier stage again and git status shows it.
    let reached = ProjectState { stage: stage.to_string(), ..state.clone() };
    save_state(ports, &reached)?;
    if cmd.capture(dir, "git", &["status", "--porcelain"]).is_some_and(|s| !s.trim().is_empty()) {
        cmd.run(dir, "git", &["add", "--all"])?;
        if !cmd.run(dir, "git", &["commit", "--message", "chore: the foundation, from groundwork"])? {
            bail!("git commit failed: is your git user.name and user.email set?");
        }
    }

    let repo = state.answers.get("foundation").and_then(|f| f["github"].as_str()).unwrap_or("").trim().to_string();
    if repo.is_empty() {
        prompter.say("No GitHub repository named: the pipeline runs on your first push.");
        return Ok(true);
    }
    if cmd.capture(dir, "gh", &["repo", "view", &repo, "--json", "name"]).is_none() {
        if !prompter.confirm(&format!("Create the private repository {repo} on GitHub and push main to it?"), true)? {
            return Ok(false);
        }
        if !cmd.run(
            dir,
            "gh",
            &["repo", "create", &repo, "--private", "--source", ".", "--remote", "origin", "--push"],
        )? {
            bail!("gh repo create failed");
        }
    } else {
        if cmd.capture(dir, "git", &["remote", "get-url", "origin"]).is_none() {
            let url = format!("https://github.com/{repo}.git");
            cmd.run(dir, "git", &["remote", "add", "origin", &url])?;
        }
        if !prompter.confirm(&format!("Push main to {repo}?"), true)? {
            return Ok(false);
        }
        if !cmd.run(dir, "git", &["push", "--set-upstream", "origin", "main"])? {
            bail!("git push failed");
        }
    }

    prompter.say("Waiting for the pipeline…");
    let head = cmd.capture(dir, "git", &["rev-parse", "HEAD"]).unwrap_or_default().trim().to_string();
    let mut run_id = None;
    for _ in 0..20 {
        let id = cmd.capture(
            dir,
            "gh",
            &[
                "run",
                "list",
                "--repo",
                &repo,
                "--commit",
                &head,
                "--limit",
                "1",
                "--json",
                "databaseId",
                "--jq",
                ".[0].databaseId",
            ],
        );
        if let Some(id) = id.map(|s| s.trim().to_string()).filter(|s| !s.is_empty() && s != "null") {
            run_id = Some(id);
            break;
        }
        sleep(Duration::from_secs(3));
    }
    let run_id = run_id
        .ok_or_else(|| anyhow!("no pipeline started for {head} on {repo}: is .github/workflows/ci.yml pushed?"))?;
    let green = cmd.run(dir, "gh", &["run", "watch", &run_id, "--repo", &repo, "--exit-status"])?;
    if !green {
        prompter.say(&format!("The pipeline failed: gh run view {run_id} --repo {repo} --log-failed"));
        return Ok(false);
    }
    prompter.say("The pipeline is green.");

    if state.answers.get("foundation").and_then(|f| f["protect_main"].as_bool()).unwrap_or(false) {
        let path = format!("repos/{repo}/branches/main/protection");
        let ok = cmd.run(
            dir,
            "gh",
            &[
                "api",
                "--method",
                "PUT",
                &path,
                "-F",
                "required_status_checks[strict]=true",
                "-f",
                "required_status_checks[contexts][]=Lint, typecheck, test, build",
                "-F",
                "enforce_admins=false",
                "-F",
                "required_pull_request_reviews[required_approving_review_count]=0",
                "-F",
                "restrictions=null",
            ],
        )?;
        prompter.say(if ok {
            "main is protected."
        } else {
            "Protecting main failed: it needs admin rights on the repository."
        });
    }
    Ok(true)
}
