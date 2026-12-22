# Feature loop: use cases

Stage 10: one vertical slice at a time, from a story to a merged slice, then the next. The first
two slices are always the walking skeleton and the app shell.

```mermaid
flowchart LR
  D(("👤 Developer"))
  G(("⚙️ GitHub"))
  subgraph loop["groundwork: Feature loop"]
    UC1(["UC-L1 Start with the first two slices"])
    UC2(["UC-L2 Pick the next story"])
    UC3(["UC-L3 Define the feature"])
    UC4(["UC-L4 Plan the slice"])
    UC5(["UC-L5 Start the slice"])
    UC6(["UC-L6 Finish the slice"])
    RD(["Read what's decided"])
    RC(["Record what reality changed"])
  end
  D --- UC1 & UC2 & UC3 & UC4 & UC5 & UC6
  UC3 -. «include» .-> RD
  UC6 -. «include» .-> RC
  UC5 --- G
  UC6 --- G
```

| ID | Use case | Actor | Precondition | Priority |
|---|---|---|---|---|
| UC-L1 | Start with the first two slices | Developer | the foundation gate passed | S |
| UC-L2 | Pick the next story | Developer | S0 and SH are done | S |
| UC-L3 | Define the feature | Developer | a story is picked | S |
| UC-L4 | Plan the slice | Developer | the feature's summary is approved | S |
| UC-L5 | Start the slice | Developer, GitHub | the slice is planned | S |
| UC-L6 | Finish the slice | Developer, GitHub | the slice is built | S |

## Descriptions

### UC-L1 Start with the first two slices
- **Main flow:** `groundwork feature new` → it offers S0, the walking skeleton (the smallest path
  through every layer, proving they connect) → then SH, the app shell (layout, navigation, error
  handling) → each one is planned and started like any slice (UC-L4, UC-L5).
- **Alternatives:** the project has no client → SH is skipped.

### UC-L2 Pick the next story
- **Main flow:** it lists the stories not done yet, MVP first, then by priority → you pick one.

### UC-L3 Define the feature
- **Main flow:** it shows what's decided (the scope rule, the "out of scope" list and build order,
  the feature's use cases and stories) → an interview, at most four questions per round, each with
  two to four options and a recommended one: who and why, scope, screens and routes, mockup
  elements, data, background work, rules and edge cases, dependencies → a summary (the scope in five
  to ten bullets, the routes, the decisions, the proposed slices) → you approve it.
- **Alternatives:** an answer breaks the scope rule → it's shown next to the rule, and asked again.
  You don't approve the summary → back to the round you choose. Nothing is written before approval.

### UC-L4 Plan the slice
- **Main flow:** `data-model.md` (ER diagram, tables, state diagrams, contract ↔ table mapping) →
  `architecture.md` (components, sequence diagrams, decisions table) → the slice's table in
  `vertical-slices.md`, one row per layer: Contract, Migration, Domain, Service, Adapters, Client,
  Tests.

### UC-L5 Start the slice
- **Main flow:** `git fetch` and `gh pr list` → the earlier slices are merged → a branch
  `feat/<slice-ids>-<topic>` from an up-to-date `main` → the slice's folders, and one empty test per
  acceptance criterion, named after it → optionally a GitHub issue with `gh issue create`.
- **Alternatives:** an earlier slice isn't merged → it stops and names its pull request.

### UC-L6 Finish the slice
- **Main flow:** the gate: `just check` passes, and every acceptance criterion has a passing test →
  it asks what differed from the plan → the answers go under "Decisions made while building it" in
  `vertical-slices.md` → the file tree's markers are updated → `gh pr create` with what the slice
  does, which decisions to check, how to test it by hand and which checks ran → the next slice.
- **Alternatives:** a criterion has no test, or its test fails → it's named, and the slice stays
  open.
