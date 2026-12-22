# Learning: use cases

groundwork learns without AI: it saves a real example of yours and suggests it next time. Everything
it learns is a Markdown or YAML file with a version and a changelog.

```mermaid
flowchart LR
  D(("👤 Developer"))
  CI(("⚙️ groundwork's CI"))
  subgraph learning["groundwork: Learning"]
    UC1(["UC-T1 Save a structure"])
    UC2(["UC-T2 Teach a stack"])
    UC3(["UC-T3 Manage what it learned"])
    VS(["Version and changelog"])
  end
  D --- UC1 & UC2 & UC3
  CI --- UC2
  UC1 -. «include» .-> VS
  UC2 -. «include» .-> VS
```

| ID | Use case | Actor | Precondition | Priority |
|---|---|---|---|---|
| UC-T1 | Save a structure | Developer | a project whose structure I like | S |
| UC-T2 | Teach a stack | Developer, groundwork's CI | a working project in that stack | S |
| UC-T3 | Manage what it learned | Developer | something learned | C |

## Descriptions

### UC-T1 Save a structure
- **Main flow:** `groundwork learn structure <name> --from <path>` → it reads the project's tree,
  skipping what `.gitignore` skips → you choose global or this project only → it's saved, at version
  1 → the next project of that kind starts from it (UC-F1).
- **Alternatives:** a structure with that name exists → it shows the diff and asks to update it →
  the version goes up by one, and the changelog says what changed.

### UC-T2 Teach a stack
- **Main flow:** `groundwork learn stack <name> --from <path>` → it recognises what it can: build
  files (`package.json`, `pyproject.toml`, `Cargo.toml`, `pom.xml`), the layout, the linter and
  formatter configs, the CI workflows → it asks you for the rest: the install, build, test, lint
  and format commands, and which names become blanks (the project's name becomes `{{name}}`) → it's
  saved as a draft → groundwork's CI sets up a project from it and runs `just check` → it passes,
  and the stack joins the catalog.
- **Alternatives:** nothing is recognised → every field is asked. The check fails → it stays a
  draft, and the failing recipe is named.

### UC-T3 Manage what it learned
- **Main flow:** `groundwork learned` lists every saved structure and stack, with its version,
  scope and file → each one is a file you can read, edit or delete.
