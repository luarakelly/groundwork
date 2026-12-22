# Planning: user stories

Priority: **M** must (the MVP) · **S** should · **C** could.

## US-P1 Decide the scope before the idea (M) · UC-P1

As a developer, I want to say what kind of project this is and how big it is first, so that it gets
as much process as it deserves, and no more.

- The stage asks the kind, the users and owner, where it runs, the risks, the rigour and the size.
- The size question shows each size with its expected lines of code and its shape.
- Given I answer, then `docs/scope.md` has one section per answer.
- Given the size is small, then later stages skip the questions marked for larger projects.

## US-P2 Turn the idea into actions and limits (M) · UC-P2

As a developer, I want to write the idea as actions, limits and one scope rule, so that every later
feature can be checked against it.

- The stage asks the problem, the users and roles, the core actions, what it won't do, and the scope
  rule.
- Given I answer, then `docs/idea.md` lists the actions and the "won't do" list, and the first
  paragraph of `README.md` states the problem and who it's for.
- Given each app, then `apps/<app>/docs/README.md` has the scope rule and the "out of scope" list.
- Given `README.md` already exists, then only groundwork's section changes.

## US-P3 Write use cases one at a time and get the diagram (M) · UC-P3

As a developer, I want to describe each use case in a few fields and get the diagram drawn for me,
so that I never draw a diagram by hand.

- Each feature is asked for a name and a one-letter prefix. A prefix already used is refused.
- Each use case is asked for its actor, goal, precondition, main flow, alternatives and relations.
- Given the answers, then `use-cases.md` has a Mermaid flowchart with every actor and use case and
  each «include» and «extend», a summary table, and one description per use case.
- The use cases are numbered UC-<prefix>1, UC-<prefix>2… in the order I wrote them.
- The diagram renders on GitHub and in VS Code's Markdown preview.

## US-P4 Write stories whose criteria become tests (M) · UC-P4

As a developer, I want each story to have acceptance criteria and a priority, so that "done" is
decided before the code.

- For each use case, it asks for one story or more, in "As a… I want… so that…" form.
- A story can't be saved without at least one acceptance criterion.
- Each story has a priority: M, S or C.
- Given the answers, then `user-stories.md` has each story numbered to match its use case (US-A1 ·
  UC-A1), with its criteria as a list.
- Given a use case without a story, then the gate names it.

## US-P5 Choose the MVP and describe every page (M) · UC-P5

As a developer, I want to choose the MVP stories and describe each page's layout and states, so that
empty and error states are decided before any component exists.

- It lists every story, and I choose the MVP ones. `docs/mvp.md` lists them by feature.
- Each page or modal gets `docs/pages/<page>.md` with four sections: layout, states, interactions
  and mockup elements.
- The states section always has loading, empty, error and normal. Given one is left blank, then
  the gate names it.
- Each mockup element is marked built now, or disabled with "Coming soon".

## US-P6 Choose the options once (M) · UC-P6

As a developer, I want to choose the platform and the options once, so that later stages only ask
what applies.

- The stage asks the platform, then languages, themes, animations, offline use and login.
- Given the answers, then `docs/architecture.md` has an options section listing each one.
- Given the platform has no server, then no server or database question is asked later.
