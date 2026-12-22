//! groundwork's command line: the driving adapter, and the composition root that wires each port
//! to its adapter.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, anyhow};
use clap::{Parser, Subcommand};
use groundwork_adapters::catalog::LayeredCatalog;
use groundwork_adapters::clock::{FixedClock, SystemClock};
use groundwork_adapters::commands::Processes;
use groundwork_adapters::editor::SystemEditor;
use groundwork_adapters::prompt::{Terminal, Unattended};
use groundwork_adapters::registry::{Http, Offline};
use groundwork_adapters::templates::Minijinja;
use groundwork_adapters::workspace::Folder;
use groundwork_adapters::yaml::Saphyr;
use groundwork_contracts::{Clock, Prompter, Registry, Step, Yaml};
use groundwork_domain::stage::{Choice, Question, QuestionKind};
use groundwork_services::init::{InitOptions, apply_all, init, restage};
use groundwork_services::{Ports, catalog::load_catalog, doctor, existing, status, versions};

#[derive(Parser)]
#[command(
    name = "groundwork",
    version,
    about = "Plan a project in stages, then generate its documents, file tree and foundation."
)]
struct Cli {
    /// Your catalog folder, over the built-in one (default: GROUNDWORK_CATALOG, then <config dir>/groundwork/catalog).
    #[arg(long, global = true)]
    catalog: Option<PathBuf>,

    /// Look nothing up on the registries: versions are written as "not checked".
    #[arg(long, global = true)]
    offline: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run the stages, from nothing to a repository whose foundation passes. Run it again to continue.
    Init {
        /// The project folder (created if needed).
        #[arg(default_value = ".")]
        dir: PathBuf,
        /// Answer from a file instead of the terminal (see fixtures/answers/).
        #[arg(long)]
        answers: Option<PathBuf>,
        /// Don't run just check or touch GitHub at the Foundation gate.
        #[arg(long)]
        skip_gate: bool,
    },
    /// Change a stage of a project: your answers are filled in, you change what's wrong at the
    /// review, and its documents are written again, merging with your edits.
    Stage {
        /// The stage: scope, idea, research, use-cases, user-stories, mvp-pages, options, stack, file-system, foundation.
        id: String,
        /// The project's folder.
        #[arg(default_value = ".")]
        dir: PathBuf,
    },
    /// Write every file again from groundwork.yaml, merging with your edits.
    Apply {
        /// The project's folder.
        #[arg(default_value = ".")]
        dir: PathBuf,
    },
    /// Where the stages are, and which of groundwork's files you've changed.
    Status {
        /// The project's folder.
        #[arg(default_value = ".")]
        dir: PathBuf,
    },
    /// Check the tools groundwork runs, and where its catalog comes from.
    Doctor,
    /// Look up the current version of tools: npm:react, pypi:fastapi, crates:clap, github:astral-sh/uv.
    Versions {
        #[arg(required = true)]
        tools: Vec<String>,
    },
    /// The catalog itself.
    Catalog {
        #[command(subcommand)]
        command: CatalogCommand,
    },
}

#[derive(Subcommand)]
enum CatalogCommand {
    /// Compare every pinned version in the catalog with its registry.
    Outdated,
}

