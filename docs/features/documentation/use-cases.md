# Documentation and reflection: use cases

Stages 11 and 12. Documentation is written as you go, so stage 11 assembles it and points out
what's missing. Stage 12 asks what to change next time.

```mermaid
flowchart LR
  D(("👤 Developer"))
  subgraph docs["groundwork: Documentation and reflection"]
    UC1(["UC-A1 Assemble the documentation"])
    UC2(["UC-A2 Reflect on the project"])
    UC3(["UC-A3 Feed the reflection back"])
  end
  D --- UC1 & UC2
  UC3 -. «extend» .-> UC2
```

| ID | Use case | Actor | Precondition | Priority |
|---|---|---|---|---|
| UC-A1 | Assemble the documentation | Developer | at least one slice is done | S |
| UC-A2 | Reflect on the project | Developer | the documentation is assembled | S |
| UC-A3 | Feed the reflection back | Developer | a reflection | C |

## Descriptions

### UC-A1 Assemble the documentation
- **Main flow:** `groundwork stage documentation` → `docs/README.md`, an index of every document
  by stage and by feature → a list of what's missing: a finished slice without "Decisions made while
  building it", a file tree marker that's no longer true, a page document with a state left blank,
  a use case without a story.
- **Alternatives:** nothing is missing → it says so.

### UC-A2 Reflect on the project
- **Main flow:** what the plan got right → where the estimate broke → what you'd do differently →
  what should change how the next project starts → `docs/reflection.md`.

### UC-A3 Feed the reflection back
- **Main flow:** the project's tree differs from the structure it started from → it offers to save
  it (UC-T1) → a stack's commands changed during the project → it offers to update the stack.
