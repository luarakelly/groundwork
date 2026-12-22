# The architecture standard

Every project groundwork creates follows this one structure, so it's never reinvented. It's
defined in two parts:

1. **The layers:** what each one is responsible for, and what it may depend on. Defined once,
   without naming any language.
2. **A mapping for each stack:** how each layer becomes folders, packages, crates or modules, and
   how the dependency rule is enforced in that language.

Adding a language to groundwork means adding a mapping. The layers don't change.

---

## 1. The monorepo

One repository, one top-level folder for each kind of code. **A folder is created only when its
first real file exists.**

| Folder | Responsibility | Needed when |
|---|---|---|
| `apps/<app>/` | one application: its client and/or its server | always |
| `packages/<name>/` | code shared by two or more apps or pipelines. Moved here only when a second user exists. | later |
| `pipelines/<stage>/` | background processing: one folder and one entry point per stage, cached by its input | the app turns uploads or data into something in the background |
| `infra/docker/` | one Dockerfile per deployable app (`<app>.Dockerfile`), and `compose.yaml` for local services such as PostgreSQL. Never app code. | it's deployable, or it has a database |
| `data/` (git-ignored) | runtime files: uploads, cache. Its location comes from an environment variable. A SQLite database lives here (`data/db/`); PostgreSQL keeps its data in Docker or at the host. | the app stores files |
| `tests/fixtures/` | small, repeatable test data, plus one script that generates it (fixed seeds, under 1 MB each) | always |
| `docs/` | `architecture.md`, `filesystem.md`, `tech-stack.md`, `ci-cd.md`, `adr/NNNN-<title>.md` | always |
| `justfile` | every task as one recipe: the only place commands are written | always |
| `.github/workflows/` | GitHub Actions workflows that only call `just` recipes | always |
| host config | `railway.json` (Railway), `render.yaml` (Render), `wrangler.jsonc` (Cloudflare). GitHub Pages needs only a workflow. | it's deployed |

Inside an app, `docs/README.md` holds the app's scope, its "out of scope" list, the feature index,
the build order and the definition of done. Each feature gets five documents in
`docs/features/<feature>/`:

| Document | Contents |
|---|---|
| `use-cases.md` | a diagram, plus a table: ID, use case, actor, precondition, main flow, alternatives |
| `user-stories.md` | "As a… I want… so that…", Given/When/Then criteria, priority M/S/C |
| `vertical-slices.md` | one table per slice, with rows Contract, Migration, Domain, Service, Adapters, Client, Tests |
| `data-model.md` | ER diagram, tables, state machines, which contract maps to which table |
| `architecture.md` | components, sequence diagrams, a decisions table with the reason for each |

Slices are named **S0** (walking skeleton) and **SH** (app shell), then one prefix per feature
(A, AD, V…). Stories and use cases share the prefix: US-A3 and UC-A3 belong to slice A3.

## 2. The layers inside an app

The server side is **hexagonal (ports and adapters)**. The core holds the business rules and
knows nothing about the web, the database or any framework. Everything outside talks to it
through ports.

| Layer | Folder (standard name) | Responsibility | May depend on |
|---|---|---|---|
| **Contracts** | `<app>_contracts/` | the shapes that cross a boundary: request and response types, API spec, events, error codes. No logic. | nothing |
| **Domain** | `domain/` | entities, value objects, enums, business rules, validation, domain events. Pure code. | nothing |
| **Ports** | `<app>_contracts/<feature>/ports/` | interfaces. *Inbound:* the use cases the core offers. *Outbound:* what the core needs from outside (storage, clock, IDs, messaging, outside services). | domain |
| **Services** | `services/<feature>/` | carry out the use cases: implement inbound ports, apply domain rules, call outbound ports | domain, ports |
| **Driving adapters** | `api/` (`routes`, `controllers`, `middleware`) | turn the outside world into calls: HTTP routes, CLI commands, message consumers | inbound ports, contracts |
| **Driven adapters** | `adapters/outbound/` (`db/postgres/…` or `db/sqlite/…`, each with `connection`, `migrator`, `migrations/`, `daos/`; `storage`, `messaging`…) | implement outbound ports with real technology | ports, domain |
| **Background workers** | `background_workers/` | jobs that run outside a request. Only when needed. | services, ports |
| **Composition root** | `dependencies/` | the only place that knows everything: binds each port to its adapter, reads config | everything |

