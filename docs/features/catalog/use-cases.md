# Catalog: use cases

The catalog is what groundwork knows about each stack: its mapping onto the standard layers, its
templates, its commands and its pinned versions. The first stack is Twinora's: a React + Vite +
TypeScript client, a FastAPI server and SQLite.

```mermaid
flowchart LR
  D(("👤 Developer"))
  CI(("⚙️ groundwork's CI"))
  R(("⚙️ Package registries"))
  subgraph catalog["groundwork: Catalog"]
    UC1(["UC-K1 Choose the stack"])
    UC2(["UC-K2 Find outdated versions"])
    UC3(["UC-K3 Check every stack works"])
    UC4(["UC-K4 Use my own catalog over the default"])
    V(["Look up the current version"])
  end
  D --- UC1 & UC2 & UC4
  CI --- UC3
  UC1 -. «include» .-> V
  UC2 -. «include» .-> V
  V --- R
```

| ID | Use case | Actor | Precondition | Priority |
|---|---|---|---|---|
| UC-K1 | Choose the stack | Developer | the Options stage passed its gate | M |
| UC-K2 | Find outdated versions | Developer | none | M |
| UC-K3 | Check every stack works | groundwork's CI | a change to the catalog, or the weekly schedule | M |
| UC-K4 | Use my own catalog over the default | Developer | an entry in my catalog folder | S |

## Descriptions

### UC-K1 Choose the stack
- **Actor:** Developer. **Precondition:** the Options stage passed its gate.
- **Main flow:** for each part of the project (client, server, contracts, database), it offers only
  the stacks that fit the platform and the parts → you choose one, and give the reason → each
  version is looked up again → `docs/tech-stack.md` (each choice, its reason and its checked
  version) and one decision record per choice in `docs/adr/`.
- **Alternatives:** no stack in the catalog fits a part → it says which part, and suggests
  teaching one (UC-T2). The database: it recommends SQLite or PostgreSQL from the scope (one
  machine and few users, or hosted with several users), and you can choose the other.

### UC-K2 Find outdated versions
- **Actor:** Developer. **Precondition:** none.
- **Main flow:** `groundwork catalog outdated` → every version the catalog pins is looked up → a
  table of the ones behind: stack, tool, pinned version, current version.
- **Alternatives:** none behind → it says so. A lookup fails → that tool is listed as "not
  checked".

### UC-K3 Check every stack works
- **Actor:** groundwork's CI. **Precondition:** a change to the catalog, or the weekly schedule.
- **Main flow:** for each stack and combination, a project is set up from its answers file (UC-W6)
  → that project's `just check` runs → the run passes when every project passes.
- **Alternatives:** a project fails → the run fails and names the stack and the failing recipe.

### UC-K4 Use my own catalog over the default
- **Actor:** Developer. **Precondition:** an entry in my catalog folder.
- **Main flow:** groundwork reads the catalog built into it, then my catalog folder → an entry of
  mine with the same name replaces the built-in one → stage 7 offers mine.
- **Alternatives:** my entry doesn't match the catalog's schema → it names the file and the field,
  and uses the built-in entry.
