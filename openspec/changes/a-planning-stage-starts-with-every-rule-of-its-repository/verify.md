# Verify

Head verified: `5ec24c8629`, against `bolt/flume-next`. Outcome: **the work falls short on one point of task 3.1, so the change is not archived.**

## Checks

- `sluice exec bolt/flume-next`, run once with no command: passed, 21 tasks, recorded under their keys for `5ec24c8`. `flume:test` gave 661 passed, 0 failed and 2 ignored. The run ended before word came to run no tests on this computer, so no run is owed for this head. The fix's own runs are owed on the Mac Studio.
- `openspec validate a-planning-stage-starts-with-every-rule-of-its-repository --strict`: valid.
- `openspec instructions apply --change a-planning-stage-starts-with-every-rule-of-its-repository --json`: 19 of 19 tasks ticked, `all_done`.

## Found

**Task 3.1 is ticked, and part of its check does not exist.** The task says that the scenario "repository rules: a program with no standing prompt" holds the third value of design 10, `those that its conversation began with`. That scenario (`a_program_with_no_standing_prompt` in `crates/flume-conformance/src/engine/repository_rules.rs`) reads the carried start's session, prompt, standing prompt and count of commands, and never its setting `repository_rules`. The words stand in the tree once outside this change's documents, where `Engine::claim` writes them (`crates/flume-core/src/start.rs:1179`), so no test would fail if they were wrong or missing.

They are the proof of a sentence of `place-status`' requirement "Status gives the rules that a start was given": "For a start that goes on with a conversation that already holds the rules, it SHALL say so." By reading, the code meets it: such a start wants no rules, and its setting then takes that value.

To mend: in that scenario, after the second start, assert that the start's `repository_rules` is `those that its conversation began with`, from the repository, as `rules_given` and `given` of the same file read and form it.

Mended in `2dd3f44073`: the scenario asserts that value, from the repository. `conformance:lint` passed there. No test was run on it: `conformance:test` is owed on the Mac Studio.

## Requirements and scenarios

Judged by reading the code and the tests, whose run is the one above. Every scenario has the test it names.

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
| place-status | Status gives the rules that a start was given | met by the code; the sentence on a carried start is unproved, as found above |
| command-line | flume prompt shows the rules of the repository | met |

Note, which holds nothing up: a stage also waits where the repository's declaration cannot be read. The code does so (`Engine::read_rules`), no scenario asks for a test of it, and `FakeKinds::unreadable_rules`, which task 1.4 made for it, has no caller.
