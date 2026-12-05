# Proposal

## Why

A release's move is a command, not an agent's work: the update ladder runs it first and reaches an agent only where the move fails. flume runs statechart kinds but binds the stage template alone, so a kind that holds a command stage is refused at its launch, and a launch carries nothing for a command to read. Two accepted claims say how flume closes both gaps: `a-command-stage-runs-one-declared-command-in-place-of-an-agent` and `a-launch-carries-parameters-that-flume-never-reads`.

## What Changes

- flume binds a second template, `command`, beside `stage`. A state whose `machine` is `command` is a command stage. Its `params` give `command`, the program and its arguments as a list of words, and `max_send_backs`, how many of its failures the kind takes on. The command stage asks for one session, the command's run, and ends `passed` or `failed`. A new place holds the text of both templates. A place launched before this change holds the stage template alone and reads as before.
- A launch carries parameters. `flume launch --params-file <file>` reads the file whole. flume keeps the file whole in the place's own folder as `params`, and reads, rewrites and runs no word of it. `{{params}}` in a command's word is the path of that file, the one part a command takes.
- A launch of a kind with a command stage is refused, naming the stage and making nothing, in these cases:
  - the stage names no command, or names a program by an absolute path or a path through `..`;
  - it names a program that is not where its declaration's folder puts it;
  - it names a part other than `{{params}}`;
  - it names `agents`, `join`, `deliverables`, `prompt` or `on_fail`;
  - it asks for `{{params}}` and the launch gives no parameters.
- A command stage's run is no agent. It takes no room, no account and no points, and it has no prompt and no agent's settings. It starts once its kind reaches it, whatever the host's bounds and its stream's bounds. It runs under a fresh identity and secret, and its start's record marks it a command's. It commits its run to flume's store as any start does. The stream's terminal runs it as a program of a pane or a block, in the place and in the host user's login environment, so a person can watch it.
- flume's launcher is `flume ack launched`. It compares the start's record with its own environment, records its word, and becomes the command, so no process of flume's runs the command. The start's run script keeps the command's output whole in `ran/<identity>/output.log`. Then `flume ack exited <code>` records the exit in `ran/<identity>/exit.json` and asks flume host to settle the place, as an agent's quiet does.
- A run delivers once it exited 0 and the place's branch holds a commit made since it started. It fails in these cases:
  - it exited otherwise;
  - it exited 0 and committed nothing;
  - it began otherwise than its start recorded;
  - the terminal reads it stopped with no exit recorded.

  A failure is an end, `failed`, delivered to the place's recipients as any end is. Its words say how the command exited and where its output lies, and never what the output holds.
- The kind takes a failure where the command stage's state reads its `failed` end and the stage's failures taken are fewer than its bound. The next stage that runs an agent then starts with the failure as its words. Otherwise the stage keeps working, and the place waits on its caller for "a failed command stage that no stage takes".
- A retry that names a command stage, by its path or its session, runs its command again from the place's head under the next start. A retry with words is refused, naming the stage. A caller's stop ends a working run with no force, since the run is no agent. The stage then neither ends nor moves on.
- Status gives a command stage's run: its state, its exit, and its output's path.
- Version 2 of flume's store schema holds `StageEnded` with the outcome `failed` beside version 1's five. A failed run's end is committed as `v2.StageEnded`, and every other event stays in version 1, which is spoken and keeps its tree.
- The suite builds the statement's clauses 223 and 224 and its scenario S130, which the clause list names unbuilt today.

## Capabilities

### New Capabilities

- `command-stages`: a statechart kind's command stage. It covers the command template, the command and its program, the parameters given to it, the run through the terminal and flume's launcher, the run's recorded exit and output, the run's end, a failure taken on or waited on, a retry, a stop, and what status gives.

### Modified Capabilities

- `statechart-kinds`: the templates that flume binds are `stage` and `command`. A new place holds the text of both.
- `launching`: a launch carries parameters, kept whole in the place's own folder, and is refused where a command stage asks for them and none are given.
- `command-line`: `flume launch --params-file`, `flume ack launched` and `flume ack exited`.
- `seam-contracts`: the terminal seam's `run`, the store seam's `read_file` of a place's own folder, and the host's `launcher`.
- `seam-fakes`: the fake terminal's run, the fake store's file read and the fake host's launcher.
- `kinds-profile`: the weir profile reads a command stage's `command` and its program beside the declaration.
- `terminal-profiles`: herdr, Rex and the printed command each run a command.
- `drive-store-schema`: version 2 holds `StageEnded` with the outcome `failed`.
- `drive-stores`: a failed run's end is committed as `v2.StageEnded`.
- `clause-coverage`: 223, 224 and S130 are built.

## Impact

- `crates/flume-seams`: `ChartStage.command`, `Launch.params`, `PlaceRecord.params`, `StartHeld.command`, `StageEnd.ran`, `StageState::Failed`, `Waits::Failed`, `Terminal::run`, `Store::read_file` and `Host::launcher`.
- `crates/flume-core`: `command@1.toml` and `atoms.rs`; `launch.rs`, `chart.rs`, `start.rs`, `end.rs`, `acts.rs`, `agent_acts.rs`, `room.rs`, `status.rs`, `drive.rs` and `held.rs`.
- `crates/flume`: the weir kinds profile reads `command`; the herdr, Rex and printed terminals' `run`; the state directory's `read_file`; `flume launch --params-file`, `flume ack launched` and `flume ack exited`; the real host's launcher; the LiveStore profile takes `v2.StageEnded`.
- `crates/flume-events`: `schema/v2/` with `StageEnded` and its `shared.schema.json`, the generated `v2.rs`, and `Event` and the places' fold reading both versions.
- `crates/flume-fakes`: the fake terminal's `run`, the fake store's `read_file` and the fake host's launcher.
- `crates/flume-conformance`: the command stages' scenarios, and the clause list with 223, 224 and S130 built.
- `site/`: the kinds guide's command stages, and the commands reference's `--params-file`, `ack launched` and `ack exited`.
- Other tools: boomdrive-cloud pins flume's store schema at a revision that holds version 2 and marks it spoken before a release of flume offers it (`the-cloud-leads-each-stores-schema`, `each-tool-offers-only-schema-versions-the-cloud-speaks`). Until then, a host whose command stage fails writes an event that the cloud does not take, so this change reaches main only after the cloud's pin moves. Nothing else changes for a kind with no command stage.
