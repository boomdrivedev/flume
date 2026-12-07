# Tasks

The group is a heading for reading. Each task names the narrowest check
that shows it done, run as written. No task runs the repository's whole
checks or a group's, which the verify runs once
(`one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify`).

## 1. The task

- [x] 1.1 `events:schema-generated` runs the example locked and with no `--offline`, so cargo fetches the crates `Cargo.lock` locks where its cache lacks them, and still passes in the gate's sandbox on the host's cache. Check: `sluice exec <base> -- moon run events:schema-generated`.
- [x] 1.2 The requirement says the task's check reaches no network. Check: `sluice exec <base> -- moon run root:changes`.
