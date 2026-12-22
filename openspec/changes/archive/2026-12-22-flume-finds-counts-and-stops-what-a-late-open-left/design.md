# Design

## Context

See proposal.md for why. What stands today:

- **The seam.** `Opened` in `crates/flume-seams/src/terminal.rs` has opened, held, not come up and refused. `Sent` already has an unknown beside its refusal.
- **herdr.** `Call` in the herdr profile tells a refusal from no answer, and `reply` tells a call that ran past its bound (`NoAnswer::Late`) from one that never ran (`NotRun`). `Herdr::answered` flattens all of them into words, and `open` answers them refused. `abandon` closes the pane if it knows one, ignores the answer and deletes the record.
- **Rex.** The profile writes the identity's record before it makes a block and removes it on a failed open. Each block carries `rex_name(identity)` as its label from the call that makes it.
- **The core.** A refused open closes the stage never begun with `start.named` unset, so `life_now` in `observe.rs` reads the start exited, never opened. That frees its room, and nothing looks for it again. A lost watch is already read unknown, holds room, is logged once and is armed again at the next settle.
- **The stop.** `end_never_begun` in `deliver.rs` ends the agent of a never-begun start once quiet and writes `outlives_since` at the first settle that reads it otherwise. That report reaches the trace, the log and status, and no recipient.
- **The secret.** Each pane that flume makes, and each program in it, carries the start's `FLUME_SECRET` in its environment. `crates/flume/src/host/hold.rs` reads a process's environment for it.

The claims this design rests on:

- `each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one`: no try beside what an earlier one left.
- `flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`: the record that survives flume host, and a late agent never the stage's.
- `the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`: an open that says unknown within its bound.
- `one-observation-says-whether-a-starts-agent-lives`, `a-start-holds-room-only-while-its-agent-lives` and the term `never-begun`: the unknown, the room and the stop.
- `an-agent-lives-until-its-machine-sends-its-exit`: the exit comes from the watch. The reads here find an agent and are made only for a start whose open went unanswered.
- `flume-never-ends-an-agent-that-is-not-quiet-unless-forced`: a late agent that works or asks is left.
- `each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it` and `flume-tells-no-person-anything-by-itself`: the end goes to the recipients the launch named, as every end does, and to no person by flume's own choice.
- `when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there`: what is found is recorded, and only what is proved the start's.
- `code-outside-a-profile-names-no-tool` and `no-terminal-settles-a-place`: the search and its records are the profiles'.
- `rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is`: Rex answers as herdr does.

The design departs from none of them, and proposes no claim: the accepted versions of the first three already state the rule, and the rest is how this change builds it.

## Goals / Non-Goals

**Goals:**

- Silence from the terminal never reads as an answer.
- One start accounts for whatever its open made, however late, until the terminal says it is gone.

**Non-Goals:**

- The number of tries and the time between them.
- flume host dying in the middle of an open. Its start, with no unanswered open recorded, still reads exited, never opened.
- Ending an agent that is not quiet, or any limit on how long it holds room.
- Any change to herdr or Rex.

## Decisions

### 1. The seam's open gains `Opened::Unanswered { why }`

`why` is the profile's words: the call, and the bound it passed. `open` and `run` both give it. A call that never ran before the terminal was asked to make anything stays `Refused`, since nothing can come of it. Once a making call was sent, any later call with no answer, a read among them, answers `Unanswered`, because what was made may stand.

After it, `state`, `close` and `watch` under that identity answer for what the open left. `watch` answers `Heard::Lost` until the terminal answers, so the core needs no new operation and no poll of its own: the settle that arms a lost watch again is what looks.

Not taken: a `find` operation on the seam. It would give the core a second reading of life beside the one observation.

### 2. A profile asks nothing more after silence, and keeps its record

At the first unanswered call the open returns. It closes nothing: a close sent to a terminal that does not answer proves nothing, and one that reached a late agent could end it while it works.

herdr's record is written before the first making call, under the identity, and names the server, the place, the repository and base, the workspace label, a SHA-256 digest of the secret, the start's folder, when the open was asked and its bound, the pane once known, and `unanswered` with `nothing_since`. Rex's `claim` record gains the server, the repository and base, the digest, the bound and the same two fields. The digest is used because the record is found by the secret and never needs to give it out.

A herdr call that goes unanswered before the open knows its server, `session list` or the `pane list` that finds the pane to open beside, leaves no record: nothing was made, so the watch hears the start gone at once.

Both profiles hear an open's calls and judge its later looks through one module, `terminal/unanswered.rs`, so the two cannot drift apart. It names no tool.

### 3. herdr finds by pane, by name, then by secret

`found` on such a record asks `pane get` for a known pane, `agent get <herdr_name>`, then `pane list` on the server and `pane process-info` of each pane that no record of flume's names. A pane is the start's where its shell's environment carries a secret whose digest is the record's. The environment reading moves from `hold.rs` to a module both use.

macOS hides the environment of its own programs, `/bin/sh` and `/bin/zsh` among them, so there the secret of a pane's shell cannot be read. flume's pane shell, which herdr runs under that secret, writes its process id into the start's own folder as its first act. A pane whose shell cannot be read is the start's where that file names its shell, or a process its shell runs, and that process began before the file was written. A shell that began before the open was asked is never the start's.