/// A folder with files in it is an existing project. An empty or new one asks: a brand-new project
/// there, or an existing one somewhere else (its path, then)?
fn new_or_existing(dir: &Path) -> Result<(PathBuf, bool)> {
    let has_files = |d: &Path| std::fs::read_dir(d).is_ok_and(|mut entries| entries.next().is_some());
    if has_files(dir) {
        return Ok((dir.to_path_buf(), true));
    }
    let mut terminal = Terminal::new();
    let kind = Question {
        id: "start".into(),
        kind: QuestionKind::Select,
        message: "Is this a brand-new project, or one that already exists?".into(),
        explain: Some(
            "A brand-new project starts from the scope. An existing one is looked at first: its \
             technologies and the stages it's missing, then you choose what to add."
                .into(),
        ),
        example: Some("An existing project: a site that's live, now getting online booking.".into()),
        ..Default::default()
    };
    let choices = [
        Choice { value: "new".into(), label: format!("A brand-new project, in {}", dir.display()) },
        Choice { value: "existing".into(), label: "A project that already exists".into() },
    ];
    let Step::Answer(start) = terminal.select(&kind, &choices, Some(0), false)? else { unreachable!() };
    if start == "new" {
        std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        return Ok((dir.to_path_buf(), false));
    }
    let path = Question {
        id: "path".into(),
        kind: QuestionKind::Text,
        message: "The project's folder".into(),
        explain: Some("Its path, absolute or from here. Nothing in it is changed until you choose to.".into()),
        example: Some("C:/Users/me/projects/my-site, or ../my-site".into()),
        ..Default::default()
    };
    let is_folder = |p: &str| (!Path::new(p.trim()).is_dir()).then(|| format!("{} isn't a folder", p.trim()));
    let Step::Answer(answer) = terminal.text(&path, None, &is_folder, false)? else { unreachable!() };
    Ok((PathBuf::from(answer.trim()), true))
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode> {
    let mut existing = false;
    let dir = match &cli.command {
        Command::Init { dir, answers: None, .. } => {
            let (dir, is_existing) = new_or_existing(dir)?;
            existing = is_existing;
            dir
        }
        Command::Init { dir, .. } => {
            std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
            dir.clone()
        }
        Command::Stage { dir, .. } | Command::Apply { dir } | Command::Status { dir } => {
            if !dir.join("groundwork.yaml").is_file() {
                return Err(anyhow!(
                    "{} has no groundwork.yaml: give the project's folder, or run groundwork init there",
                    dir.display()
                ));
            }
            dir.clone()
        }
        _ => PathBuf::from("."),
    };

    let catalog = LayeredCatalog::new(LayeredCatalog::default_overlay(cli.catalog.clone()));
    let workspace = Folder::new(dir);
    let http;
    let registry: &dyn Registry = if cli.offline {
        &Offline
    } else {
        http = Http::new();
        &http
    };
    let clock: Box<dyn Clock> = match std::env::var("GROUNDWORK_TODAY") {
        Ok(day) => Box::new(FixedClock(day)),
        Err(_) => Box::new(SystemClock),
    };
    let ports = Ports {
        catalog: &catalog,
        workspace: &workspace,
        templates: &Minijinja,
        yaml: &Saphyr,
        registry,
        commands: &Processes,
        editor: &SystemEditor,
        clock: clock.as_ref(),
    };

    match cli.command {
        Command::Init { answers, skip_gate, .. } => {
            let mut options = InitOptions { offline: cli.offline, skip_gate, ..Default::default() };
            let mut terminal = Terminal::new();
            let mut unattended = Unattended { quiet: false };
            let prompter: &mut dyn Prompter = match &answers {
                Some(path) => {
                    let text = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
                    let value = Saphyr.parse(&path.display().to_string(), &text)?;
                    options.answers = value
                        .get("answers")
                        .and_then(|a| a.as_object())
                        .cloned()
                        .ok_or_else(|| anyhow!("{}: no answers: section", path.display()))?;
                    &mut unattended
                }
                None => &mut terminal,
            };
            if existing {
                existing::run(&ports, prompter, &options)?;
                return Ok(ExitCode::SUCCESS);
            }
            let outcome = init(&ports, prompter, &options)?;
            if outcome.finished {
                println!("\nDone: every stage passed. Next: the feature loop, one slice at a time.");
            } else {
                println!(
                    "\nStopped after {}. Run groundwork init again to continue.",
                    if outcome.reached.is_empty() { "no stage" } else { &outcome.reached }
                );
            }
            Ok(if outcome.finished { ExitCode::SUCCESS } else { ExitCode::from(2) })
        }
        Command::Stage { id, .. } => {
            let report = restage(&ports, &mut Terminal::new(), &id, cli.offline)?;
            print_conflicts(&report);
            println!("{}", report.summary());
            Ok(ExitCode::SUCCESS)
        }
        Command::Apply { .. } => {
            let report = apply_all(&ports)?;
            print_conflicts(&report);
            println!("{}", report.summary());
            Ok(if report.conflicts.is_empty() { ExitCode::SUCCESS } else { ExitCode::from(2) })
        }
        Command::Status { .. } => {
            let s = status::status(&ports)?;
            for line in &s.stages {
                println!("{:>2} · {:<16} {}", line.number, line.title, line.status);
            }
            for c in &s.changed {
                println!("changed by you: {c}");
            }
            for m in &s.missing {
                println!("missing: {m}");
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Doctor => {
            let (checks, catalog, warnings) = doctor::doctor(&ports);
            let mut ok = true;
            for c in &checks {
                match &c.found {
                    Some(v) => println!("✓ {:<7} {v}", c.tool),
                    None if c.required => {
                        ok = false;
                        println!("✗ {:<7} missing: needed for {}", c.tool, c.needed_for);
                    }
                    None => println!("○ {:<7} not found: only for {}", c.tool, c.needed_for),
                }
            }
            println!("catalog: {catalog}");
            for w in &warnings {
                println!("! {w}");
            }
            if let Err(e) = load_catalog(&catalog_store(&cli.catalog), &Saphyr) {
                ok = false;
                println!("✗ the catalog doesn't load: {e:#}");
            }
            Ok(if ok { ExitCode::SUCCESS } else { ExitCode::FAILURE })
        }
        Command::Versions { tools } => {
            let today = ports.clock.today();
            for spec in &tools {
                let (reg, name) = versions::split(spec);
                let (version, checked) = versions::check(registry, cli.offline, &reg, &name, &today);
                println!("{name:<32} {reg:<10} {:<14} {checked}", version.unwrap_or_else(|| "?".into()));
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Catalog { command: CatalogCommand::Outdated } => {
            if cli.offline {
                return Err(anyhow!("catalog outdated looks every pin up: drop --offline"));
            }
            let catalog = load_catalog(&catalog_store(&cli.catalog), &Saphyr)?;
            let (outdated, failed) = versions::outdated(registry, &catalog);
            for o in &outdated {
                let hold = o.hold.as_deref().map(|h| format!(" (held at {h})")).unwrap_or_default();
                println!("{:<20} {:<32} {:<14} → {}{hold}", o.entry, o.tool, o.pinned, o.latest);
            }
            for f in &failed {
                println!("not checked: {f}");
            }
            if outdated.is_empty() && failed.is_empty() {
                println!("Every pin is the latest version.");
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn catalog_store(flag: &Option<PathBuf>) -> LayeredCatalog {
    LayeredCatalog::new(LayeredCatalog::default_overlay(flag.clone()))
}

fn print_conflicts(report: &groundwork_services::merge::Report) {
    for c in &report.conflicts {
        println!("conflict in {c}: resolve the markers, then run groundwork apply");
    }
    for k in &report.kept {
        println!("{k}: you changed it, so groundwork's version is in {k}.groundwork-new");
    }
}
