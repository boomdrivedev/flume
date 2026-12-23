# Design

## Context

See proposal.md for the motivation. What stands today:

- `Engine::read_run` in `crates/flume-core/src/command.rs` reads a run's `launched.json` and `exit.json`. It delivers on exit 0 with a commit made since the run started, and fails on every other exit, and on exit 0 with nothing committed.
- The kinds profile reads `command` raw from a state's `params`, since weir names no parameter of the command template and keeps `params` whole. It ignores every other key that weir does not name.
- `Engine::over_when` in `submit.rs` makes a place's work over in one write that a closure can change first. It commits `PlaceEnded` before the write.
- `record_ends` in `held.rs` records a stage's end before the end of the place's work. A stage's end is noticed and wakes a role. The end of a drop or a done is not, and does not.
- The outcomes of `v1.StageEnded` hold `finished`, and those of `v1.PlaceEnded` hold `done`. No command's run ends `finished` today, and flume refuses a caller's done of a place whose kind lands.

The claims that this design relies on, from `boom query --path flume:<file>` of the files it touches:

- `a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict` and `no-pin-goes-back-with-a-channel-and-a-fix-goes-out-as-a-new-version`, which the change builds.
- `a-command-stages-failure-goes-on-only-where-its-kind-reads-it`, `flume-defines-no-field-of-the-kind-format`, `a-statechart-kind-composes-the-templates-rules-and-atoms-flume-binds` and `flume-refuses-a-launch-that-asks-for-more-than-it-runs`.
- `a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone`, `a-places-launch-and-end-are-facts-of-flumes-store-alone`, `an-act-is-done-only-after-its-event-is-committed`, `each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it` and `flume-removes-only-places-it-made-once-their-work-is-over-and-nothing-holds-them`.

It departs from the accepted versions of two claims, and proposes to Boom an amendment of each, whose cause is the accepted decision on bumps:

- `a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done` names no end by a script's word. The amendment adds it.
- `a-command-stage-runs-one-declared-command-in-place-of-an-agent` fails every exit but success. The amendment excepts the exit that a kind names.

## Goals / Non-Goals

**Goals:** a script ends its work with one exit code, and the launcher learns it through the ends it already reads.

**Non-Goals:**

- A meaning for an exit 0 with nothing committed. It stays a failure.
- An end by a stage of agents, or in a kind of plain stages.
- An end of work that holds commits, such as a bump whose conflict turns out to leave nothing to move. The kind's agent or the caller decides there.
- A change to flume's own kinds, or to headwater's kind and script.

## Decisions

### 1. An exit code, named in the command stage's `params`

`params = { command = [...], nothing_exit = 3 }`. The exit is what a script can always give and what flume already records. `nothing_exit` is a parameter of flume's command template, as `command` is, so it is no field of the kind format and weir does not change.

`ChartStage` gains `nothing_exit: Option<i32>`, left out of the JSON where none and read as none from a kind held before. The kinds profile reads it raw beside `command`; a value that is no integer, or is more than an `i32`, is a problem that names `<path>.params.nothing_exit`.

The core refuses a launch whose `nothing_exit` lies outside 3 to 123. 0 is success. 1 and 2 are what a broken script, a shell and most programs exit with, so a kind that named one would call a crash complete work. 124 is `timeout`'s, 125 and 127 are flume's launcher's, and 126 and above are the shell's and the signals'. The core refuses it on a stage of agents too, which does not read it.

Paths not taken: an exit 0 with no commit, which today catches a script that did nothing by mistake; a file or a word of the output, since flume reads no output of a command; a `{ final = "nothing" }` end of the template, since each kind would then have to route it, and a landing kind's final state submits.

### 2. The run ends `finished`, and the work ends `done`, in one write

In `read_run`, a new arm comes before the failure of an exit that is not 0. It holds where the stage names `nothing_exit`, the exit equals it, the launcher's word stands and matched, and the branch holds no commit of its own (decision 3). It closes the run's pane as every end does. It then calls `over_when` with `Over::Done`, whose closure sets the session to `StageState::Finished` with a `StageEnd` that holds the exit, the output's path and the words:

> `main.move#1/1` exited with 3: nothing was left to do, so the work of update--a is done and nothing is submitted; its output is at …

After the write, it records what the run's watch heard, as `end_start` does. One write leaves no moment at which the run ended and a settle could tick the statechart, start an agent or submit.

`record_ends` then records the run's end, and after it `over/done`. `finished` reaches the store as `v1.StageEnded`, so no store version is needed, and `done` as `v1.PlaceEnded`. A reader of the store alone can tell this end: a command's run ends `finished` in no other way.

`what_ended` in `ends.rs` gives a `finished` end that holds a run as `<session> finished with nothing left to do`, so a notice of one line says it.

Paths not taken:

- `dropped` for the work: a reader takes a drop as work given up, and may plan it again.
- A new outcome of the store, which the cloud must speak first.
- A notice for `over/done`. `each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it` gives a done none, and the run's end already carries the news to panes and roles.
- The run ended first and the work in a second step: flume host's end between the two could let a settle start another stage.

### 3. A change of its own is a commit past the launch's base

The place holds a change of its own where `holds_since(head, base_revision)` is true of its branch. `base_revision` is the base's revision that the place was cut from, so a branch taken up from an earlier place counts, and so does each commit of an earlier stage. A merge of the base counts too: flume then fails the run, which is the safe side.

With a change of its own, the run fails with the exit's words as today, with the reason added: its kind names the exit for nothing left to do, and the branch holds a change of its own.

A file changed and not committed is no change here, as it delivers nothing today. The tidy never removes a worktree that holds work, and names it, so nothing is lost.

### 4. The work ends only once nothing else of the place runs

A statechart kind can run stages side by side. While another session's start is live, `read_run` changes nothing and leaves the run begun, and a later settle reads the same `exit.json`. Another command's run counts as live only while it recorded no exit, so two runs never wait on each other. If the other session commits meanwhile, the place holds a change of its own, and decision 3 fails the run. The check for a change of its own comes first, so a failure never waits.

Paths not taken: ending a working agent, which `flume-never-ends-an-agent-that-is-not-quiet-unless-forced` rules out; and refusing the parameter in kinds with side-by-side stages, which keeps a use from a kind for no need.

### 5. The scenarios run alone

`crates/flume-conformance/src/engine/nothing_left.rs` holds the scenarios on update@1's helpers of `command_stages.rs`. One test in `tests/engine.rs` runs them by name, and the engine's list of all scenarios holds them too, so `conformance:coverage` counts them.

## Risks / Trade-offs

- [An older flume ignores `nothing_exit`] → It fails the run on that exit, as today. Nothing is lost, and an agent may run.
- [A script exits with the code by mistake] → The range keeps out the common codes of a failure. The place's record gives the exit and the words while an end is pending.
- [A base place's fix whose script finds nothing left to do] → The base place reads the fix as ended with no landing and waits on its caller, as for a caller's done.
- [The change beside this one on the same bolt edits the same files] → It adds requirements and an arm of its own; neither changes a line of behavior that the other relies on. After a conflict the place holds commits, so decision 3 applies and the kind's agent takes over.
