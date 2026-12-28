# Proposal

## Why

A base place, such as a bolt, gives sluice no subject, so its landing on main reads `chore(land): #2 bolt/flume-next`: a branch's name, which says nothing of what the work was for. Its launch can already carry a title, and flume already keeps it. main's history and a version's notes must read as what was done.

## What Changes

- flume submits a base place under the title that its launch gave, as `chore(bolt): <title>`, such as `chore(bolt): people sign in with a passkey`. This holds for each way its caller asks: a retry of its submission and a request to merge.
- The type is `chore(bolt)` whatever type the base place's kind lands as and whatever its base is. The units on its branch landed under their own lines, so the notes name each unit once.
- A title with a type of its own is the whole line, for a base place as for any other place. A base place lands as a feature or a fix only where its title says so.
- A base place whose launch gave no title gives no subject, and so does a take of its base.
- The help of `flume launch`, the `launch` tool and the site say what a title does for a base place.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `place-submitter`: a base place is submitted under its launch's title, and gives no subject only where its launch gave none.
- `merge-queue-profile`: sluice's submit ask of a branch by name carries the subject that it is given.
- `command-line`: the help says what a title does for a base place.

## Impact

- `flume-core` makes the subject; `flume-conformance` and `flume` gain tests; `flume-seams` and the sluice profile change in their comments alone.
- The site's pages on the merge queue, on kinds and on commands.
- No schema, setting, stored file or dependency changes. A base place that stands now lands under the title that its launch gave, where it gave one.
