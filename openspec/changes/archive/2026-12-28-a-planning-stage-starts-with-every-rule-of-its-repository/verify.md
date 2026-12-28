# Verify

Judged at `346bbba408`, against `bolt/flume-next` at `d5694ea1f5`, by reading the code, the tests and the documents. The work holds. No test was run here: the tests are owed on the bolt's newest head.

## The checks

`sluice exec bolt/flume-next` was started once and ended before it finished, by this stage, on an instruction of boomdrive-ops that came while it ran: tests of a next bolt run on the Mac Studio, and a verify stage judges by reading. Ended runs count as neither passed nor failed.

| Task | Outcome |
|---|---|
| `root:openspec`, `root:format`, `root:fence`, `nix:typecheck` | passed |
| `conformance:format`, `conformance:lint` | passed |
| `flume:lint` | ended while it compiled, so it is owed |

Owed on the bolt's newest head: `flume:lint`, and the tests that each task of `tasks.md` names, first among them `each_stage_starts_with_its_context`, which holds the one assertion that this branch adds. The ticks of `tasks.md` were made by the stages before this one.

## OpenSpec

- `openspec instructions apply --json`: 20 of 20 tasks complete, state `all_done`.
- `openspec validate --strict`: the change is valid.

## What the branch changes

Every requirement of the change's specs but one already stands in the main specs word for word, and the code that meets them is on the bolt. The branch adds an assertion to the scenario "stage context: a program with no standing prompt", and the change changes the requirement "A program with no standing prompt gets the texts first": status gives a start that carries its conversation the entries that the conversation began with.

## Requirements

Each engine scenario that the specs name is in `crates/flume-conformance/src/engine/stage_context.rs`, and each named test exists. Those whose text was read assert what their scenario says.

| Spec | Requirement | What meets it |
|---|---|---|
| `stage-context` | A program with no standing prompt gets the texts first | `headed` puts the text and the separator at the head of the first prompt. `Engine::claim` takes a carried start's standing prompt and its `context.<n>` settings from the start before it, and asks no source. The scenario compares status of the two starts and counts one command. |
| `stage-context` | An agent starts with its stage's list and nothing else; an empty list, or none, gives no text | `StartContext::standing`, and `read_context`, which returns at an empty list before it reads a source |
| `stage-context` | A source's command runs in the place | `Engine::asked`, with the first checkout of a standing role; the place profile's bound is 30 seconds |
| `stage-context` | A stage waits while a source cannot be asked; it asks again each minute | `start_stage` reads the context outside the room's lock and claims again; `ContextsUnread` keeps the wait for 60 seconds |
| `stage-context` | An entry that nobody gives is left out and named | `left_out` and `read_context` |
| `stage-context` | A session keeps the texts that it started with | the same path of `Engine::claim` as a carried start |
| `stage-context` | Claude Code gets the texts by the start's own file | `--append-system-prompt-file` and `--exclude-dynamic-system-prompt-sections`, asserted by `the_standing_prompt_goes_whole_by_the_starts_file` and `the_persons_file_comes_whole` |
| `kinds-profile` | The sources, another form, a stage's list, the lists of flume's own kinds | the tests that the spec names in `crates/flume/tests/profiles/kinds_weir.rs`; `.config/flume.toml` gives `[context.boom]` with `run = ["boom", "rules"]` |
| `host-queue` | A stage that waits on a source of its context says so | `RoomWanted::Context`, its scenario and `an_unasked_source_in_the_persons_form` |
| `place-status` | Status gives the size of each text that a start was given | `sized`, its scenario and `a_starts_context_line` |
| `command-line` | flume prompt shows what a stage's agent would start with | its scenario and `the_standing_prompt_in_the_persons_form` |

The prompts of propose and verify of `change@14` say that a subagent holds no rule (design 6), and the site's guide to kinds gives the lists and the sources (task 3.7).

## Findings

None that sends the work back.
