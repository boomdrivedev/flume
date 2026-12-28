# Verify

The work holds, with one mend made here. It was judged by reading each requirement against the code and its test, on this branch at `967826b16f`, which holds the bolt's head `d5694ea1f5`.

## Checks

- **Tests: not run by me.** The evidence is a whole green run of the conformance, core and program tests on another computer, at `e69fe80cb1`, as the planner reports it. That revision holds the change's code but for the mend below.
- **Owed**, with the whole tests on the bolt's newest head, before main: the mend's scenario, in `standing_prompts_hold_their_layers`, and the scenarios of `stage context:`, which run through the same code. The gate's own list was not run here.
- The format and lint tasks of `core` and `conformance`, the two crates that this branch changes, pass. The lint, clippy, is their type check too.
- `openspec instructions apply` reads 27 of 27 tasks done.
- `openspec validate --strict` passes.
- The two requirements that the archive replaces, in `agent-profile` and `claims-profile`, lose no text that a later landing gave them.

## Mended

- **A later stage read the repository's goals file.** Where a launch found no goals in the file that `[context.goals]` names, or white space alone, each fresh start read the file again, so two stages of one place could start with two texts. This change and `stage-context` both say that the file is read once, at the launch. `1590255529` mends `stands` in `crates/flume-core/src/context.rs`, and extends the scenario "standing prompt: the goals are the launch's, else the repository's".

## The spec's text put right

All in `specs/standing-prompt/spec.md`, where the later work on `context` (`4645144a05`) holds:

- "Agents of one intent and stage get the same bytes": a list can name the brief or a source that reads the work's rules, so two agents start alike where each entry gives the same text.
- "The goals are the launch's, else the repository's": a kind that lists no context reads no source, so its place keeps its launch's goals alone; a blank file gives none.
- "A place keeps the goals that its launch read": a requirement of its own, with the scenario of the mend. Goals from a command or from the host are asked at each fresh start.
- "An agent can read its intent again", scenario "Asked again": the engine's scenario holds one accepted claim. The claim store's own scenario holds that a proposed one is left out.

`4645144a05` had already put right the order of the layers, the default branch as the place that the goals are read at, and the stage that lists neither text.

## Each capability

| Spec | Read against | Holds |
|---|---|---|
| `standing-prompt` | `context.rs`, `prompt.rs`, `launch.rs` and `start.rs` of `flume-core`; the scenarios `standing prompt:` and `stage context:` | yes, with the mend |
| `agent-profile` | `command` of the Claude Code profile; `the_standing_prompt_goes_whole_by_the_starts_file` | yes |
| `kinds-profile` | `a_stages_standing_instructions_are_read` | yes, by its test |
| `command-line` | `commands/mod.rs` and `commands/mcp.rs`; the three tests that the spec names, and the scenario on `flume prompt` | yes |
| `seam-contracts` | the claim store's four scenarios on an intent; the agent seam's scenario on the standing prompt | yes |
| `claims-profile` | `the_boom_profile_reads_an_intent`; `devenv.nix`, which pins boom 0.51.0 | yes |
| `base-places` | `launch_fix` in `fixes.rs`; its scenario | yes |
| `role-waking` | `host/roles.rs`; `a_roles_entry_gives_its_intents_words` | yes |
| `place-status` | `TextStatus`, and `given_lines` in `commands/print.rs`; its scenario and unit test | yes |

## Notes

- The proposal, the design and the tasks keep the words that they were built by: `[prompt] goals`, and `goals = false` and `intent = false` of a stage. A stage's `context` list and `[context.goals]` stand in their place, as `stage-context` and `kinds-profile` say. Two tests that the tasks name, `a_repositorys_goals_are_read_at_the_revision` and `a_stage_says_which_layers_it_leaves_out`, went with those keys.
- `the-goals-and-briefs-are-the-callers-or-the-repositorys-and-never-a-kinds@4d40b91d98cf` still says that the goals file is read at the base's revision. The code reads it at the head of the default branch, a departure that `4645144a05` names.
