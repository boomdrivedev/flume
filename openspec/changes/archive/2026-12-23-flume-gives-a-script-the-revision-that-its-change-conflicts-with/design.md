# Design

## Context

See proposal.md for the motivation. What stands today:

- A statechart kind's final state can hold a transition that reads `place.submission` in conflict and goes to any stage, a command stage among them. flume's change@6 to change@13 send it to an agent this way. So a kind can already name a command stage for a conflict, in weir's format as it is.
- `Engine::outcome` in `crates/flume-core/src/submit.rs` has the conflict's revision as a value, and passes it to `verdict_at` as `onto`. For a place with stages it survives only inside the text that `verdict_of` writes, and `Verdict::Conflict` holds files and words.
- `claim_run` and `open_run` in `start.rs` give a command's run `FLUME_AGENT`, `FLUME_SECRET`, `FLUME_PLACE`, `FLUME_PLACE_ID` and `FLUME_STAGE`. The launcher compares each variable that the start's record names, and removes only the identity and the secret before it becomes the command.
- `ChartHeld.words` keeps the merge queue's words until a stage of agents is entered. A command stage takes none, so they stay held while it runs. When its failure is taken, `tick_chart` in `chart.rs` replaces them with the failure's words, and the conflict's are lost. When it passes, they stay, and reach the next agent.
- A new submit sets the held verdict to none.

The claims this design relies on, from `boom query --path flume:<file>` of the files it touches:

- `a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound`, `a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict` and `flume-never-keeps-a-place-current-with-its-base`, which the change builds.
- `a-command-stage-runs-one-declared-command-in-place-of-an-agent`, `a-command-stages-failure-goes-on-only-where-its-kind-reads-it`, `a-command-stage-is-given-its-places-id` and `a-launch-carries-parameters-that-flume-never-reads`.
- `a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word` and `flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition`.

It departs from none.

## Goals / Non-Goals

**Goals:** a script learns from its environment alone whether it makes its change again, and on which revision; an agent that takes over knows all that it knows today, and how the script failed.

**Non-Goals:**

- A field of the kind format for a conflict's step. The kind's transition names it.
- A command in a kind of plain stages, which has no command stage.
- A command that has nothing left to do. An exit 0 with no commit stays a failure here.
- A change to flume's own kinds, or to headwater's bump kind and its script.
- A fetch of the revision, or a clean-up of a merge that a script left unfinished.

## Decisions

### 1. The place's submission holds the revision

`SubmissionHeld` gains `onto: Option<Revision>`, left out of the JSON where none and read as none from a state written before. `verdict_at` writes it in the write that holds the verdict, a conflict's alone, so each verdict replaces it: a base place's failure, whose revision is the base as the host's copy holds it and not one that was tested, holds none, and the submit that clears the verdict clears it. One method of `SubmissionHeld`, `conflict_revision()`, gives it only while the verdict is a conflict and no submission is due, which is when `place.submission` reads `conflict`. `start.rs` and `chart.rs` both ask that method.

Paths not taken: reading the revision back out of the words, which are for a reader and can change; and a field on `Verdict::Conflict`, which answers and base places' takes also carry, so each of its makers would change for a fact that only the held submission needs.

### 2. `FLUME_CONFLICT_REVISION` in the run's environment

`start_record.rs` names `CONFLICT_REVISION_VARIABLE` beside `PLACE_ID_VARIABLE`. `claim_run` reads `conflict_revision()` inside the write that claims the run, gives it to `start_record` beside the place's id, and `RunClaim` carries it to `open_run`, which adds the variable. It is absent, never empty, where there is no conflict. The terminal seam's command carries it as it carries the others, so no profile changes.

Reading at the claim, not at the stage's entry, gives a caller's retry the revision too. Each command stage that runs before the next submission gets it, not the first alone: the fact is true for each, and a merge of a revision already in the branch changes nothing.

Paths not taken: a part `{{conflict}}` in the command's words. The words take the launch's parameters alone (`a-command-stage-runs-one-declared-command-in-place-of-an-agent`), and a word cannot be absent on a first run. A file in the run's folder needs a path that the command does not have.

The variable is recorded in this design and the spec, and no claim is proposed: the accepted claims above already say that flume gives the command the revision, and its name is a detail that the spec holds.

### 3. A conflict's words beside a command's end

In the write of `tick_chart`, while `conflict_revision()` gives one:

- **A command stage's failure is taken.** Where `chart.words` still holds the conflict's words, it becomes those words and then the failure's, after a blank line, so of several failures the newest stands. Where an agent has taken the conflict's words, the failure's words stand alone. With no conflict standing, the failure replaces what is held as today.
- **A command stage passes.** Where `chart.words` still holds the conflict's words, it is cleared in the same write, before any stage that the tick enters takes words. The command took the conflict in, as its kind says it does. Found work's words that an agent left for a later stage are not the conflict's, and stay.

`chart.words` holds the conflict's words where it begins with what `failure_words` gives of the held submission, the text that the verdict's write put there. `conflict_revision()` is read before the tick marks a new submission due, since the tick that passes the last command can turn the run over.

The conflict comes first in the joined words, since the revision must be merged before the rest, as each agent's prompt says today.

### 4. The limits are the kind's

No new count. The engine takes the conflict's transition under the kind's own guard on `place.submissions`, and `sent_back_by_submission` already counts a run over that goes to a stage of any template. A command's failures count against its `max_send_backs`. Where no transition takes a conflict, `tick_chart` already leaves the place waiting on its caller.

### 5. The scenarios run alone

`crates/flume-conformance/src/engine/conflict_commands.rs` holds the scenarios, on update@1's helpers of `command_stages.rs`, and one test in `tests/engine.rs` runs them, so a task checks them by name. The engine's list of all scenarios holds them too, so `conformance:coverage` counts them.

## Risks / Trade-offs

- [The host's clone does not hold the revision, as where another host tested it] → The script's merge fails, and the agent takes over with the same revision that it gets today.
- [A script fails in the middle of a merge, and leaves the index in conflict] → flume cleans nothing up. The agent starts in the place as it is, with the words of both, and resolves or aborts the merge. The site says so.
- [A script exits 0 and commits something without the merge] → The next submission conflicts again, and the kind's own limit ends it.
- [A place already in conflict when flume is updated holds no revision] → Its command runs without the variable, as today. A new submission holds it.
