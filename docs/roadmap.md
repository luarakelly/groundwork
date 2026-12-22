# Roadmap: building groundwork step by step

groundwork is built the way it will tell you to build: foundation first, then one vertical slice
at a time. Each milestone ends with something that works end to end and that you can use.

```mermaid
flowchart LR
  M0["M0 · Plan"] --> M1["M1 · Foundation"] --> M2["M2 · Questions"] --> M3["M3 · Documents"]
  M3 --> M4["M4 · File system"] --> M5["M5 · Stack catalog"] --> M6["M6 · Foundation and CI/CD"]
  M6 --> M7["M7 · Feature loop"] --> M8["M8 · Learning"] --> M9["M9 · VS Code"]
```

## Where it stands

*Updated 2026-12-22.*

| Part | State | How it was checked |
|---|---|---|
| The catalog: stages 0–9, document templates, the foundation, the FastAPI, SQLite, PostgreSQL and React + Vite + TypeScript stacks, four hosts | written | A Python model of the engine rendered the catalog from [Twinora's answers](../fixtures/answers/twinora.yaml). `just setup` and `just check` passed on four generated projects: client + server + database, client only, server only, and a static site on GitHub Pages. The Docker image of the first one built, and its server answered `/api/v1/health` and served the page. PostgreSQL, and PostgreSQL with SQLite in tests, were checked the same way on 2026-12-23: Twinora generated with each passed `just setup` and `just check` against a real PostgreSQL 19, none of its tests skipped; `just db-up` and `just db-migrate` ran, and the server answered `/api/v1/health` from the database. |
| The Rust program: five crates, `init`, `stage`, `apply`, `status`, `doctor`, `versions`, `catalog outdated` | builds | `just check` passes on Windows and on Linux and Windows in CI: `cargo fmt`, `clippy -D warnings`, 58 unit tests, 6 end-to-end tests of `init` and 2 tests of the suggestions against the real catalog. The Docker job builds the release binary and runs `init` on Twinora's answers. |
| A green pipeline for a generated project | done | `groundwork init` ran every stage from [Twinora's answers](../fixtures/answers/twinora.yaml) and its foundation gate end to end: `just setup`, `just check`, the commit, a new private GitHub repository, the push, and a green first pipeline (lint, typecheck, test, build, and the Docker image). |
| Releases with cargo-dist, JSON Schemas, act | not yet | |

Next: releases with cargo-dist, so groundwork installs without Rust; then JSON Schemas for the
catalog files.

## M0 · Plan (this repository today)

- [x] The idea, what it achieves, and how it works: [README](../README.md)
- [x] The architecture standard every project follows: [architecture-standard.md](architecture-standard.md)
- [x] This roadmap
- [x] Use cases and user stories for groundwork itself, one folder per feature:
  [docs/features](features/README.md). Each feature's other three documents come with its slices.
- [ ] Decision records: Rust, the catalog format, the template engine

**The MVP:** milestones M1 to M4, plus Twinora's stack (a React + Vite + TypeScript client, a
FastAPI server, SQLite) through M5 and M6. It's done when `groundwork init` takes a new
project from nothing to a repository with its documents and file tree, `just check` passing and a
green pipeline on GitHub.

**Done when:** the plan is reviewed, and the MVP is agreed.

## M1 · Foundation

Set up the tool itself on the standard: a Cargo workspace with one crate per layer.

| Crate | Layer | Holds |
|---|---|---|
| `groundwork-domain` | domain | stages, questions, answers, project state, catalog entries, and the rules between them |
| `groundwork-contracts` | contracts and ports | the schemas for `groundwork.yaml` and the catalog files; the port traits (prompt, file system, templates, catalog store, clock) |
| `groundwork-services` | services | run a stage, render a document, suggest a tree, apply a tree, learn an example |
| `groundwork-adapters` | driven adapters | terminal prompts, file system, template engine, YAML store, git |
| `groundwork-cli` | driving adapter and composition root | the commands, wiring each port to its adapter |

The libraries, with the versions checked on 2026-12-22 (check them again when M1 starts):

| For | Library |
|---|---|
| commands | `clap` 4.6 |
| prompts: choices, text, yes/no, opening your editor | `inquire` 0.9 |
| templates | `minijinja` 3.1 |
| YAML | `serde-saphyr` 3.1 (`serde_yaml` is deprecated, and its fork `serde_yml` is unmaintained) |
| schemas for `groundwork.yaml` and the catalog | `schemars` 1.2 |
| the default catalog, built into the program | `rust-embed` 8.14 |
| your catalog folder on each operating system | `etcetera` 0.11 |
| looking up versions on npm, PyPI, crates.io and GitHub | `ureq` 3.6 |
| tests | `insta` 1.49 (snapshots), `assert_cmd` 2.2, `tempfile` 3.27 |
| releases from tags | `cargo-dist` 0.34 |
| the repo's own tooling | `just` 1.60, rustfmt, clippy, cargo-nextest, cargo-deny, `act` 0.2.99 |

git, gh, just, Docker and act are run as commands, behind ports, not used as libraries.

- Formatter, linter, tests and build all pass on the empty workspace.
- A `justfile` with the standard recipes. `just check` runs them all.
- A GitHub Actions workflow that calls `just check` on every push, and that runs locally with act.
- A Dockerfile in `infra/docker/` that builds the tool, so it's tested the way it ships.
- Releases built from git tags with cargo-dist, with installers for Windows, macOS and Linux.
- Tests use the real file system, in temporary folders. Only the prompts are replaced: an answers
  file stands in for the terminal, so stages can be tested without one.
- `groundwork doctor` checks that git, gh, just, Docker and act are installed.

**Done when:** `groundwork --help` and `groundwork doctor` run, and CI is green.

## M2 · Questions

A question engine driven by YAML files, not code.

- Question types: one choice, several choices, text, number, yes/no, and "open my editor".
- A question can depend on an earlier answer (for example, server questions appear only if the
  project has a server).
- The question files use aegent's format: a choice with options and a recommended one, or text.
- Answers come from the terminal or from an answers file (`groundwork init --answers <file>`). A
  JSON mode for the VS Code extension uses the same questions (M9).
- `groundwork.yaml` and the question files have a JSON Schema, so VS Code checks and autocompletes
  them.
- Answers are saved in `groundwork.yaml` after each stage. `groundwork status` shows where you are.
- Stages run in order, and you can re-run any of them.
- Each stage ends with its gate question, and the next stage won't start until you answer yes.
  The gates groundwork can check itself (Foundation, and each slice) are checked in M6 and M7.
- The first stages: **0 · Scope**, **1 · Idea** and **2 · Research**.
- Idea also asks for the scope rule, the one sentence every feature request is checked against,
  and writes each app's `apps/<app>/docs/README.md`: the scope rule, the "out of scope" list, the
  feature index, the build order and the definition of done.
- Research asks what you don't know yet, which patterns apply, the trade-offs between the tools
  you're considering, what others tried, and your sources, and writes `docs/research.md`.
- A registry port looks up the current version of a tool on npm, PyPI, crates.io or its GitHub
  releases, with one adapter each. Research uses it for every tool you name, and
  `groundwork versions <tool>...` uses it on its own. Offline, the version is written as "not
  checked" rather than guessed.

**Done when:** `groundwork init` takes you through Scope, Idea and Research and saves your answers,
and you can stop and continue later.

## M3 · Documents

Turn answers into documents with templates.

- **Features:** each one gets a name, a folder in `docs/features/` and a one-letter prefix.
- **Use cases:** asked one at a time, written as a table plus a Mermaid diagram that renders on
  GitHub and in VS Code, numbered UC-A1, UC-A2…
- **User stories:** "As a… I want… so that…", Given/When/Then criteria and a priority (M/S/C),
  written as a table and numbered to match their use case (US-A1…).
- **MVP and pages:** `docs/mvp.md`, and one `docs/pages/<page>.md` per page or modal, starting
  from the core actions (each action becomes a page or a modal):
  - **Layout:** what's on it, in what order, and what matters most.
  - **States:** loading, empty, error and the normal case. Each one is asked for, so the empty state
    is decided now, not in a redesign.
  - **Interactions:** what each control does, and what changes in the URL.
  - **Mockup elements:** for each one, built now, or shown disabled with "Coming soon" because a
    later feature owns it. A mockup is for layout only: the app keeps its own colours.
- **Options:** platform, languages, dark and light themes, animations, offline use, login.
- Re-running a stage updates its documents without losing anything you edited by hand. This is
  the hardest part of the engine: groundwork keeps the copy it last wrote in `.groundwork/`, merges
  your version, that copy and the new one, shows you the diff, and stops at any conflict for you to
  resolve.
- Every document template has snapshot tests, so a change to a template shows exactly what it
  changes in the output.
- Mermaid has no use-case diagram, so use cases are drawn as a flowchart, the way Twinora does it.

**Done when:** a new project gets its scope, idea, use cases, user stories, MVP and page documents
from the questions alone.

## M4 · File system

- From your answers (platform, size, client and/or server), suggest the tree using the standard.
- Write it to `docs/filesystem.md` and open it in your editor. You add, remove and rename lines,
  then save. Each line has a comment and a marker: ✅ exists, 🎯 MVP, ○ later.
- `groundwork status` moves a marker to ✅ when its file exists, so the tree stays true.
- `groundwork apply` creates exactly that tree, with placeholder files. A folder is created only
  when it has a file.

**Done when:** you can edit the suggested tree and get those folders, and nothing else.

## M5 · Stack catalog

One catalog entry per stack: its mapping onto the standard layers, its templates, and its
commands (install, build, test, lint, format).

| Order | Stacks |
|---|---|
| First (the MVP) | Twinora's: TypeScript with React + Vite, Python with FastAPI, SQLite; then PostgreSQL |
| Then | Node.js + Express, Astro |
| Then | JavaScript and Vite without a framework, as variants of the TypeScript and React templates |
| Last | Rust, Java |

The first stack's templates are taken from Twinora, the project the standard came from. A stack
joins the catalog only once its generated project passes `just check` (see "Keeping the catalog
working" below).

- Stage **7 · Stack** offers only the stacks that fit your platform and parts (client, server,
  contracts).
- Each choice writes `docs/tech-stack.md`, with the reason and each version checked at that
  moment, and a decision record.
- Contracts: JSON Schema and OpenAPI, generated into each chosen language.

### Keeping the catalog working

The catalog is the part most likely to break, because every tool in it keeps releasing new
versions. Two things guard it:

- **A check for every stack.** groundwork's own CI sets up a project from an answers file for each
  stack and combination, and runs that project's `just check`. It runs on every change to the
  catalog and once a week, so a template that stops working is caught before you use it.
- **`groundwork catalog outdated`.** It compares every version the catalog pins with npm, PyPI and
  crates.io, and lists the ones that are behind. This is the research stage's rule (check the
  current version of every tool you name) as a command.

**Done when (MVP):** a React + Vite client with a FastAPI server and SQLite can be set up end to
end. **Done when (all):** every stack above is in the catalog and passes its checks.

## M6 · Foundation and CI/CD

- For the chosen stacks, set up the formatter, linter, type checks, test runner and build scripts.
- Write the `justfile` with the standard recipes, filled in for the chosen stacks.
- Check that `just check` passes on the empty project, and refuse to continue until it does.
- Write the GitHub Actions workflows, which only call `just` recipes, and check they run locally
  with act.
- Write one `infra/docker/<app>.Dockerfile` per deployable app, and check `just docker-build`
  works.
- Ask where each app is hosted and write that host's config: Railway (`railway.json`) or Render
  (`render.yaml`) for apps with a server, and Cloudflare (`wrangler.jsonc`) or GitHub Pages for
  static apps. Deploys run only after CI passes.
- Creating the host account, linking the repository and adding the tokens stay yours to do:
  groundwork writes them as a checklist in `docs/ci-cd.md`, and checks the repository's secrets
  exist with `gh secret list`.
- For apps with a database, PostgreSQL or SQLite. PostgreSQL: `infra/docker/compose.yaml` for
  local work, a service container in CI, the host's managed PostgreSQL in production, and `db-up`.
  SQLite: a file in `data/db/` and a persistent disk in production. Both: the `db-migrate` recipe.
- Write `docs/ci-cd.md`: what runs where, how to run it locally, and how each app deploys.

From the series' server, database and CI/CD parts, every foundation also gets:

- **Contracts first,** for a client and a server: `contracts/<feature>/` with JSON Schemas for the
  bodies and one OpenAPI `paths.yaml` per feature, listed by one `openapi.yaml`, and a `just
  contracts` recipe that generates the types for each side into a git-ignored `generated/` folder
  (for Twinora's stack: openapi-typescript and datamodel-code-generator).
- **Errors as part of the contract:** a shared `problem.schema.json` (`application/problem+json`,
  RFC 9457) with a machine-readable `code`, and the list of codes in the contracts README.
- **Configuration and secrets:** one `config` module that reads the environment, a git-ignored
  `.env`, a committed `.env.example` with every variable and no values, and `just secrets`, which
  runs `gh secret set --env-file .env`. A secret is never printed.
- **The database:** `migrations/0001_init.sql`, a small migration runner, seed data, and a
  repository adapter that turns database errors into domain errors.
- **The dependency rule, checked by a tool:** import-linter for Python, the crate graph in Rust, so
  a layer that imports the wrong way fails `just check`.
- **The client's layers:** `pages/`, `features/`, `shared/` (with `shared/api`, the only place that
  calls the network) and `styles/` (with `tokens.css`, the only place colours are defined). React
  clients use intrinsic-ui.
- **Releases from tags:** `just release X.Y.Z` checks everything is committed, then tags and
  pushes. The release workflow refuses a tag that doesn't match the project's version.
- **Pinned actions:** every GitHub Action is pinned to an exact version, looked up with the
  registry port (M2) before it's written.
- **The git side:** it offers to protect `main` (changes only through pull requests, with the
  checks passing), with `gh`, and only after you confirm.

- The Foundation gate is checked, not asked: groundwork runs `just check`, and reads the first
  push's pipeline with `gh run watch`.

**Done when:** `just check` and the workflows (run with act) pass on the empty project, and its
first push runs a green pipeline. Once you've done the host's checklist, the empty app goes live on
the next push.

## M7 · Feature loop

The loop from the series' last part: define, document, contract, build, record, then the next
slice.

- **The first two slices are always the same:** S0, the walking skeleton (the smallest path through
  every layer, proving they connect), then SH, the app shell (layout, navigation and error handling
  every page shares). Then one feature at a time.
- `groundwork feature new`: pick the next story.
- **Read before asking.** It shows what's already decided: the app's scope rule, its "out of scope"
  list and build order, and the feature's use cases and stories, so you're never asked twice.
- **Then an interview, four questions at a time,** each with two to four options and a recommended
  one: who and why, scope (checked against the scope rule), screens and routes, mockup elements,
  data, background work, rules and edge cases, and dependencies.
- **A summary before anything is written:** the scope in five to ten bullets, the routes, the
  decisions and the proposed slices. Nothing is written until you approve it.
- **The documents:** `data-model.md` and `architecture.md` for the feature, then the slice in
  `vertical-slices.md`, one table with a row per layer: Contract, Migration, Domain, Service,
  Adapters, Client, Tests.
- **The scaffold:** the slice's folders, and an empty test for each acceptance criterion, named
  after it. Optionally a GitHub issue, with `gh issue create`.
- **Before a slice starts:** `git fetch` and `gh pr list`. If an earlier slice isn't merged into
  `main` yet, it stops. Then it creates the branch, `feat/<slice-ids>-<topic>`, from an up-to-date
  `main`.
- **The build order is fixed,** and each step has its test: contract (regenerate the types),
  migration, domain and service, adapter (integration test on the real database), route (API
  test), client (hook, components, page), end-to-end test.
- **Done means:** `just check` passes, every acceptance criterion has a passing test (the gate),
  the documents are updated where reality differed, and the file tree's markers are ✅.
- **The pull request:** a description with what the slice does, which decisions to check, how to
  test it by hand and which checks ran, opened with `gh pr create`.
- **Record what reality changed:** when a slice is done, it asks what differed from the plan and
  writes the answers under **"Decisions made while building it"** in the slice's document.

- **11 · Documentation:** documentation is written as you go, so this stage assembles rather than
  writes. It builds `docs/README.md`, an index of every document, and lists what's missing: a
  finished slice without its decisions list, a file tree marker that's no longer true, a page
  document with a state left blank.
- **12 · Reflection:** what the plan got right, where the estimate broke, what to change next time,
  in `docs/reflection.md`, with a suggestion to update your catalog.

**Done when:** you can go from a story to a scaffolded slice, and on to the next one, and a
finished project gets its documentation index and its reflection.

## M8 · Learning

- `groundwork learn structure <name>`: save a real project's tree as a preference, or update the
  one you saved before (with a version and a changelog).
- `groundwork learn stack <name>`: a guided capture of a new stack from a real project. It
  recognises what it can (build files such as `pom.xml` or `pyproject.toml`, the layout, linter and
  formatter configs, CI workflows), then asks you for the rest: the commands, and which names
  become blanks. Your answers are most of the work; the detection only fills in the defaults.
- A learned stack joins the catalog only once a project set up from it passes `just check`.
- Global or one-project scope. Everything learned is a file you can read, edit or delete.

**Done when:** a structure or stack you taught it shows up as the suggestion in the next project.

## M9 · VS Code

- An extension that shows the same questions as forms and previews the files before they're
  written.
- It calls the same groundwork program, so there's one engine and two ways to use it.

**Done when:** a whole setup can be done from VS Code without the terminal.
