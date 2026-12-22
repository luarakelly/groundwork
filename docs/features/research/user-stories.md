# Research: user stories

Priority: **M** must (the MVP) · **S** should · **C** could.

## US-R1 Keep my research in one bounded document (M) · UC-R1

As a developer, I want my research to have a fixed shape and an end, so that it informs decisions
instead of going on forever.

- The stage asks for open questions, patterns, the tools I'm considering and their trade-offs, what
  others tried, and sources.
- Given the answers, then `docs/research.md` has one section for each.
- The gate asks: can you sketch the folder structure? Given I answer no, then the stage stays open.

## US-R2 Get every tool's current version, with the date (M) · UC-R1, UC-R2

As a developer, I want the current version of each tool I name looked up for me, so that no version
is written from memory.

- Given I name a tool in the Research stage, then `docs/research.md` lists its latest stable
  version and the date it was checked.
- `groundwork versions react fastapi clap` prints each tool's registry, latest stable version and
  today's date.
- Given a prefix (`npm:`, `pypi:`, `crates:`, `github:`), then only that registry is asked.
- Given a name found on more than one registry and no prefix, then it asks which one.

## US-R3 Never get a guessed version (M) · UC-R2

As a developer, I want a lookup that fails to say so, so that a wrong version never looks checked.

- Given there's no network, then the version is written as "not checked".
- Given the tool exists on no registry, then it's written as "not found".
- Given a version that was "not checked", when I look it up again with the network, then the
  version and date replace it.
