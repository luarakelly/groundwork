# Feature loop: user stories

Priority: **M** must (the MVP) · **S** should · **C** could.

## US-L1 Begin with the walking skeleton and the app shell (S) · UC-L1

As a developer, I want the first two slices chosen for me, so that every layer is proven to connect
before the first feature.

- Given no slice is done, when I run `groundwork feature new`, then S0, the walking skeleton, is
  offered.
- Given S0 is done, then SH, the app shell, is offered. Given the project has no client, then SH
  is skipped.

## US-L2 Pick the next story in order (S) · UC-L2

As a developer, I want the stories that aren't done listed in priority order, so that the MVP comes
first.

- The list shows only stories not done yet: MVP first, then S, then C.
- Each line shows the story's ID, title and priority.

## US-L3 Be interviewed, not handed a blank page (S) · UC-L3

As a developer, I want a feature defined through a few questions at a time, with what's decided
shown first, so that I'm never asked something I already answered.

- Before the first question, it shows the scope rule, the "out of scope" list and the feature's
  stories.
- Each round has at most four questions, each with two to four options and a recommended one.
- Given an answer that breaks the scope rule, then it's shown next to the rule and asked again.
- The interview ends with a summary. Given I don't approve it, then nothing is written.

## US-L4 Plan the slice in the feature's documents (S) · UC-L4

As a developer, I want the feature's data model, architecture and slice written from the interview,
so that building never needs a structural decision.

- Given the approved summary, then `data-model.md`, `architecture.md` and the slice's table in
  `vertical-slices.md` are written.
- The slice table has a row for each layer: Contract, Migration, Domain, Service, Adapters, Client,
  Tests.

## US-L5 Start a slice only on a clean base (S) · UC-L5

As a developer, I want a slice to start from an up-to-date `main` with the earlier slices merged,
so that slices don't pile up on each other.

- It runs `git fetch` and `gh pr list` first. Given an earlier slice's pull request isn't merged,
  then it stops and names it.
- The branch is `feat/<slice-ids>-<topic>`, from an up-to-date `main`.
- Each acceptance criterion gets an empty test named after it.

## US-L6 Finish a slice when every criterion has a passing test (S) · UC-L6

As a developer, I want the slice gate checked for me, so that "done" means tested.

- Given a criterion without a test, or a failing test, then it's named and the slice stays open.
- Given `just check` passes and every criterion has a passing test, then the gate passes.

## US-L7 Record what reality changed (S) · UC-L6

As a developer, I want to be asked what differed from the plan, so that the reasons survive the
slice.

- When a slice passes its gate, it asks what differed from the plan.
- My answers are written under "Decisions made while building it" in the slice's section of
  `vertical-slices.md`.

## US-L8 Open the pull request with the right description (S) · UC-L6

As a developer, I want the pull request written from the slice, so that the reviewer knows what to
check.

- `gh pr create` runs with a description: what the slice does, which decisions to check, how to
  test it by hand, and which checks ran.
