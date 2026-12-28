# Verify

Outcome: **the work holds, by reading, and the change is archived.** The whole work was judged at `5ec24c8629` against `bolt/flume-next`. A second, short check at `a8b9def618` read only what came after it: one assertion in `2dd3f44073`, and this report.

## Checks

- `sluice exec bolt/flume-next`, run once with no command on `5ec24c8`: passed, 21 tasks. `flume:test` gave 661 passed, 0 failed and 2 ignored.
- On `2dd3f44073`, `conformance:lint` passed, as its builder reports. No test has run on that commit: `conformance:test` and `flume:test` are owed on the Mac Studio, on the bolt's newest head. The one to look at first is `repository rules: a program with no standing prompt`.
- `openspec validate a-planning-stage-starts-with-every-rule-of-its-repository --strict`: valid.
- `openspec instructions apply --change a-planning-stage-starts-with-every-rule-of-its-repository --json`: 19 of 19 tasks ticked, `all_done`.

## Found and mended

Task 3.1 asks that the scenario "repository rules: a program with no standing prompt" hold the value `those that its conversation began with`, and at `5ec24c8629` no test read it. `2dd3f44073` asserts it on the start that carries the conversation, from the repository, through `rules_given` and `given`. The words match those that `Engine::claim` writes (`crates/flume-core/src/start.rs:1179`).

## Requirements and scenarios

Judged by reading the code and the tests, whose run on `5ec24c8` is the one above. Every scenario has the test it names.

| Spec | Requirement | Outcome |
|---|---|---|
| repository-rules | Only a stage that asks gets its repository's rules | met |
| repository-rules | The rules stand whole in the standing prompt | met |
| repository-rules | Claude Code gets the rules by the start's own file | met |
| repository-rules | A program with no standing prompt gets the rules first | met |
| repository-rules | The rules are read at each start | met |
| repository-rules | The command runs in the place | met |
| repository-rules | A stage waits while its rules cannot be read | met; see the note |
| repository-rules | A waiting stage reads the rules again each minute | met |
| repository-rules | A repository with no command starts with no rules | met |
| repository-rules | The prompt says that a subagent holds no rule | met |
| kinds-profile | The repository's command for all its rules | met |
| kinds-profile | A stage's word for its repository's rules | met |
| kinds-profile | Which of flume's own stages ask for their repository's rules | met |
| host-queue | A stage that waits on its repository's rules says so | met |
| place-status | Status gives the rules that a start was given | met; the assertion on a carried start has not run yet |
| command-line | flume prompt shows the rules of the repository | met |

Note, which holds nothing up: a stage also waits where the repository's declaration cannot be read. The code does so (`Engine::read_rules`), no scenario asks for a test of it, and `FakeKinds::unreadable_rules`, which task 1.4 made for it, has no caller.
