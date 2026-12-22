# File system: use cases

Stage 8 suggests the project's file tree from the architecture standard and your answers. You edit
it as text, and groundwork creates exactly what you kept.

```mermaid
flowchart LR
  D(("👤 Developer"))
  E(("⚙️ My editor"))
  subgraph fs["groundwork: File system"]
    UC1(["UC-F1 Edit the suggested tree"])
    UC2(["UC-F2 Create the tree"])
    UC3(["UC-F3 Keep the markers true"])
  end
  D --- UC1 & UC2 & UC3
  UC1 --- E
  UC2 -. «extend» .-> UC1
```

| ID | Use case | Actor | Precondition | Priority |
|---|---|---|---|---|
| UC-F1 | Edit the suggested tree | Developer, my editor | the Stack stage passed its gate | M |
| UC-F2 | Create the tree | Developer | an edited `docs/filesystem.md` | M |
| UC-F3 | Keep the markers true | Developer | a created tree | S |

## Descriptions

### UC-F1 Edit the suggested tree
- **Actor:** Developer; my editor. **Precondition:** the Stack stage passed its gate.
- **Main flow:** the tree is built from the standard, the size, the parts and the stacks (or from a
  structure I saved, UC-T1) → it's written to `docs/filesystem.md`, one comment per folder and a
  marker on each line (✅ exists · 🎯 MVP · ○ later) → it opens in my editor (`$VISUAL`,
  `$EDITOR`, or `code --wait`) → I add, remove and rename lines, then save and close → it's checked
  → it's shown back for me to confirm.
- **Alternatives:** a line can't be read (bad indentation, a name a file system can't use) → the
  file opens again with the problem written above that line. No editor is set → it asks which one
  to use, and remembers it.

### UC-F2 Create the tree
- **Actor:** Developer. **Precondition:** an edited `docs/filesystem.md`.
- **Main flow:** `groundwork apply` → it lists what it will create → I confirm → every file is
  created, with a placeholder; a folder is created only when it has a file.
- **Alternatives:** a file already exists → it's kept as it is, and listed as skipped.

### UC-F3 Keep the markers true
- **Actor:** Developer. **Precondition:** a created tree.
- **Main flow:** `groundwork status` → each line whose file exists gets ✅ in `docs/filesystem.md`.
- **Alternatives:** a file marked ✅ no longer exists → it's listed, and the documentation stage
  names it.
