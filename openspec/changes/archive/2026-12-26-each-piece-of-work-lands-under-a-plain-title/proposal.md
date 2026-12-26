# Proposal

## Why

Release notes are made from the first line of each landing. flume submits a place with no line of its own, so a landing reads `chore(land): #396 change/flume-decides-each-change-of-a-place-in-one-function`, and the notes have nothing to say of the work. sluice already writes a submit's Conventional subject as the landing's first line, and weir's kinds already hold the type that they land as, `lands_as`. What is missing is that flume submits under them.

## What Changes

- `flume launch` takes `--title <title>`, one line that a reader of the release notes understands. The `launch` tool over MCP takes `title`, so a runner's launch gives it too. A title that is not one line of 1 to 200 characters refuses the launch before anything is made.
- flume keeps the title with the place, and reads `lands_as` from the place's kind.
- flume submits each place under `<type>: <title>`. Where the launch gave no title, the title is the place's name in words. Where the kind gives no type, the type is `chore`.
- A fix whose base is not the repository's default branch, such as a fix of a bolt, lands as `chore`.
- A title that starts with a type of its own keeps it.
- A base place, such as a bolt, and a take give no subject.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `launching`: a launch may carry a title, which its place keeps.
- `command-line`: `flume launch` and the `launch` tool take a title.
- `kinds-profile`: the type that a kind lands as is read through weir's crate.
- `place-submitter`: a place is submitted under its type and its title.
- `merge-queue-profile`: sluice's submit ask carries the subject.

## Impact

- The crates `flume-seams`, `flume-core`, `flume-fakes`, `flume-conformance` and `flume`; the plugin's `launch` command; the site's pages on commands, kinds and the merge queue.
- No schema of an event or of flume host's socket changes, and no dependency moves.
- flume's own kinds gain `lands_as` in work beside this one, which owns their files. Until a place runs such a kind, it lands as `chore: <title>`.
