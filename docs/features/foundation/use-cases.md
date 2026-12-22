# Foundation: use cases

Stage 9 sets up everything every future line of code depends on, and checks it works on the empty
project, on your machine and in CI, before any feature starts.

```mermaid
flowchart LR
  D(("👤 Developer"))
  G(("⚙️ GitHub"))
  subgraph foundation["groundwork: Foundation"]
    UC1(["UC-B1 Set up the tooling"])
    UC2(["UC-B2 Set up the contracts, configuration and secrets"])
    UC3(["UC-B3 Set up the database"])
    UC4(["UC-B4 Set up CI/CD and Docker"])
    UC5(["UC-B5 Set up hosting"])
    UC6(["UC-B6 Pass the foundation gate"])
    UC7(["UC-B7 Protect main"])
  end
  D --- UC1 & UC2 & UC3 & UC4 & UC5 & UC6 & UC7
  UC6 --- G
  UC7 --- G
  UC5 --- G
  UC7 -. «extend» .-> UC6
```

| ID | Use case | Actor | Precondition | Priority |
|---|---|---|---|---|
| UC-B1 | Set up the tooling | Developer | the tree is created | M |
| UC-B2 | Set up the contracts, configuration and secrets | Developer | the project has a client and a server, or any configuration | M |
| UC-B3 | Set up the database | Developer | the project has a database | M |
| UC-B4 | Set up CI/CD and Docker | Developer | the tooling is set up | M |
| UC-B5 | Set up hosting | Developer, GitHub | CI/CD is set up | M |
| UC-B6 | Pass the foundation gate | Developer, GitHub | everything above is written | M |
| UC-B7 | Protect main | Developer, GitHub | the gate passed | S |

## Descriptions

### UC-B1 Set up the tooling
- **Main flow:** for each chosen stack: the formatter, linter, type checker, test runner and build
  config → the dependency rule checked by a tool (import-linter for Python, the crate graph in
  Rust) → for a client, its layers (`pages/`, `features/`, `shared/`, `styles/` with `tokens.css`),
  with intrinsic-ui for React → the `justfile`, with the standard recipes filled in for the stacks
  → `just check` runs.
- **Alternatives:** `just check` fails → the failing recipe and its output are shown, and the stage
  stays open.

### UC-B2 Set up the contracts, configuration and secrets
- **Main flow:** `contracts/` with a shared `problem.schema.json` (problem+json with a `code`) and
  an `openapi.yaml` index → a `just contracts` recipe that generates each side's types into a
  git-ignored `generated/` → one `config` module that reads the environment → `.env` in
  `.gitignore`, `.env.example` with every variable and no values → `just secrets`.
- **Alternatives:** a client-only project → no contracts, only configuration.

### UC-B3 Set up the database
- **Main flow:** `migrations/0001_init.sql`, a small migration runner and seed data → the
  `db-migrate` recipe → SQLite: the file in the git-ignored `data/db/` → PostgreSQL:
  `infra/docker/compose.yaml`, reachable only from your machine, and the `db-up` recipe.
- **Alternatives:** none.

### UC-B4 Set up CI/CD and Docker
- **Main flow:** GitHub Actions workflows that only call `just` recipes → every action pinned to an
  exact version, looked up first → one `infra/docker/<app>.Dockerfile` per deployable app →
  `just docker-build` → the workflows run on your machine with act → `just release X.Y.Z` and a
  release workflow that refuses a tag that doesn't match the project's version.
- **Alternatives:** act or Docker missing → `groundwork doctor`'s answer is shown, and the stage
  stays open.

### UC-B5 Set up hosting
- **Main flow:** for each app, where it runs: Railway or Render with a server, Cloudflare or GitHub
  Pages without → that host's config (`railway.json`, `render.yaml`, `wrangler.jsonc`, or the Pages
  workflow) → a deploy job that runs only after the checks pass on `main` → the steps that stay
  yours (create the account, link the repository, add the tokens) as a checklist in
  `docs/ci-cd.md` → `gh secret list` checks the tokens are there.
- **Alternatives:** a token is missing → it's named, with the checklist step that adds it.

### UC-B6 Pass the foundation gate
- **Main flow:** `just check` runs and passes → you push → `gh run watch` follows the first
  pipeline → it's green → the gate passes. Nothing is asked: this gate is checked.
- **Alternatives:** the pipeline fails → the failing job and step are shown, and the stage stays
  open.

### UC-B7 Protect main
- **Main flow:** it offers to protect `main` → you confirm → with `gh`, changes reach `main` only
  through pull requests with the checks passing.
- **Alternatives:** you decline → nothing changes. You don't have admin rights → it says so.
