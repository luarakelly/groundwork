# groundwork

**A terminal tool that takes a software project from idea to a ready foundation.** It asks you
questions stage by stage. From your answers it writes the planning documents, the file structure
and the CI/CD pipeline, so you can go straight to building features.

There's no AI in it. It runs scripts and templates and remembers the choices you saved. Everything
it writes stays on your disk, in plain Markdown and YAML that you can read and edit.

> **Status: the MVP builds and passes its tests.** The catalog has the stages, the document
> templates, Twinora's stack (React + Vite + TypeScript, FastAPI, SQLite) and four hosts. `groundwork
> init` writes a project from Twinora's answers that passes `just check`, and its pipeline is green on
> GitHub. See [where it stands](docs/roadmap.md#where-it-stands).

---

## The idea

Every project used to start differently. Some were over-planned, others under-planned, and most
stalled because the next step wasn't obvious. A repeatable process fixed that:

- idea → research → architecture → foundation → implementation → documentation → reflection
- a fixed set of planning documents (use cases, user stories, vertical slices, data model, architecture)
- one monorepo structure with hexagonal layers, the same for every project

That process has been used by hand across several projects. groundwork turns it into a tool:
- it asks the right questions in the right order, and won't skip a stage
- it writes the documents and the structure, so the setup takes an afternoon instead of a week
- it remembers your preferences, so each project starts from your own way of working

## What you'll achieve

When you finish the setup stages, your new project has:

| You get | What it is |
|---|---|
| **A clear scope** | what kind of project it is, its size, its platform, what's in the MVP and what isn't |
| **Use cases** | a table plus a diagram that renders on GitHub and in VS Code |
| **User stories** | "As a… I want… so that…", with testable Given/When/Then criteria and a priority |
| **Page and modal mockups** | one Markdown file per page or modal, describing the layout, states and interactions |
| **Decisions on record** | the tech stack with the reasons, and one decision record (ADR) per real decision |
| **The file structure** | suggested from the standard. You edit it, then it's created for you. |
| **A working foundation** | linter, formatter, type checks, tests and build all pass on the empty project. Contracts with generated types, errors in one shape, configuration and secrets set up, migrations, and the dependency rule checked by a tool |
| **CI/CD** | a `justfile` with one command per task, GitHub Actions workflows that call it and that you can also run on your machine, and Dockerfiles for each app |
| **Hosting and a database** | deploy config for Railway, Render, Cloudflare or GitHub Pages, and PostgreSQL or SQLite, set up the same way on your machine, in CI and in production |
| **A feature loop** | pick a story, plan its vertical slice, scaffold it, build it, then the next |

You stop rebuilding your process every time you start something new. You get the same structure,
the same documents and the same quality bar on every project, whatever the language.

## How it works, step by step

```mermaid
flowchart LR
  S0["0 · Scope"] --> S1["1 · Idea"] --> S2["2 · Research"] --> S3["3 · Use cases"]
  S3 --> S4["4 · User stories"] --> S5["5 · MVP and pages"] --> S6["6 · Options"] --> S7["7 · Stack"]
  S7 --> S8["8 · File system"] --> S9["9 · Foundation and CI/CD"] --> S10["10 · Feature loop"]
  S10 -->|next feature| S10
  S10 --> S11["11 · Documentation"] --> S12["12 · Reflection"]
