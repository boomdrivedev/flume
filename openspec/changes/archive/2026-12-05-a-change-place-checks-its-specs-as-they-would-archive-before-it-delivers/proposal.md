# A change place checks its specs as they would archive before it delivers

## Why

A change place's construct runs `openspec validate <name> --strict`
before it commits, and that check passes a requirement that the archive
then refuses or writes into a spec that `root:specs` fails, such as a
MODIFIED requirement past 500 characters. So the place finds such a
requirement only at verify, when `root:changes` or `openspec archive`
runs, and the change goes back to code
(signal 2026-12-06-boomdrive-design-3511b78b/01). `root:changes` already
checks each open change as it would archive
(`each-open-change-is-validated-as-it-would-archive-alone-against-the-trees-specs`,
`open-changes-archive-cleanly`). No rule tells the construct, or a code
stage that writes specs, to run it before they commit.

## What Changes

- **flume's OpenSpec rules name `root:changes` for specs.** Under
  `rules.specs`, `openspec/config.yaml` gets a rule: before you commit a
  change's specs, run `root:changes` and fix each requirement it
  refuses, and a requirement, as the archive writes it, holds 500
  characters or less.
- **A task that edits a spec names `root:changes`.** Under
  `rules.tasks`, `openspec/config.yaml` gets a rule: a task that edits a
  spec names `moon run root:changes` as its check.
- **No new version of a kind.** The construct of flume's own change@5
  writes each part from `openspec instructions <part>`, and the
  instructions carry the repository's rules, which bind what the
  construct writes. The code stage reads the same rules where it writes
  a spec. So the check reaches every change place of flume's at
  construct and at code. change@5 is unchanged, and
  `flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands` and
  `each-next-version-of-a-family-kind-is-a-statechart-kind` hold as
  they are.
- **flume's tree alone.** The other repositories of the family get the
  same two rules in chores of their own.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None. No requirement of `openspec/specs/` says what flume's OpenSpec
rules hold, so the change carries no spec delta and its
`.openspec.yaml` sets `skip_specs: true`.

## Impact

- `openspec/config.yaml`: one rule under `rules.specs` and one under
  `rules.tasks`.
- No code, crate, kind, prompt, moon task or spec changes. `root:changes`
  and `check-changes.sh` stay as they are.