```mermaid
flowchart LR
  API["api/<br/>driving adapters"] --> IN["inbound ports"]
  IN --> SVC["services/"]
  SVC --> DOM["domain/"]
  SVC --> OUT["outbound ports"]
  ADP["adapters/outbound/<br/>driven adapters"] -. implements .-> OUT
  DEP["dependencies/<br/>composition root"] -. wires .-> API
  DEP -. wires .-> SVC
  DEP -. wires .-> ADP
  CON["contracts"] --- API
```

**The rule:** dependencies point inward, towards the domain. Nothing in the domain or the services
imports a framework, a database driver or an HTTP library.

### The client (web, mobile, desktop)

| Layer | Folder | Responsibility | May depend on |
|---|---|---|---|
| **Pages** | `pages/<page>/` | one folder per route. Composes features and holds no business logic. | features, shared |
| **Features** | `features/<feature>/` | one folder per feature, with the same name as its docs folder: `components/`, `hooks/`, and an `index` with its public exports | shared |
| **Shared** | `shared/` | `api/` (the only place that talks to the network), app-wide `components/`, generic `hooks/` | contracts |
| **Navigation** | `navigation/` | the route tree, data loaders, and URL builders (no hard-coded URLs elsewhere) | pages |
| **Styles** | `styles/` | design tokens (the only place colours are defined) and global CSS | nothing |

Rules for the client:
- **Imports go one way:** pages → features → shared, never back. A feature never imports another
  feature: they meet in a page or through a route.
- **No hand-written API types:** they're generated from the contracts.
- **The URL holds the view's state:** state that belongs in the URL (selected item, search,
  filters) lives there, not in global state.

### Contracts first

Contracts are written once, in a neutral format: **JSON Schema 2020-12 and OpenAPI 3.1**, one
folder per feature, indexed by one `openapi.yaml`. Each language's types are generated from them,
so the client and the server always agree, whatever their languages. Errors use
`application/problem+json` with a `code`.

### Tests

Tests live in `tests/`, never next to the source, and mirror the source folders:
- **Unit tests** use fakes (in-memory implementations of the ports).
- **Adapters** get integration tests against the real thing: the real database (SQLite in a temp file; PostgreSQL in Docker locally and as a service container in CI) and real temp folders.
- **One end-to-end test per slice.**
- **The acceptance criteria are the tests:** each Given/When/Then line becomes one test, named
  after the story's ID.

## 3. The mapping for each stack

The same layers, written the way each language expects. The last column is how the dependency rule
is checked, as close to "a violation doesn't build" as each language allows.

### Servers

| Stack | A layer becomes | Ports are | The rule is enforced by |
|---|---|---|---|
| **Rust** | one crate per layer in a Cargo workspace (`<app>-domain`, `<app>-services`, `<app>-adapters`, `<app>-api`, `<app>-contracts`) | traits | Cargo dependencies: a violation doesn't compile |
| **Python + FastAPI** | packages in a uv workspace, with the `api/`, `services/`, `domain/`, `adapters/`, `dependencies/` folders | `Protocol` classes, checked with `mypy --strict` | an import-checking tool (for example import-linter) in CI |
| **Node.js + Express (TypeScript)** | pnpm workspace packages, or folders with path aliases, using the same folder names | TypeScript interfaces | a boundary lint rule (for example eslint-plugin-boundaries or dependency-cruiser) |
| **Node.js + Express (JavaScript)** | the same folders as TypeScript | JSDoc `@typedef` interfaces, checked with `tsc --checkJs` | the same boundary lint rule |
| **Java** | Maven or Gradle modules, one per layer (`domain`, `services`, `adapters`, `api`, `contracts`) | Java interfaces | module dependencies, plus architecture tests (for example ArchUnit) |

### Clients

