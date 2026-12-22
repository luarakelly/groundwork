# Research: use cases

Research itself stays yours: reading, comparing and deciding. groundwork gives it a shape and a
limit, keeps your notes, and does the one part a script can: looking up the current version of
every tool you name.

```mermaid
flowchart LR
  D(("👤 Developer"))
  R(("⚙️ Package registries"))
  subgraph research["groundwork: Research"]
    UC1(["UC-R1 Research before deciding"])
    UC2(["UC-R2 Look up a tool's current version"])
  end
  D --- UC1 & UC2
  UC1 -. «include» .-> UC2
  UC2 --- R
```

The package registries are npm, PyPI, crates.io and GitHub releases.

| ID | Use case | Actor | Precondition | Priority |
|---|---|---|---|---|
| UC-R1 | Research before deciding | Developer | the Idea stage passed its gate | M |
| UC-R2 | Look up a tool's current version | Developer, package registries | none | M |

## Descriptions

### UC-R1 Research before deciding
- **Actor:** Developer. **Precondition:** the Idea stage passed its gate.
- **Main flow:** what you don't know yet → which patterns apply → the tools you're considering, and
  the trade-offs between them → what others tried and where they got stuck → your sources → the
  current version of each tool you named (UC-R2) → `docs/research.md` → the gate: can you sketch
  the folder structure?
- **Alternatives:** you can't sketch it yet → the stage stays open, and you add to the notes or
  re-run it.

### UC-R2 Look up a tool's current version
- **Actor:** Developer; the package registries. **Precondition:** none.
- **Main flow:** a tool's name, from the Research stage or `groundwork versions <tool>...` → its
  registry is asked for the latest stable version → the version and today's date.
- **Alternatives:** no network, or the registry doesn't answer → "not checked", never a guess. The
  name exists on more than one registry → it asks which, or you write it as `npm:react`,
  `pypi:fastapi`, `crates:clap` or `github:owner/repo`. Not found anywhere → "not found", so a
  misspelled name is caught.
