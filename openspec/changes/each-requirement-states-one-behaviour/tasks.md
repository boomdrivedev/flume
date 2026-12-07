# Tasks

The group is a heading for reading. Each task names the narrowest check
that shows it done, run as written. No task runs the repository's whole
checks or a group's, which the verify runs once
(`one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify`).

## 1. The specs

- [x] 1.1 Each of `command-line` requirements[41], `deliveries` requirements[4] and `drive-stores` requirements[18] is a requirement of 500 characters or less, the commit ask's refusal, the tidy and the run's end refused each a requirement of its own with the scenario that proves it, each scenario's name and words as they were. Check: `sluice exec <base> -- moon run root:changes`.
- [x] 1.2 Each of `end-delivery` requirements[0], [3], [5] and [23] states one behaviour in 500 characters or less: the settle's record, a wait's follow and the inbox's confirm each a requirement of its own with the scenarios that prove it, and the prompt's join in "Two messages and an end while a role works", each scenario's name as it was. Check: `sluice exec <base> -- moon run root:changes`.
- [x] 1.3 `place-status` requirements[6] is a requirement of 500 characters or less, each end's delivery and where it stands a requirement of its own with "A stalled place with a pending end", each scenario's name and words as they were. Check: `sluice exec <base> -- moon run root:changes`.
- [x] 1.4 Each scenario a test of `flume-conformance` cites is still a scenario of its spec, by name, and the clause coverage reads as it did. Check: `sluice exec <base> -- moon run conformance:coverage`.
