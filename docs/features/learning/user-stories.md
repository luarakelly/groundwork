# Learning: user stories

Priority: **M** must (the MVP) · **S** should · **C** could.

## US-T1 Save my structure, and get it next time (S) · UC-T1

As a developer, I want to say "I prefer this structure for a landing page" and have it suggested
next time, so that each project starts from my own way of working.

- `groundwork learn structure landing-page --from ./my-site` saves the tree, without anything
  `.gitignore` skips.
- I'm asked whether it's global or for this project only.
- Given a saved landing-page structure, when the next landing page reaches stage 8, then the
  suggested tree is mine.

## US-T2 Update a saved structure with a version (S) · UC-T1

As a developer, I want updating a structure to keep its history, so that I can see what changed and
when.

- Given a structure with that name exists, then the diff is shown and I'm asked to update it.
- Given I confirm, then its version goes up by one and its changelog has a line saying what changed.

## US-T3 Teach it a stack from a real project (S) · UC-T2

As a developer, I want to teach groundwork a stack it doesn't know from a project that already uses
it, so that it can set that stack up for me next time.

- Given a project with `pom.xml`, then Java with Maven is recognised, and the commands it can guess
  are offered as defaults.
- I'm asked for each command it couldn't find, and which names become blanks.
- The stack is saved as a draft and isn't offered in stage 7 yet.

## US-T4 A taught stack is offered only once it works (S) · UC-T2

As a developer, I want a taught stack tested before it's offered, so that it can't break a new
project.

- groundwork's CI sets up a project from the draft and runs its `just check`.
- Given it passes, then the stack is offered in stage 7. Given it fails, then it stays a draft and
  the recipe is named.

## US-T5 See and change everything it learned (C) · UC-T3

As a developer, I want what groundwork learned to be plain files, so that I can read, edit or delete
any of it.

- `groundwork learned` lists each structure and stack with its version, scope and file path.
- Given I delete one of those files, then it's no longer suggested.
