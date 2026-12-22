# Documentation and reflection: user stories

Priority: **M** must (the MVP) · **S** should · **C** could.

## US-A1 One index of every document (S) · UC-A1

As a developer, I want every document linked from one place, so that anyone can find the plan.

- `docs/README.md` links every document, grouped by stage and by feature.
- Running the stage again updates the index without losing what I added to it.

## US-A2 See what's missing from the documentation (S) · UC-A1

As a developer, I want the gaps listed, so that the documentation matches the code.

- The list names each finished slice without a "Decisions made while building it" list.
- It names each ✅ marker whose file is gone, each page with a blank state, and each use case
  without a story.
- Given nothing is missing, then it says so.

## US-A3 Reflect while it's fresh (S) · UC-A2

As a developer, I want four reflection questions when a project is done, so that the next project
starts better.

- The stage asks what the plan got right, where the estimate broke, what I'd do differently, and
  what should change the next start.
- `docs/reflection.md` has one section per question.

## US-A4 Turn the reflection into a better start (C) · UC-A3

As a developer, I want groundwork to offer to save what changed, so that the next project begins
from what I learned.

- Given the tree now differs from the structure it started from, then it offers to save it as a
  structure (US-T1).
- Given I decline, then nothing is saved.
