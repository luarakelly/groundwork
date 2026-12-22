# Workflow: user stories

Priority: **M** must (the MVP) · **S** should · **C** could.

## US-W1 Start a project in a folder (M) · UC-W1

As a developer, I want to start a new project with one command, so that I begin at the scope
instead of with an empty folder.

- Given an empty folder that is a git repository, when I run `groundwork init`, then
  `groundwork.yaml` is created and the first question of stage 0 · Scope is shown.
- Given a folder that isn't a git repository, then it asks to run `git init`. If I say no, it stops
  without writing anything.
- Given the folder already has a `groundwork.yaml`, then it offers to continue it, and never
  overwrites it.

## US-W2 Answer one question at a time (M) · UC-W2

As a developer, I want each stage to ask one question at a time with a recommended option, so that
I make decisions instead of facing an empty template.

- Each question shows its options, with the recommended one preselected.
- Given a question depends on an earlier answer (server questions when the project has no server),
  then it isn't asked.
- Given I give an answer that breaks its rule, then I see why, and the same question is asked again.
- Given I answer the last question of a stage, then its answers are in `groundwork.yaml` and the
  files it wrote are listed.

## US-W3 Stop in the middle and lose nothing (M) · UC-W2, UC-W4

As a developer, I want to stop at any question and continue later, so that a stage doesn't have to
be finished in one sitting.

- Given I quit in the middle of a stage, then the answers I already gave are kept in
  `groundwork.yaml`, and the stage is marked open.
- Given I run `groundwork init` again in that project, then it continues at the first open stage,
  with my earlier answers kept.

## US-W4 A stage only ends when its gate is answered (M) · UC-W3

As a developer, I want each stage to end with its gate question, so that I don't build on a stage
that isn't resolved.

- Given a stage's files are written, then its gate question is asked.
- Given I answer no, then the next stage doesn't start, and `groundwork status` shows the stage as
  open.
- Given I answer yes, then the next stage is unlocked.

## US-W5 Re-run a stage without losing my edits (M) · UC-W5

As a developer, I want to change an earlier answer and regenerate its documents, so that the plan
can change without me copying my edits back by hand.

- Given I re-run a stage, then each question shows my earlier answer as its default.
- Given I edited a generated file by hand and the new version changes a different part, then both
  changes are in the file.
- Given both changed the same lines, then the file has conflict markers, the conflict is listed, and
  the stage stays open until the markers are gone.
- Before anything is written, the diff of each file is shown.

## US-W6 Set up a project from a file (M) · UC-W6

As a developer, I want to answer every question from a file, so that I can repeat a setup and test
groundwork in CI.

- Given a complete answers file, when I run `groundwork init --answers <file>`, then no question is
  asked and every stage's files are written.
- Given the file is missing an answer, then it stops, names the question, and writes nothing.

## US-W7 Know which tools are missing (M) · UC-W7

As a developer, I want to check my machine has the tools the generated project needs, so that the
foundation doesn't fail halfway.

- `groundwork doctor` lists git, gh, just, Docker and act, each with its version or "missing".
- For each missing tool, it shows how to install it.
- Given gh isn't signed in, then it says so and suggests `gh auth login`.

## US-W8 See where I am and what's next (M) · UC-W8

As a developer, I want one command that shows my progress, so that I know the next step after a
break.

- `groundwork status` shows each stage as done, open or not started.
- It shows the open stage's gate, and the next step as a command I can copy.
