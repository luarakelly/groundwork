# Foundation: user stories

Priority: **M** must (the MVP) · **S** should · **C** could.

## US-B1 Start from an empty project that passes every check (M) · UC-B1

As a developer, I want the tooling set up and passing before the first feature, so that I never
build on a broken foundation.

- Given the chosen stacks, then the formatter, linter, type checker, test runner and build each have
  their config.
- The `justfile` has the standard recipes: `lint`, `format`, `typecheck`, `test`, `build`, `check`.
- Given the empty project, then `just check` passes.
- Given a layer imports the wrong way, then `just check` fails.

## US-B2 Get the client's layers with intrinsic-ui (M) · UC-B1

As a developer, I want a React client to start with the standard's layers and my UI library, so that
every interface starts the same way.

- Given a React client, then it has `pages/`, `features/`, `shared/api/` and `styles/tokens.css`.
- intrinsic-ui is a dependency, at the version looked up today.

## US-B3 Contracts, errors and secrets from the first commit (M) · UC-B2

As a developer, I want the contracts, the error shape and the secrets handled from the start, so
that client and server agree and no secret reaches the repository.

- Given a client and a server, then `contracts/` has `openapi.yaml` and
  `shared/dtos/problem.schema.json`, and `just contracts` generates the types for both sides into a
  git-ignored `generated/`.
- `.env` is in `.gitignore`. `.env.example` lists every variable with no value.
- `just secrets` runs `gh secret set --env-file .env`. No recipe prints a secret's value.

## US-B4 A database that works the same everywhere (M) · UC-B3

As a developer, I want the database set up with plain migrations, so that it's the same on my
machine, in CI and in production.

- `migrations/0001_init.sql` exists, and `just db-migrate` applies it once. A second run changes
  nothing.
- Given SQLite, then the database file is in `data/db/`, which is git-ignored.
- Given PostgreSQL, then `just db-up` starts it in Docker, reachable only from my machine.

## US-B5 CI that runs the same commands as my machine (M) · UC-B4

As a developer, I want the workflows to call the same recipes I run, so that "passes locally" means
"passes in CI".

- Every workflow step that checks or builds calls a `just` recipe.
- Every action is pinned to an exact version that exists, looked up when it's written.
- Each deployable app has `infra/docker/<app>.Dockerfile`, and `just docker-build` builds it.
- Given act and Docker, then the workflows run on my machine and pass.

## US-B6 Releases from one command (S) · UC-B4

As a developer, I want a release to be one command, so that releasing never needs a checklist.

- `just release X.Y.Z` stops if anything is uncommitted, then creates the tag and pushes it.
- Given a tag that doesn't match the project's version, then the release workflow fails.

## US-B7 Hosting config, and a checklist for the rest (M) · UC-B5

As a developer, I want the host's config written and the manual steps listed, so that I know what's
left before the app is live.

- Given a server app on Railway or Render, then `railway.json` or `render.yaml` is written. Given a
  static app, then `wrangler.jsonc` or a Pages workflow is.
- The deploy job runs only after the checks on `main` pass.
- `docs/ci-cd.md` has a checklist: create the account, link the repository, add the tokens.
- Given a token the deploy needs is missing from the repository's secrets, then it's named.

## US-B8 The foundation gate is checked, not asked (M) · UC-B6

As a developer, I want groundwork itself to check the foundation works, so that the gate can't be
passed by answering yes.

- The gate runs `just check`. Given it fails, then the recipe and its output are shown, and the
  stage stays open.
- After my first push, it follows the pipeline with `gh run watch`. Given it's green, then the gate
  passes. Given it fails, then the job and step are named.

## US-B9 Protect main only when I say so (S) · UC-B7

As a developer, I want the offer to protect `main`, so that nothing reaches it without the checks.

- It's offered once the gate passes. Given I decline, then nothing changes.
- Given I confirm, then `main` accepts changes only through pull requests with the checks passing.