What is found completes the record: the pane, and the tab and the workspace where the base has no record of them, so the next open in the base uses that workspace and the place's tidy closes it. The label is never proof, since a person may make a workspace of the same label.

A pane whose process cannot be read counts as unread only where it stands in a workspace of the base's label. Elsewhere it is a person's and says nothing of the start.

### 4. Rex finds by the block's label

The label is in the layout of the call that makes the block, so a block that comes up late has it. Rex's `Call` gives a call past its bound and one that never ran as one answer today; it tells them apart as herdr's does. `session.list` and `session.view` give every block of the server. Where the block's child can be read, the secret must match too. The block, its window and its Rex session are recorded as an answered open records them.

A child whose environment macOS hides, as the start script's `/bin/sh` is, says nothing against the label, which only flume writes. Once its block is found, the record drops `unanswered` and reads as an answered open's.

### 5. Nothing left takes two answered reads a bound apart

A terminal that was silent may answer a listing before it does the late work still queued, so one empty answer proves little. The first empty answer writes `nothing_since` and leaves the watch lost, saying so. An empty answer to a read begun at least one call's bound later is `Exited { Gone }`, and the record goes. Anything found, or a read with no answer, clears `nothing_since`. No server at the socket is an answer at once, since the panes end with their server.

Not taken: one empty answer, for the reason above; and a fixed long wait, which holds room on each harmless timeout.

### 6. The core keeps the start, and its stage closes at once

`StartHeld` gains `unanswered: Option<String>`. `open` and `open_run` in `start.rs` write it with the close: an agent's stage never begun, a command's failed, each with words that name the terminal's silence. `Start` gains `Unanswered(words)`, which each caller of `start_stage` gives in those words and never as "did not open". `life_now` reads a start with `unanswered` from its watch, as a named one. So the room count, the account, status's starts and the `agent unknown` record all follow with no code of their own, and a restart of flume host reads the same.

The stage closes at once, and does not wait in `Starting`, so its caller hears of it by the end it already gets.

### 7. A late agent is stopped, never taken up

`begun_after` passes over an unanswered start: its open never finished, so its trust question, its program check and its session name were never done, and its prompt was never handed over. `end_never_begun` ends it once `read_agent` reads it quiet.

A pane with nothing but its shell reads `Stopped` from the terminal while its watch hears no exit. `read_agent` gives that as unknown, which is right for an agent that began. For an unanswered start `end_never_begun` and the acts that end agents take it as quiet: there is no agent there to be unsure of. `end_copies` in `end.rs` reads unanswered starts among those it reads.

### 8. No other try

`holding` in `start.rs` already refuses a start beside a live one, on a place of a simple kind. On a statechart it looks at the same session alone, so it also refuses where any session of the same stage path has an unanswered start that is not exited. `end_left` in `chart.rs` writes no exit for an unanswered run.

A caller's retry, stop, drop or done settles the place first, so it acts on the newest answer. If the start is still unread it is refused before it writes, force or not, because force can end an agent only where one is found.

Where a caller keeps watch, a stop, a drop and a done make that settle only on a place with a live unanswered start, since every other start's record is as new as the watch.

### 9. An end says that the agent outlives its start

`EndOf::Outlives { stage, start, since }`, keyed `outlives/<stage>/<start>`, is recorded as `Unread` and `OwnWork` are, once per start, by the settle that finds `outlives_since` at least the stage's working limit old with the start neither exited nor ended quiet. It holds for each start closed never begun, since an agent that will not go quiet needs its caller whichever way its start closed. Its words in `ends.rs` name the agent, that it holds room and that flume does not end it, or that the terminal has not answered whether it runs, and give the command that ends it by force.

The notice gives the command that ends the agent by force: `flume stop <place> --force`, or, for a statechart's session at work, `flume retry <place> --stage <stage> --force`, which leaves the other sessions running.

`outlives_since` is written at the first settle that reads the agent not quiet, and unread is not quiet. So a terminal that never answers is said by the same end.

Not taken: an end at the first settle. An agent coming up works for a moment, and most go quiet before the limit.

## Risks / Trade-offs

- [A making call held in the terminal past two answered reads comes up after the start is exited] → the reads are a call's bound apart, from a terminal that answers. At the exit `end_live_holds` ends every process that carries the secret. What comes up later still is not counted; no answer of herdr 0.9.5 can rule it out.
- [A pane in the base's workspace that flume cannot read keeps the start unknown] → the end of decision 9 says so to the caller, and closing the pane settles it.
- [A terminal that hangs holds room for each open it left] → that is the brief: the room is taken until the terminal says otherwise. Status names each such start.
- [`pane process-info` of each pane costs calls] → only for an unanswered start, only at a settle, and panes that a record names are skipped.
- [herdr's client exchanges a greeting with its server before it asks for a workspace, so a server frozen before an open is asked for nothing] → the tools test freezes the server as that request arrives, through a socket of its own.

## Migration Plan

Every new field is left out while unset, and a record or held document written before reads as it did. An earlier flume ignores `unanswered` and reads such a start never opened, as it does now.
