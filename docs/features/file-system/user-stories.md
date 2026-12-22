# File system: user stories

Priority: **M** must (the MVP) · **S** should · **C** could.

## US-F1 Edit the suggested tree in my own editor (M) · UC-F1

As a developer, I want the suggested tree as a text file I can edit, so that I decide the structure
with the tools I already use.

- Given the Stack stage passed, then `docs/filesystem.md` has the suggested tree, with one comment
  per folder and a ✅, 🎯 or ○ marker on each line.
- The file opens in `$VISUAL`, then `$EDITOR`, then `code --wait`. Given none is set, then it asks
  which editor to use and saves the answer.
- Given I saved a structure for this kind of project (US-T1), then the suggestion is mine.

## US-F2 Be told exactly which line is wrong (M) · UC-F1

As a developer, I want a mistake in my edited tree pointed out where it is, so that I fix it without
starting over.

- Given a line with bad indentation, or a name a file system can't use, then the file opens again
  with the problem written above that line.
- Given every line is valid, then the tree is shown back for me to confirm.

## US-F3 Get exactly the tree I kept, and nothing else (M) · UC-F2

As a developer, I want `groundwork apply` to create exactly what's in my tree, so that there are no
surprise folders.

- Before anything is created, the list of files is shown, and nothing happens until I confirm.
- Every file in the tree is created, with a placeholder. A folder with no file in it isn't created.
- Given a file already exists, then it's not changed, and it's listed as skipped.

## US-F4 See which planned files exist (S) · UC-F3

As a developer, I want the tree's markers to follow the real files, so that `docs/filesystem.md`
stays true.

- Given a file marked 🎯 or ○ now exists, when I run `groundwork status`, then its marker becomes ✅.
- Given a file marked ✅ is gone, then `groundwork status` lists it.
