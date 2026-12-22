# groundwork's features

groundwork is planned with its own process: each feature has its use cases and user stories here,
tied together by one prefix (UC-W1, US-W1). The data model, architecture and vertical slices of each
feature are written when it reaches the feature loop, as the roadmap's milestones are built.

Priority: **M** must (the MVP) · **S** should · **C** could. The MVP is milestones M1 to M4 plus
Twinora's stack through M5 and M6 (see the [roadmap](../roadmap.md)).

| Prefix | Feature | What it covers | Stages | Milestone | Priority |
|---|---|---|---|---|---|
| **W** | [Workflow](workflow/use-cases.md) | starting, answering, gates, continuing, re-running, answers files, doctor, status | all | M2, M3 | M |
| **P** | [Planning](planning/use-cases.md) | scope, idea, use cases, user stories, MVP and pages, options | 0, 1, 3–6 | M2, M3 | M |
| **R** | [Research](research/use-cases.md) | bounded research notes, and every version looked up | 2 | M2 | M |
| **K** | [Catalog](catalog/use-cases.md) | choosing the stack, outdated versions, every stack tested in CI | 7 | M5 | M |
| **F** | [File system](file-system/use-cases.md) | the suggested tree, edited in your editor, created exactly | 8 | M4 | M |
| **B** | [Foundation](foundation/use-cases.md) | tooling, contracts, secrets, database, CI/CD, hosting, the checked gate | 9 | M6 | M |
| **L** | [Feature loop](feature-loop/use-cases.md) | the first slices, the interview, clean starts, the slice gate, what reality changed | 10 | M7 | S |
| **T** | [Learning](learning/use-cases.md) | saving structures, teaching stacks, versions and changelogs | any | M8 | S |
| **A** | [Documentation and reflection](documentation/use-cases.md) | the index, the gaps, what to change next time | 11, 12 | M7 | S |
| **V** | [VS Code](vscode/use-cases.md) | forms, previews, progress | all | M9 | C |

## Actors

| Actor | Who or what |
|---|---|
| **Developer** | you, setting up and building a project |
| **My editor** | the editor groundwork opens for the file tree (`$VISUAL`, `$EDITOR` or VS Code) |
| **Package registries** | npm, PyPI, crates.io and GitHub releases, asked for current versions |
| **GitHub** | reached with `gh`: pipelines, secrets, pull requests, issues, branch protection |
| **groundwork's CI** | groundwork's own pipeline, which sets up every stack from an answers file and checks it |

## The format

Each `use-cases.md` has a Mermaid diagram of its actors and use cases, with «include» and «extend»,
then a summary table, then one description per use case: actor, precondition, main flow and
alternatives. Each `user-stories.md` has "As a… I want… so that…" stories, each with its
acceptance criteria as a list and a priority. Every criterion is written so it can become one test.
This is the format groundwork itself will write (stages 3 and 4).
