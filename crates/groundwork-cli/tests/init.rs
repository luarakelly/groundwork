//! `groundwork init` from Twinora Lab's answers, on the real file system in a temporary folder.
//! Only the prompts are replaced: the answers file stands in for the terminal.

use std::fs;
use std::path::{Path, PathBuf};

use assert_cmd::Command;
use predicates::boolean::PredicateBooleanExt;
use predicates::str::contains;

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/answers/twinora.yaml")
}

fn groundwork(dir: &Path) -> Command {
    let mut cmd = Command::cargo_bin("groundwork").unwrap();
    cmd.current_dir(dir)
        .env("GROUNDWORK_TODAY", "2026-12-22")
        // No catalog folder of yours: only the built-in one.
        .env("GROUNDWORK_CATALOG", dir.join("no-catalog-here"))
        .arg("--offline");
    cmd
}

fn init(dir: &Path) {
    groundwork(dir)
        .args(["init", ".", "--skip-gate", "--answers"])
        .arg(fixture())
        .assert()
        .success()
        .stdout(contains("Done: every stage passed"));
}

fn read(dir: &Path, rel: &str) -> String {
    fs::read_to_string(dir.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

#[test]
fn init_writes_the_documents_and_the_tree() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    init(dir);

    for rel in [
        "README.md",
        "docs/scope.md",
        "docs/idea.md",
        "docs/research.md",
        "docs/mvp.md",
        "docs/pages/areas.md",
        "docs/architecture.md",
        "docs/tech-stack.md",
        "docs/adr/0001-client-react-vite-ts.md",
        "docs/adr/0004-host-render.md",
        "docs/filesystem.md",
        "apps/lab/docs/README.md",
        "apps/lab/docs/features/areas/use-cases.md",
        "apps/lab/docs/features/areas/user-stories.md",
        "justfile",
        ".github/workflows/ci.yml",
        "infra/docker/lab.Dockerfile",
        "render.yaml",
        "apps/lab/src/server/lab/main.py",
        "apps/lab/src/server/lab/adapters/outbound/db/sqlite/migrator.py",
        "apps/lab/src/client/app/main.tsx",
        "apps/lab/lab_contracts/openapi.yaml",
        "groundwork.yaml",
    ] {
        assert!(dir.join(rel).is_file(), "{rel} is missing");
    }

    let use_cases = read(dir, "apps/lab/docs/features/areas/use-cases.md");
    assert!(use_cases.contains("subgraph areas[\"Twinora Lab: Areas\"]"));
    assert!(use_cases.contains("UC2 -. «extend» .-> UC1"));
    assert!(use_cases.contains("| UC-A4 | Process capture | Processing worker | a queued job |"));

    let stories = read(dir, "apps/lab/docs/features/areas/user-stories.md");
    assert!(stories.contains("## US-A4 Understand and recover from a failure (S) · UC-A4"));
    assert!(stories.contains("As an engineer, I want to upload the scan of the room"));

    let research = read(dir, "docs/research.md");
    assert!(research.contains("| react | npm | ? | not checked (offline) |"));

    let justfile = read(dir, "justfile");
    assert!(justfile.contains("check: contracts lint typecheck test build"));
    assert!(justfile.contains("uv run pytest apps/lab/tests/server"));

    let state = read(dir, "groundwork.yaml");
    assert!(state.contains("stage: foundation"));
    assert!(dir.join(".groundwork/base/justfile").is_file());
}

#[test]
fn running_it_again_changes_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    init(tmp.path());
    groundwork(tmp.path())
        .arg("apply")
        .assert()
        .success()
        .stdout(contains("unchanged"))
        .stdout(contains("created").not());
}

#[test]
fn your_edits_survive_a_new_version() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    init(dir);

    // You add a note to a document groundwork wrote.
    let rel = "docs/idea.md";
    let mine = read(dir, rel).replace("## The core actions", "My note.\n\n## The core actions");
    fs::write(dir.join(rel), &mine).unwrap();

    // groundwork's version changes elsewhere in the file: an answer changes in groundwork.yaml.
    let state = read(dir, "groundwork.yaml").replace("- authentication", "- authentication, for now");
    fs::write(dir.join("groundwork.yaml"), state).unwrap();
    groundwork(dir).arg("apply").assert().success().stdout(contains("merged with your edits"));

    let merged = read(dir, rel);
    assert!(merged.contains("My note."));
    assert!(merged.contains("- authentication, for now"));

    groundwork(dir).arg("status").assert().success().stdout(contains("changed by you: docs/idea.md"));
}

