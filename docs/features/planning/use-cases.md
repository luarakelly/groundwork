# Planning: use cases

The planning stages turn your answers into the project's documents: scope, idea, use cases, user
stories, the MVP and its pages, and the options. Research (stage 2) and the stack (stage 7) are
their own features.

```mermaid
flowchart LR
  D(("👤 Developer"))
  subgraph planning["groundwork: Planning"]
    UC1(["UC-P1 Set the scope"])
    UC2(["UC-P2 Define the idea"])
    UC3(["UC-P3 Write the use cases"])
    UC4(["UC-P4 Write the user stories"])
    UC5(["UC-P5 Choose the MVP and describe the pages"])
    UC6(["UC-P6 Choose the options"])
    FE(["Name a feature and its prefix"])
  end
  D --- UC1 & UC2 & UC3 & UC4 & UC5 & UC6
  UC3 -. «include» .-> FE
```

| ID | Use case | Stage | Writes | Priority |
|---|---|---|---|---|
| UC-P1 | Set the scope | 0 · Scope | `docs/scope.md` | M |
| UC-P2 | Define the idea | 1 · Idea | `README.md`, `docs/idea.md`, `apps/<app>/docs/README.md` | M |
| UC-P3 | Write the use cases | 3 · Use cases | `docs/features/<feature>/use-cases.md` | M |
| UC-P4 | Write the user stories | 4 · User stories | `docs/features/<feature>/user-stories.md` | M |
| UC-P5 | Choose the MVP and describe the pages | 5 · MVP and pages | `docs/mvp.md`, `docs/pages/<page>.md` | M |
| UC-P6 | Choose the options | 6 · Options | `docs/architecture.md` (options) | M |

## Descriptions

### UC-P1 Set the scope
- **Actor:** Developer. **Precondition:** a started project.
- **Main flow:** what kind of project (new product, prototype, internal tool, replacement,
  extension) → who uses it, who owns it, where it runs, any deadline → what's risky (sensitive
  data, outside services, decisions that can't be undone) → how rigorous (short notes, or diagrams,
  decision records and a threat analysis) → the size (small, medium, large, with the expected lines
  of code and shape for each) → `docs/scope.md`.
- **Alternatives:** none. Every later stage reads the size and rigour: a small project gets fewer
  questions and shorter documents.

### UC-P2 Define the idea
- **Main flow:** the problem → the users and their roles → the core actions, as verbs → what it
  explicitly won't do → the scope rule, one sentence → `README.md` (its first paragraph),
  `docs/idea.md`, and for each app `apps/<app>/docs/README.md` (scope rule, out of scope, and the
  feature index, build order and definition of done, filled in by later stages).
- **Alternatives:** `README.md` already exists → only groundwork's own section is written, and the
  rest of the file is kept.

### UC-P3 Write the use cases
- **Main flow:** name a feature and its one-letter prefix → for each use case, one at a time: the
  actor, the goal, the precondition, the main flow, the alternatives, and any «include» or «extend»
  of another use case → `use-cases.md`: a Mermaid diagram, a summary table and one description per
  use case, numbered UC-A1, UC-A2… → the next feature, or the gate.
- **Alternatives:** the prefix is already used → it asks for another. A use case has no actor → it
  asks for one before going on.

### UC-P4 Write the user stories
- **Main flow:** for each use case: one story or more ("As a… I want… so that…"), each with its
  acceptance criteria (Given/When/Then, one line each) and a priority (M/S/C) →
  `user-stories.md`, each story numbered to match its use case (US-A1 · UC-A1).
- **Alternatives:** a use case has no story → it's named at the gate. A story has no acceptance
  criteria → it asks for at least one, because each criterion becomes a test.

### UC-P5 Choose the MVP and describe the pages
- **Main flow:** it lists the stories, and you choose which are in the MVP → `docs/mvp.md` → from
  the core actions, the pages and modals → for each one: the layout (what's on it, in what order,
  what matters most), the states (loading, empty, error, normal), the interactions (what each
  control does, what changes in the URL) and the mockup elements (built now, or disabled with
  "Coming soon") → `docs/pages/<page>.md`.
- **Alternatives:** a state left blank → it's named at the gate, and in the documentation stage.

### UC-P6 Choose the options
- **Main flow:** the platform (web app, landing page, mobile, server, desktop, CLI) → languages,
  dark and light themes, animations, offline use, login → the options section of
  `docs/architecture.md`.
- **Alternatives:** none. The options decide which later questions are asked: a project without a
  server is never asked about the server's stack or its database.