| Stack | Pages, features, shared become | The rule is enforced by |
|---|---|---|
| **React + Vite** | `src/client/app/{pages,features,shared,navigation,styles}` with an `@/` alias | a boundary lint rule |
| **Astro** | `src/pages/` for routes (Astro's file routing), plus `src/{features,shared,styles}`. Interactive parts are framework components (for example React) inside features. | a boundary lint rule |
| **Vite (no framework)** | the same folders as React + Vite, with plain TypeScript or JavaScript modules | a boundary lint rule |

### Contracts into each language

| Language | Generated from JSON Schema and OpenAPI into |
|---|---|
| TypeScript, JavaScript | TypeScript types (for example with openapi-typescript); JSDoc types for JavaScript |
| Python | Pydantic models (for example with datamodel-code-generator) |
| Rust | serde structs (for example with typify or an OpenAPI generator) |
| Java | Java classes (for example with openapi-generator) |

The tools named "for example" are starting points. groundwork's catalog picks one per stack and
records it in the project's `docs/tech-stack.md`, with its verified version.

## 4. CI/CD

Every project uses the same three pieces, whatever its stack:

| Piece | Rule |
|---|---|
| **`justfile`** | The only place commands are written. Standard recipes: `setup`, `dev`, `lint`, `typecheck`, `test`, `build`, `check` (runs lint, typecheck, test and build: exactly what CI runs), `contracts` (generate types), `e2e`, `db-up`, `db-migrate`, `docker-build`, `docker-run`, `deploy`. A stack adds recipes; it never renames these. |
| **GitHub Actions** | Workflows in `.github/workflows/` only install the tools and call `just` recipes. `ci.yml` runs `just check` on every push and pull request. A publish workflow builds and pushes Docker images. Every action is pinned to an exact version. |
| **Running CI locally** | `just check` before every push. To run the workflows themselves on your machine, use [act](https://github.com/nektos/act), so a workflow change can be tried before it reaches GitHub. |
| **Docker** | One `infra/docker/<app>.Dockerfile` per deployable app, built with `just docker-build` and run with `just docker-run`. Images are multi-stage: build in one stage, run from a small runtime stage. |

Each stack's catalog entry fills in what the standard recipes run (for example `cargo clippy` or
`ruff check` for `lint`). The recipe names stay the same in every project.

## 5. Hosting and database

| The app | Host | Use it for | Config | How it deploys |
|---|---|---|---|---|
| has a server | **Railway** | client projects and serious projects | `railway.json` | builds `infra/docker/<app>.Dockerfile`; redeploys `main` only after CI passes |
| has a server | **Render** | experiments | `render.yaml` (Blueprint) | builds the same Dockerfile; redeploys `main` after CI passes; a preview app per pull request |
| is static | **Cloudflare** | static sites, with room for a little server logic at the edge later | `wrangler.jsonc` | a workflow step runs `wrangler deploy` after CI passes |
| is static | **GitHub Pages** | the simplest static hosting, for example docs | a workflow only | a workflow publishes the build after CI passes |

**The database is PostgreSQL or SQLite,** chosen from the scope:

| | SQLite | PostgreSQL |
|---|---|---|
| **Choose it when** | one machine, one user or a few, no setup | hosted, several writers, real users' data |
| **Your machine** | a file in `data/db/`. Every connection turns on `foreign_keys`, WAL mode and a busy timeout. | `infra/docker/compose.yaml`, published only on `127.0.0.1`, with data in a named volume and a health check. `just db-up` starts it. |
| **CI** | a temp file per test | a PostgreSQL service container |
| **Production** | a persistent disk on the host | the host's managed PostgreSQL (Railway or Render) |

The same either way: the database is a driven adapter behind repository ports, so switching
later changes one adapter folder and one line in `dependencies/`. The app reads one
`DATABASE_URL`. Migrations are plain, numbered SQL files in `adapters/outbound/db/<db>/migrations/`,
each applied once in its own transaction and never edited after merge, run by `just db-migrate`
locally, in CI and on deploy.

Secrets (database passwords, host tokens) live only in a git-ignored `.env`, with a committed
`.env.example`, and in the host's and GitHub's secret settings. They are never written in a file
that's committed.

## 6. Naming

- **Folder names:** docs and client folders use `-` (`scene-viewer`). Python packages use `_`
  (`scene_viewer`). There are no spaces in names.
- **File names:** each language's own convention, for example `PascalCase.tsx` for components and
  `kebab-case.ts` for other modules.

## 7. Sizes

The layers stay the same at every size. Only how many of them get their own package changes:

| Size | Expected code | Shape |
|---|---|---|
| **Small** | about 5k–9k lines | one app. Domain, ports and services can share one `core` package, keeping these layer names as folders. |
| **Medium** | about 10k–50k lines | a modular monolith. One package per layer, and features as modules. |
| **Large** | over 50k lines | several apps and pipelines, with shared code in `packages/`. Separate services only where independent deployment is really needed. |
