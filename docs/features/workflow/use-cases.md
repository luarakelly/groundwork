# Workflow: use cases

How you move through groundwork: starting a project, answering a stage, passing its gate, stopping
and continuing, and re-running a stage without losing your edits. Every other feature runs inside
this one.

```mermaid
flowchart LR
  D(("👤 Developer"))
  subgraph workflow["groundwork: Workflow"]
    UC1(["UC-W1 Start a project"])
    UC2(["UC-W2 Answer a stage"])
    UC3(["UC-W3 Pass a gate"])
    UC4(["UC-W4 Continue another day"])
    UC5(["UC-W5 Re-run a stage"])
    UC6(["UC-W6 Set up from an answers file"])
    UC7(["UC-W7 Check the tools"])
    UC8(["UC-W8 See where I am"])
    M(["Merge with my edits"])
  end
  D --- UC1 & UC2 & UC4 & UC5 & UC6 & UC7 & UC8
  UC1 -. «include» .-> UC2
  UC2 -. «include» .-> UC3
  UC5 -. «include» .-> M
  UC6 -. «extend» .-> UC1
  UC4 -. «include» .-> UC8
```

| ID | Use case | Actor | Precondition | Priority |
|---|---|---|---|---|
| UC-W1 | Start a project | Developer | a folder for the project | M |
| UC-W2 | Answer a stage | Developer | the project is started; the stage before it passed its gate | M |
| UC-W3 | Pass a gate | Developer | a stage's files are written | M |
| UC-W4 | Continue another day | Developer | a `groundwork.yaml` from an earlier session | M |
| UC-W5 | Re-run a stage | Developer | the stage was run before | M |
| UC-W6 | Set up from an answers file | Developer, CI | an answers file | M |
| UC-W7 | Check the tools | Developer | none | M |
| UC-W8 | See where I am | Developer | a started project | M |

## Descriptions

### UC-W1 Start a project
- **Actor:** Developer. **Precondition:** a folder for the project, empty or not.
- **Main flow:** `groundwork init` → it checks the folder is a git repository → creates
  `groundwork.yaml` → starts stage 0 · Scope (UC-W2).
- **Alternatives:** not a git repository → it offers to run `git init`, and stops if you refuse.
  `groundwork.yaml` already exists → it offers to continue (UC-W4) instead of starting over.

### UC-W2 Answer a stage
- **Actor:** Developer. **Precondition:** the stage before passed its gate.
- **Main flow:** it shows the stage's questions one at a time, the recommended option preselected →
  questions that depend on an earlier answer appear only when they apply → when the stage's last
  question is answered, the answers are saved in `groundwork.yaml` and the stage's files are written
  → it lists the files it wrote and stops for you to review them → the gate (UC-W3).
- **Alternatives:** an answer fails its rule (empty, too long, not a number) → it says why and asks
  again. You quit in the middle → the answers so far are kept, and the stage stays open.

### UC-W3 Pass a gate
- **Actor:** Developer. **Precondition:** the stage's files are written.
- **Main flow:** it asks the stage's gate question → you answer yes → the next stage is unlocked.
- **Alternatives:** you answer no → the stage stays open, and it reminds you that you can edit the
  files or re-run the stage. A gate groundwork checks itself (Foundation, each slice) fails → it
  shows what failed, and the stage stays open.

### UC-W4 Continue another day
- **Actor:** Developer. **Precondition:** a `groundwork.yaml` from an earlier session.
- **Main flow:** `groundwork init` (or `groundwork stage <name>`) in the project → it shows where
  you are (UC-W8) → it continues at the first open stage, with your earlier answers kept.

### UC-W5 Re-run a stage
- **Actor:** Developer. **Precondition:** the stage was run before.
- **Main flow:** `groundwork stage <name>` → each question shows your earlier answer as the default
  → the stage's files are generated again → each one is merged with your version and with the copy
  groundwork last wrote (kept in `.groundwork/`) → it shows the diff → it writes the merged files.
- **Alternatives:** a merge conflict → the file gets conflict markers, the conflicts are listed, and
  the stage stays open until no markers are left. A later stage depends on a changed answer → it
  says which stages to re-run.

### UC-W6 Set up from an answers file
- **Actor:** Developer, or a CI job. **Precondition:** an answers file.
- **Main flow:** `groundwork init --answers <file>` → every question is answered from the file,
  with no prompt → the files are written → the gates it can check are checked.
- **Alternatives:** an answer is missing or not allowed → it stops and names the question, and
  writes nothing. It never guesses an answer.

### UC-W7 Check the tools
- **Actor:** Developer. **Precondition:** none.
- **Main flow:** `groundwork doctor` → it lists git, gh, just, Docker and act, each with its
  version, or "missing" and how to install it.
- **Alternatives:** gh is installed but not signed in → it says so, and suggests `gh auth login`.

### UC-W8 See where I am
- **Actor:** Developer. **Precondition:** a started project.
- **Main flow:** `groundwork status` → the stages done, the open stage and its gate, and the next
  step as a command you can copy.