#[test]
fn a_missing_answer_is_named() {
    let tmp = tempfile::tempdir().unwrap();
    let answers = tmp.path().join("answers.yaml");
    fs::write(
        &answers,
        "groundwork: 1\nanswers:\n  scope:\n    complexity: landing\n    size: small\n    kind: frontend\n",
    )
    .unwrap();
    groundwork(tmp.path())
        .args(["init", "project", "--skip-gate", "--answers"])
        .arg(&answers)
        .assert()
        .failure()
        .stderr(contains("scope.users"));
}

/// Twinora's answers with another database: `scope` is the scope's answer, `stack` the stack's.
fn init_with_database(dir: &Path, scope: &str, stack: &str) {
    let text = fs::read_to_string(fixture()).unwrap();
    let at = text.find("  stack:\n").unwrap();
    let (head, tail) = text.split_at(at);
    let answers = head.replacen("    database: sqlite\n", &format!("    database: {scope}\n"), 1)
        + &tail.replacen("    database: sqlite\n", &format!("    database: {stack}\n"), 1);
    let file = dir.join("answers.yaml");
    fs::write(&file, answers).unwrap();
    groundwork(dir).args(["init", "project", "--skip-gate", "--answers"]).arg(&file).assert().success();
}

#[test]
fn postgres_brings_its_adapter_its_database_and_its_ci_service() {
    let tmp = tempfile::tempdir().unwrap();
    init_with_database(tmp.path(), "postgres", "postgres");
    let dir = tmp.path().join("project");
    let db = "apps/lab/src/server/lab/adapters/outbound/db";
    for rel in [
        &format!("{db}/postgres/migrator.py"),
        &format!("{db}/postgres/migrations/0001_init.sql"),
        "apps/lab/tests/server/test_postgres_migrator.py",
        "infra/docker/compose.yaml",
    ] {
        assert!(dir.join(rel).is_file(), "{rel} is missing");
    }
    assert!(!dir.join(format!("{db}/sqlite")).exists(), "no SQLite adapter without SQLite");
    assert!(read(&dir, "apps/lab/pyproject.toml").contains("\"psycopg[binary]>="));
    assert!(read(&dir, ".github/workflows/ci.yml").contains("image: postgres:19"));
    assert!(read(&dir, "justfile").contains("db-up:"));
    assert!(read(&dir, "render.yaml").contains("fromDatabase:"));
    assert!(!read(&dir, "infra/docker/lab.Dockerfile").contains("VOLUME"));
}

#[test]
fn both_databases_bring_both_adapters_and_choose_by_url() {
    let tmp = tempfile::tempdir().unwrap();
    init_with_database(tmp.path(), "both", "postgres-sqlite");
    let dir = tmp.path().join("project");
    let db = "apps/lab/src/server/lab/adapters/outbound/db";
    for rel in
        [&format!("{db}/postgres/migrator.py"), &format!("{db}/sqlite/migrator.py"), &format!("{db}/database.py")]
    {
        assert!(dir.join(rel).is_file(), "{rel} is missing");
    }
    assert!(read(&dir, "apps/lab/src/server/lab/dependencies/container.py").contains("open_database"));
    // One set of migrations, PostgreSQL's: SQLite runs the same files.
    assert!(!dir.join(format!("{db}/sqlite/migrations")).exists(), "SQLite has no migrations of its own");
    assert!(read(&dir, &format!("{db}/sqlite/migrator.py")).contains("postgres.migrator import MIGRATIONS_DIR"));
    assert!(read(&dir, ".env.example").contains("DATABASE_URL=sqlite:///data/db/lab.db"));
    assert!(read(&dir, "justfile").contains("lab.adapters.outbound.db.database"));
}