```

Each stage asks its questions, writes its files and then stops so you can review them. You can
come back to any stage later. Your answers are kept in
`groundwork.yaml` in the project, so you can stop and continue another day.

While you answer:

- **← and →** move back and forward between questions, and **↑ and ↓** between a question's
  options, so a wrong "y" is one key away from being fixed.
- **?** on any question says why it's asked, with an example.
- **Answers are checked as you type:** a date has to be a date (2027-02-28), a short answer stays
  short, and the core actions have to start with a verb.
- **Lists** offer suggestions to tick, and a field for your own. Leave the field empty when there
  are no more.
- **Each stage ends with a review** of its answers. Pick one to change it before saving. If you stop
  at a review, the answers so far are kept as a draft.
- **Suggestions come from your earlier answers.** Research suggests what to find out and which
  patterns fit, each with how well it matches, and links each question to video and article
  searches. The actions are pre-filled from the roles. The database, platform, server and host
  start on what the scope suggests.
- **The documents you choose in the scope** (notes, diagrams, decision records, threat models) leave
  out the questions only the others need.

On a folder that already has files, `groundwork init` treats it as an existing project. It lists the
technologies it finds and the stages that are missing. You then choose to add the missing stages,
skip them, or add, edit or remove a feature. A new feature gets its own complexity, size, parts and
tools. Removing a feature deletes only the documents you haven't changed.

| Stage | It asks you | It writes |
|---|---|---|
| **0 · Scope** | how complex (a single landing page up to many pages) and how big; frontend, backend or full stack; a few yes/no questions that recommend SQLite, PostgreSQL or both; who uses it (visitors, signed-in users, admins); where it's published; a deadline, as a date; which documents you want (notes, diagrams, decision records, threat models) | `docs/scope.md` |
| **1 · Idea** | the problem, the users and their roles, the core actions as verbs, what it explicitly won't do, and the scope rule: the one sentence every feature request is checked against | `README.md`, `docs/idea.md`, and for each app `apps/<app>/docs/README.md` (scope rule, out of scope, feature index, build order, definition of done) |
| **2 · Research** | what you don't know yet, which patterns apply, the trade-offs between the tools you're considering, what others tried and where they got stuck, and your sources. It looks up the current version of every tool you name. | `docs/research.md` |
| **3 · Use cases** | each feature and its one-letter prefix, then each use case, one at a time: actor, goal, precondition, main flow, alternatives | `docs/features/<feature>/use-cases.md` with a diagram, numbered UC-A1, UC-A2… |
| **4 · User stories** | the stories for each use case, their acceptance criteria and priority (M/S/C) | `docs/features/<feature>/user-stories.md`, numbered US-A1… to match their use case |
| **5 · MVP and pages** | which stories are MVP; the pages and modals, from the core actions; for each one its layout, its states (loading, empty, error, normal) and what each control does, including what changes in the URL | `docs/mvp.md`, `docs/pages/<page>.md` |
| **6 · Options** | the platform (web app, landing page, mobile, server, desktop, CLI). Languages, dark and light themes, animations, offline use, login. | `docs/architecture.md` (options section) |
| **7 · Stack** | the language and framework for each part (client, server, contracts), from the catalog, with the reason for each | `docs/tech-stack.md` with each version checked at that moment, `docs/adr/0001-….md` |
| **8 · File system** | nothing at first: it suggests the tree and opens it in your editor. You add, remove and rename, then confirm. | `docs/filesystem.md`, one comment per folder and a marker on each line (✅ exists · 🎯 MVP · ○ later), then the folders |
| **9 · Foundation and CI/CD** | what runs on each push, which apps get a Docker image, where each app is hosted | config files, `justfile`, `.github/workflows/*.yml`, `infra/docker/`, the host's config (`railway.json`, `render.yaml` or `wrangler.jsonc`), `docs/ci-cd.md` |
| **10 · Feature loop** | which story is next, then an interview, four questions at a time, and the slice: contract, data, domain, service, adapters, client, tests. When the slice is done, what differed from the plan. The first two slices are always the walking skeleton and the app shell. | the feature's other documents (`data-model.md`, `architecture.md`, `vertical-slices.md`), the slice's folders, optionally a GitHub issue |
| **11 · Documentation** | nothing new: it assembles what the stages and slices already wrote, and lists what's missing (a slice without its "Decisions made while building it", a file tree marker that's no longer true) | `docs/README.md`, an index of every document |
| **12 · Reflection** | what the plan got right, where the estimate broke, what to change next time | `docs/reflection.md`, and a suggestion to update your catalog |

### Five documents per feature, tied together by name

Every feature gets the same five documents in `docs/features/<feature>/`, and one prefix that ties
them together: in a feature with prefix **A**, use case UC-A3, user story US-A3 and slice A3 are
the same piece of work, seen from three sides.

| Document | What it holds | Written in |
|---|---|---|
| `use-cases.md` | a diagram, then a table: ID, use case, actor, precondition, main flow, alternatives | stage 3 |
| `user-stories.md` | "As a… I want… so that…", Given/When/Then acceptance criteria, a priority | stage 4 |
| `data-model.md` | an ER diagram, the tables, a state diagram for each column that moves through states, and which contract field comes from which column | the feature loop |
| `architecture.md` | the components, a sequence diagram for each interesting flow, and a decisions table with the reason for each | the feature loop |
| `vertical-slices.md` | one table per slice, with a row for each layer: Contract, Migration, Domain, Service, Adapters, Client, Tests | the feature loop |

The diagrams are Mermaid (flowchart, `erDiagram`, `stateDiagram`, `sequenceDiagram`), so they
render on GitHub and in VS Code. The acceptance criteria are the tests: each one becomes a test
named after it.

### Gates: you move on when the stage is resolved

Each stage ends with a **gate**, a question you must be able to answer before the next one starts.
The gates groundwork can check, it checks itself. The rest it asks you.

| After | The gate | Checked by |
|---|---|---|
| 0 · Scope | can you say what kind of application this is, how big it is, and who approves trade-offs? | you |
| 1 · Idea | could someone new to the idea explain who benefits and what changes for them? | you |
| 2 · Research | can you sketch the folder structure? | you |
| 3 to 8 | could someone build the first slice without asking you a structural question? | you |
| 9 · Foundation | does `just check` pass, and did the first push run a green pipeline? | groundwork: it runs `just check` and reads the run with `gh` |
| 10 · Each slice | does every acceptance criterion of the slice's stories have a passing test? | groundwork: each criterion must have a test named after it, and the tests must pass |

### Research: the part a script can do

Research itself can't be scripted: reading, comparing and deciding stay yours. groundwork gives it
a shape and a limit. It asks the questions above, keeps your notes and sources in
`docs/research.md`, and the stage ends when you can sketch the folder structure, not when you've
read everything.

One part it does for you: **checking the current version of every tool you name.** A version
written from memory is usually already old, or doesn't exist. groundwork looks each one up on npm,
PyPI, crates.io or its GitHub releases, and writes the version with the date it was checked. The
Stack stage checks again when it writes `docs/tech-stack.md`, and `groundwork catalog outdated`
does the same for the catalog.

## CI/CD: the same commands on your machine and in CI

Every project gets the same three pieces:

- **A `justfile`:** one recipe per task (`just lint`, `just typecheck`, `just test`, `just build`,
  `just docker-build`…). `just check` runs exactly what CI runs, so "passes locally" means
  "passes in CI".
- **GitHub Actions workflows that only call `just` recipes,** so there's no second copy of the
  commands. You can run the workflows themselves on your machine with
  [act](https://github.com/nektos/act) before you push.
- **Dockerfiles in `infra/docker/`,** one per deployable app (`infra/docker/<app>.Dockerfile`),
  built with `just docker-build` and run with `just docker-run`.

## Hosting and database

groundwork asks where each app runs and writes that host's configuration:

| The app | Host | Use it for |
|---|---|---|
| **has a server** | [Railway](https://railway.com) | client projects and serious projects |
| **has a server** | [Render](https://render.com) | experiments |
| **is static** (no server) | [Cloudflare](https://www.cloudflare.com) or [GitHub Pages](https://pages.github.com) | landing pages, docs, sites built ahead of time |

The database is **PostgreSQL** or **SQLite**, and groundwork asks which, with a recommendation
from the scope:

- **SQLite** when the app runs on one machine for one user or a few and should need no setup. The
  database is a file in the git-ignored `data/` folder. Hosting it needs a persistent disk.
- **PostgreSQL** when the app is hosted, has several users writing at once, or holds real users'
  data. On your machine it runs in Docker (`just db-up`), reachable only from your computer, with
  its data in a Docker volume. In production it's the host's managed PostgreSQL, on Railway or Render.
- **Both** when production needs PostgreSQL but your machine and the tests shouldn't need a server.
  The project gets both adapters, and `DATABASE_URL` decides which one runs: `sqlite:///…` or
  `postgresql://…`. The migrations are written once, for PostgreSQL, and SQLite runs the same files,
  so each one keeps to SQL both understand. The SQLite tests run every migration, so one that SQLite
  can't run fails `just check`.
- **The same either way:** the database is an adapter behind repository ports, so switching later
  changes one adapter and one line in the composition root. The app reads one `DATABASE_URL`.
  Migrations are plain, numbered SQL files, run with `just db-migrate`, the same way locally, in CI
  and on deploy.

Deploys go through CI: the live app is updated only after the checks on `main` pass. Creating the
host account, linking the repository and adding the tokens stay yours to do: groundwork writes them
as a checklist and checks the secrets are there.

## One structure for every project

Every generated project follows the same standard: **a monorepo with hexagonal (ports and
adapters) layers**, where each layer has one clear responsibility and dependencies only point
inward. The layers are defined once, without naming any language, and then mapped onto each stack.

```mermaid
flowchart LR
  subgraph app["apps/&lt;app&gt;"]
    direction LR
    DA["Driving adapters<br/>routes, CLI, UI handlers"] --> IP["Inbound ports"]
    IP --> SV["Services"]
    SV --> D["Domain"]
    SV --> OP["Outbound ports"]
    DR["Driven adapters<br/>database, files, outside APIs"] -.implements.-> OP
  end
  C["Contracts<br/>schemas, API spec"] --- DA
```

The full standard (folders, layers, rules and the mapping for each stack) is in
[docs/architecture-standard.md](docs/architecture-standard.md).

## Languages and frameworks

The catalog grows one stack at a time. Each one is a set of templates and a mapping onto the
standard layers, and each must pass its own checks before it's offered.

**The first stack is Twinora's:** a React + Vite + TypeScript client, a FastAPI server and
SQLite. Twinora is the project the standard came from, so its setup is the reference the templates
are taken from. PostgreSQL comes right after, behind the same repository ports, as Twinora plans
it. The others follow, in this order:

| Order | Stacks |
|---|---|
| **First (the MVP)** | TypeScript with React + Vite, Python with FastAPI, SQLite |
| **Then** | PostgreSQL, Node.js with Express, Astro |
| **Then** | JavaScript and Vite without a framework, as variants of the TypeScript and React templates |
| **Last** | Rust and Java servers |
| **Always** | contracts as JSON Schema and OpenAPI, generated into each language's types |
| **Hosting** | Railway or Render (with a server), Cloudflare or GitHub Pages (static) |

You can combine them, for example a React + Vite client with a FastAPI server, or an Astro site
with an Express API. The contracts keep the client and the server in agreement whatever their
languages.

## It learns from you, without AI

"Learning" means saving a real example of yours and offering it next time:

- **Your structure:** "I prefer this file system for a landing page". Point groundwork at a project
  you like and save it. If you saved one before, it asks whether to update it, raises the version
  and notes what changed. The next landing page starts from your tree.
- **A new stack:** the catalog doesn't have it yet? Point groundwork at a project that uses it. It
  recognises what it can (build files, folder layout, linter and formatter config, CI workflows)
  and asks you for the rest: the build, test, lint and format commands, and which names should
  become blanks. It's a guided capture: your answers are most of it. Once a project set up from it
  passes its checks, the stack is a choice like any other.
- **Global or one project:** save a preference for everything, or only for the current project.

Everything you teach it is a Markdown or YAML file with a version and a changelog. You can read
it, edit it or delete it.

## Planned commands

```sh
groundwork init [dir]              # start a new project: stage 0 onwards; on an existing one, add what's missing
groundwork init --answers <file>   # the same, with the answers read from a file
groundwork stage <name> [dir]      # change one stage, your answers filled in (scope, idea, research, ...)
groundwork versions <tool>...      # the current version of each tool, from its registry
groundwork structure               # suggest the file tree and open it for editing
groundwork apply                   # create the folders and files from the edited tree
groundwork foundation              # set up tooling and CI/CD, check everything passes
groundwork feature new             # the feature loop: pick a story, plan and scaffold its slice
groundwork learn structure <name>  # save a project's structure to your catalog
groundwork learn stack <name>      # teach it a new language or framework from a real project
groundwork catalog outdated        # list the catalog's pinned versions that are behind
groundwork status [dir]            # where you are: stages done, open decisions, next step
groundwork doctor                  # check git, gh, just, Docker and act are installed
```

## How it will be built

- **Rust, as one program you copy onto any machine.** It needs nothing installed first, which
  matters because it runs before a project's stack even exists. Releases are built from git tags,
  with installers for Windows, macOS and Linux.
- **Knowledge lives in files, not in the program.** Questions, templates, stack mappings and
  everything you teach it are Markdown and YAML. The default catalog is built into the program, and
  your own catalog folder overrides it, so it's still one file to install, and changing the process
  never needs a rebuild.
- **Every file it reads has a schema.** `groundwork.yaml` and the catalog files come with a JSON
  Schema, so VS Code checks and autocompletes them, long before the extension exists.
- **Three ways to answer.** In the terminal, from an answers file (`groundwork init --answers
  answers.yaml`, for tests, CI and repeat setups), or as JSON for the VS Code extension. The
  questions are the same in all three.
- **It uses the tools you already have.** git, gh, just, Docker and act run as commands, with the
  logins you already have. `groundwork doctor` checks they're installed.
- **The tool follows its own standard.** It's a Rust workspace with one crate per layer, so
  a layer that breaks the dependency rule doesn't compile.
- **VS Code later:** an extension that shows the questions as forms and calls the same program.

## Learn more

- [The architecture standard](docs/architecture-standard.md): layers, responsibilities, rules, and
  the mapping for each stack
- [The roadmap](docs/roadmap.md): the step-by-step plan for building groundwork
- [The features](docs/features/README.md): groundwork's own use cases and user stories

## License

**View only.** You may read this repository, but you may not use, copy, modify or redistribute any
of it without written permission. See [LICENSE](LICENSE).
