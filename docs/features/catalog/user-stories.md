# Catalog: user stories

Priority: **M** must (the MVP) · **S** should · **C** could.

## US-K1 Choose from stacks that fit, and record why (M) · UC-K1

As a developer, I want to choose each part's stack from the ones that fit, with the reason written
down, so that the decision can be checked later.

- Given the platform is a web app with a server, then the client choices are client stacks and the
  server choices are server stacks.
- Given the project has no server, then no server or database stack is offered.
- Each choice asks for its reason.
- Given my choices, then `docs/tech-stack.md` lists each one with its reason and its version
  checked today, and `docs/adr/` has one decision record per choice.

## US-K2 Get a database recommendation from the scope (M) · UC-K1

As a developer, I want SQLite or PostgreSQL recommended from what I said in the scope, so that the
database fits how the app runs.

- Given one machine and one user or a few, then SQLite is recommended.
- Given a hosted app with several users writing at once, or real users' data, then PostgreSQL is
  recommended.
- I can choose the one that isn't recommended, and the decision record says so.

## US-K3 Set up Twinora's stack end to end (M) · UC-K1

As a developer, I want the first stack to be the one my standard came from, so that groundwork's
first project looks like Twinora.

- The catalog has a React + Vite + TypeScript client, a FastAPI server and SQLite.
- Given I choose them, then the generated project's layers and folder names match the architecture
  standard's mapping for these stacks.

## US-K4 See which pinned versions are behind (M) · UC-K2

As a developer, I want one command that compares the catalog's versions with the registries, so
that the catalog doesn't quietly fall behind.

- `groundwork catalog outdated` prints a table of stack, tool, pinned version and current version,
  for the ones behind only.
- Given nothing is behind, then it says "Everything is up to date".
- Given a lookup fails, then that tool is listed as "not checked".

## US-K5 Never be offered a stack that's broken (M) · UC-K3

As a developer, I want every stack tested before I can choose it, so that a new project's
foundation passes the first time.

- groundwork's CI sets up one project per stack combination from an answers file, and runs its
  `just check`.
- It runs on every change to the catalog, and once a week.
- Given one project fails, then the run fails and names the stack and the recipe.

## US-K6 Replace a built-in stack with my own (S) · UC-K4

As a developer, I want my own version of a stack to win over the built-in one, so that I can change
it without rebuilding groundwork.

- Given my catalog folder has an entry named like a built-in one, then stage 7 offers mine.
- Given my entry breaks the catalog's schema, then the file and field are named, and the built-in
  entry is used.
