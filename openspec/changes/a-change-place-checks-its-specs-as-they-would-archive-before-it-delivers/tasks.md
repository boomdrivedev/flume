# Tasks

The group is a heading for reading. Each task names the narrowest check
that shows it done, run as written. No task runs the repository's whole
checks or a group's, which the change's verify stage runs once
(`one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify`).
Design sections are this change's `design.md`.

## 1. flume's OpenSpec rules

- [x] 1.1 In `openspec/config.yaml`, add under `rules.specs`, after the rule that is there, the rule that design 2 gives word for word: before a change's specs are committed, its writer runs `moon run root:changes` in the shell and fixes each requirement it refuses, and a requirement, as the archive writes it, holds 500 characters or less. Check: `devenv shell -- openspec instructions specs --change a-change-place-checks-its-specs-as-they-would-archive-before-it-delivers --json` gives the rule among its `rules`, after the rule that was there.
- [ ] 1.2 In `openspec/config.yaml`, add under `rules.tasks`, after the last rule that is there, the rule that design 2 gives word for word: a task that edits a spec names `moon run root:changes` as its check. Check: `devenv shell -- openspec instructions tasks --change a-change-place-checks-its-specs-as-they-would-archive-before-it-delivers --json` gives the rule as the last of its `rules`, the five that were there before it.
