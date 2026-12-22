# groundwork's own tasks: every task is one recipe. CI runs these same recipes.
set windows-shell := ["powershell.exe", "-NoLogo", "-NoProfile", "-Command"]

# List the recipes
default:
    @just --list --unsorted

# Fetch the dependencies
setup:
    cargo fetch --locked

# Format, lint, test and build: exactly what CI runs
check: lint test build

lint:
    cargo fmt --all --check
    cargo clippy --locked --workspace --all-targets -- -D warnings

format:
    cargo fmt --all

test:
    cargo test --locked --workspace

build:
    cargo build --locked --release

# Run groundwork from source: just run init ../my-project
run *args:
    cargo run --quiet --bin groundwork -- {{args}}

# Every pinned version in the catalog, compared with its registry
outdated:
    cargo run --quiet --bin groundwork -- catalog outdated

# Licences and advisories of every dependency (cargo install cargo-deny)
deny:
    cargo deny check

# The CI workflow, locally (needs act and Docker)
ci-local:
    act push --job check

# Build the image that tests the tool the way it ships
docker-build tag="groundwork:local":
    docker build -f infra/docker/groundwork.Dockerfile -t {{tag}} .
