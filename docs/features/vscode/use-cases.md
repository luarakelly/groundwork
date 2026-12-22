# VS Code: use cases

Later (M9): the same questions as forms in VS Code. The extension calls the same groundwork
program in its JSON mode, so there's one engine and two ways to use it.

```mermaid
flowchart LR
  D(("👤 Developer"))
  subgraph vscode["groundwork: VS Code"]
    UC1(["UC-V1 Answer a stage in a form"])
    UC2(["UC-V2 Preview the files before they're written"])
    UC3(["UC-V3 See where I am"])
  end
  D --- UC1 & UC2 & UC3
  UC2 -. «extend» .-> UC1
```

| ID | Use case | Actor | Precondition | Priority |
|---|---|---|---|---|
| UC-V1 | Answer a stage in a form | Developer | the extension and groundwork are installed | C |
| UC-V2 | Preview the files before they're written | Developer | a stage's answers are complete | C |
| UC-V3 | See where I am | Developer | a started project is open | C |

## Descriptions

### UC-V1 Answer a stage in a form
- **Main flow:** a command in VS Code → the extension asks groundwork for the stage's questions, as
  JSON → they're shown as a form (choices, text, yes/no) → the answers go back to groundwork, which
  writes the files exactly as in the terminal.
- **Alternatives:** groundwork isn't installed → the extension says so, with how to install it.

### UC-V2 Preview the files before they're written
- **Main flow:** before writing, each file and its diff open in VS Code's diff view → you accept,
  and they're written.

### UC-V3 See where I am
- **Main flow:** a side panel shows each stage as done, open or not started, and opens the open
  stage's form.
