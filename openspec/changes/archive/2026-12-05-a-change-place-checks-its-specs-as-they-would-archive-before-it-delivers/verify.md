# Verify

The verify stage's report on
`change/a-change-place-checks-its-specs-as-they-would-archive-before-it-delivers`
at `1fa4f92ef`, cut from
`bolt/a-change-place-checks-its-specs-before-it-delivers`.

## Verdict

The whole checks pass and the work holds. The change is ready to
archive.

## The whole checks

`devenv shell -- sluice exec bolt/a-change-place-checks-its-specs-before-it-delivers`,
run once: exit 0.

sluice ran the checks the worktree's own changes affect since `0f38da7`
on the base. That is one task, `root:format` (treefmt over 1578 files,
487 formatted, 0 changed), which passed. sluice recorded the result
under its key for `1fa4f92`.

## OpenSpec

- `openspec instructions apply --change a-change-place-checks-its-specs-as-they-would-archive-before-it-delivers --json`:
  `state` is `all_done`, 2 of 2 tasks complete, 0 remaining.
- `openspec validate a-change-place-checks-its-specs-as-they-would-archive-before-it-delivers --strict`:
  the change is valid, exit 0. OpenSpec reads `skip_specs: true` in
  `.openspec.yaml` and accepts zero deltas.

## Tasks

- **1.1** `openspec instructions specs --change <name> --json` gives two
  rules. The first is the rule that was there. The second is design 2's
  `rules.specs` rule word for word: "Before you commit a change's specs,
  run the repository's check of each open change as it would archive
  (`moon run root:changes` in the shell) and fix each requirement it
  refuses. A requirement, as the archive writes it, holds 500 characters
  or less." Done.
- **1.2** `openspec instructions tasks --change <name> --json` gives six
  rules. The last one is design 2's `rules.tasks` rule word for word: "A
  task that edits a spec names `moon run root:changes` as its check."
  The five rules before it are the rules that were there. Done.

## Specs, requirements and scenarios

The change has no spec delta. Its proposal names no new or modified
capability, and `.openspec.yaml` sets `skip_specs: true` (design 3). So
no requirement or scenario waits on the work.

## The design against the work

- **Design 1.** The two rules are in flume's own `openspec/config.yaml`,
  and nowhere else. No kind, prompt, crate or moon task changed. The
  diff against the base touches `openspec/config.yaml` (2 lines added)
  and this change's directory, and nothing else.
- **Design 2.** The words of both rules match the design's words.
- **Design 3.** No spec delta, and `skip_specs: true` is set.
- **Design 4.** Each task's check is OpenSpec's instructions for its
  part, as above.
- **Non-goals.** `root:changes`, `check-changes.sh` and its cases did
  not change. No new version of flume's change kind.
- **The claim.** `a-change-place-checks-its-specs-as-they-would-archive-before-it-commits-them`
  is in Boom as a proposed decision of flume's (entry 3164), with the
  chosen option and the two rules the work holds. No version is
  accepted yet: it waits on a person.
