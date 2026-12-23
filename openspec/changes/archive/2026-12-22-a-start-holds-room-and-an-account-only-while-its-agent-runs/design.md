# Design

## Context

See proposal.md for why. flume-hears-each-agents-exit-from-its-own-machine built the one observation (`crates/flume-core/src/observe.rs`): `Engine::observe(place, start, look)` reads a start's life from its watch, and `Look::Whole` adds what a living agent does and said. Each settle writes the observation into the start's `observed` (`record_of`), the first unknown with one `agent unknown` record and one log line. The room count, `Engine::queue` in `room.rs`, already counts each start that takes room until its observation is exited, whatever its close.

What stands today:

- **The started start's exit.** `deliver_reading` in `deliver.rs` reads a `Started` start whose agent exits as lost, by the branch that reads a begun start. A `Starting` start's exit closes never begun, and a begun start's (`read_end` in `end.rs`) closes delivered or lost. A kept-open start's exit lets it go (`settle_lets_a_kept_open_agent_go_at_its_exit`).
- **The never-begun step.** A settle runs `begun_after` alone for a `NeverBegun` stage (`settle.rs`'s `step`, `chart.rs`'s session step). So a never-begun start's agent runs on, holding room, with nothing to end it and nothing said.
- **Status's counts.** Status gives each count of room as a bare number: the host's, each stream's, each label's and each account's `running`.
- **Status's reads.** `Engine::status` reads each place's agent through `whole_of`, then `host_status` reads every start again through `queue`, and `bases` again for each place that status gave no agent. Each read is a `heard` of the start's watch, so two readers in one status can read two answers.
- **`kept`.** `host_status` and `terminals_status` each call `Terminal::kept`. herdr's `kept` asks herdr `tab list` and `pane list` of each recorded workspace. Rex's asks `session.view` of each window a tidy kept and each recorded Rex session. A record goes only when a tidy closes its workspace, so a gone workspace is asked about at each status, the case of 2026-12-20.
- **A copy the terminal brought back.** A restart of herdr ends a place's agent, and herdr's restore brings its pane back with a plain `claude --resume` in it: no Flume plugin, no prompt and no word under the start's identity. The start's watch hears the exit, so the start closes and counts in no room, while the copy holds an account's seat and sits idle. A lost stage's settle ends what stands under its start's identity once quiet (`end_foreign` in `end.rs`), and a lost conversation's retry waits while its left agent stands (`LEFT_STANDS` in `live.rs`). A start closed never begun, delivered or let go leaves its copy standing, and the place's next start opens beside it. herdr has no setting that skips a workspace's restore, and herdr is not flume's.
- **herdr's show.** herdr's `show` reports to each recorded workspace of the base. A `workspace_not_found` is a failure, and a failed show writes no `shown`, so the next settle shows it again. Rex's show passes over a window or Rex session that Rex answers not found and keeps its record.

The claims this design rests on:

- `a-start-holds-room-only-while-its-agent-lives` and the term `never-begun`: the close at the exit, the stop once quiet, and the one report.
- `flume-never-ends-an-agent-that-is-not-quiet-unless-forced`: a not-quiet agent and one whose state flume cannot read are never ended.
- `one-observation-says-whether-a-starts-agent-lives` and `flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now`: the one reading per status.
- `how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it` and `a-label-is-a-share-of-its-streams-agents-and-nothing-more`: what each count holds and how it is ordered.
- `an-agent-lives-until-its-machine-sends-its-exit`: flume polls for no exit, so status asks the terminal nothing about what it made, and a gone workspace is never asked about again.
- `when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there`: what a tidy keeps, and why.
- `the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`: a tidy's and a show's calls stay bounded.
- `no-terminal-settles-a-place` and `code-outside-a-profile-names-no-tool`: the core names no workspace, pane, window or Rex session. The records are the profiles'.
- `each-place-is-one-trace-and-no-telemetry-carries-words-or-paths`: the new record carries names and no words.
- `flume-tells-no-person-anything-by-itself`: the report is a trace record, a log line and a status field, and no end goes to a recipient for it.
- `a-lost-stage-waits-for-its-caller`: a never-begun stage waits on its caller's retry, as now.
- `flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages` and `each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one`: a copy that the terminal brought back is never the stage's agent, is ended once quiet, is left in a conversation's pane, and no start opens beside it.
- `status-reads-each-fact-where-it-lives-and-changes-nothing`: that claim covers a deliverable, a change and a submission. A kept workspace is none of them, and `kept` reads a profile's record, so the design does not depart from it.

The behaviour that a terminal's record of what it made goes once the terminal answers it gone, so nothing asks about it again, comes from the brief and `an-agent-lives-until-its-machine-sends-its-exit`. It is built here for herdr and Rex, and no claim is proposed for it: the RCA's candidate invariant waits to be proposed with its batch.

## Goals / Non-Goals

**Goals:**

- Every start that is still open when its agent exits closes as its state names.
- A never-begun start's agent is ended once quiet, and one that is not quiet is said once, with the room it holds.
- One status reads each start's observation once, and gives the starts behind each count.
- Neither status nor a settle asks the terminal about a workspace, window or Rex session that it answered gone.
- No start opens beside a copy that the terminal brought back in the place, so the count of room stays true.

**Non-Goals:**

- Ending an agent that is not quiet. A caller's `flume stop --force` or a forced retry still ends it, as now.
- The capacity sent to the cloud (`Engine::capacity`, the socket's `Capacity`): it keeps its counts alone.
- A tidy's own reads. A tidy still asks herdr or Rex what holds a workspace, window or Rex session, since that read decides what it closes.
- A limit on how long a not-quiet agent holds room. The claim gives it none.
- The terminal's opens of a fresh place. herdr's `standing_workspace` already drops the record of a workspace that `workspace list` no longer lists.
- Any change to herdr or to swancloud. herdr's restore stays as herdr builds it, and flume ends what it brings back.
- Ending a copy at a settle between its start's close and the place's next start, but for a lost stage's, as now. The copy is ended before the next start opens, and holds no room meanwhile.

## Decisions

### 1. The close at the exit follows the start's state

In `deliver_reading`, where a start's observation is exited and no receipt of its prompt is read, the start closes as `Starting` does. A carried start goes through `read_uncarried` with `NOT_RECEIVED`. Any other start closes through `never_begun`, its end read out with what the terminal shows of it. That covers a `Started` start: one whose agent said it started under its identity and exited before its receipt was read. The begun branch then reads only a begun start. A `Started` start whose prompt was received is still written begun first, by `prompt_received`, so a receipt read before the exit wins over the exit.

`read_end` keeps its begun close: delivered where the deliverable is met at one head, else lost. A kept-open start keeps its let-go close. The new engine scenarios pin the started close and the begun close in `observations.rs`. In the begun close's scenario, what follows the fix's code is its submission, the step after a fix's one stage.

- Not taken: reading a started start's exit as lost. `never-begun` names it a break: "a start that had not begun, closed lost".

### 2. The never-begun step stops its agent once quiet

`settle.rs`'s `step` and `chart.rs`'s session step run `begun_after(id, at) || self.end_never_begun(id, at)` for a `NeverBegun` stage. `end_never_begun` is new, in `deliver.rs` beside `never_begun`. It reads the stage's start where its record holds no exit:

| What the settle reads | What it does |
|---|---|
| `ended_quiet_at` set | nothing: it waits for the exit |
| observation exited | nothing: `record_of` writes the exit, and the room is freed |
| `read_agent` quiet | `close()`, as a stop with no force; on `Closed`, writes `ended_quiet_at`; on a refusal, `failed_end` |
| not quiet, or unread | where `outlives_since` is unset, writes it with the settle's time and logs one line (decision 3) |

`begun_after` runs first, so an agent that began after all goes on as its start's and is never ended.

**The fields.** `StartHeld` gains two fields, each left out of the JSON while unset:

- `outlives_since: Option<Seconds>`: when a settle first read the agent of the start, closed never begun, not quiet.
- `ended_quiet_at: Option<Seconds>`: when a settle ended that agent, read quiet.

A quiet agent is ended by the step after the one that closes its start never begun, in the same settle. So the suite's scenarios of a start read never begun whose agent then says it started, or that it received its prompt, hold that agent working while it is never begun, as an agent held by something a person answers is.

After `ended_quiet_at` is written, no settle ends the agent again or reports it. Between the close and its exit, the terminal reads the agent stopped while its watch hears no exit, and the observation reads that as unknown. Without the mark, the next settle would read that unknown as not quiet and report an agent that flume itself ended. A retry or a stop of the stage ends the start, with its own not-quiet check, as now.

- Not taken: ending the agent at the close itself. The close reads the start never begun on the agent's word or its time, not on its quiet, and a not-quiet agent is never ended.
- Not taken: a `SessionClosed` on the stage's end. That records an agent kept open for its answer being let go, and status and `open_sessions.rs` read it so.

### 3. One report of an agent that outlives its close, naming its room

The settle that writes `outlives_since` says it twice:

- **The trace.** The write's telemetry (`telemetry.rs`'s `write`) sends one `agent holds room` record under the start's span. It is sent where `outlives_since` is set in the new state and unset in the state that the write read, so a later settle sends none. The record carries the place's attributes, `flume.stream` among them, and the stage's, the start's `flume.account` as `<pool>/<account>`, and `flume.label`, a new key in `flume-seams`'s `telemetry::keys`, where the start runs under a label. `flume.label` is not a metric key.
- **The log.** One line in flume host's log, by `Engine::log`: `the agent <identity> of <place>, closed never begun, is not quiet: it holds room in the stream <stream>, <the label <label> | no label>, on the account <pool>/<account> | on no account, until it exits`. `Engine::log` also sends the line as a warning, as every log line goes.

The one report of an unknown names the same room. `record_of`'s log line says it, and the `agent unknown` record carries `flume.label` and `flume.account`.

`AgentStatus` gains `outlives_since`, given while the start's record holds no exit. The person's form says, under the agent's observation, `holds room past its close since <time>`.

### 4. One status reads each start's observation once

`Engine::status` makes one `Seen`: a memo of life observations, keyed by a start's identity and secret, behind a mutex, since `side_by_side` reads places on threads. `Seen::life(engine, place, start)` observes `Look::Life` once for a start and gives that observation to every later ask. The status installs its `Seen` on the engine for its length, by `seeing`, so every observation it makes reads a start's life through it, `read_agent`'s and `state_of`'s among them. Each reader of one status takes a start's life from it:

- **The place part.** `place_status_read` reads the life from `Seen` and adds doing and said from the agent's one reading, by `whole_with(life, reading)`.
- **The host part.** `host_status` builds its queue by `queue_seen(&seen)`. `queue()` is `queue_seen` with a `Seen` of its own, so the room lock's readers keep one read per start too.
- **The base counts.** `bases` and `counted_state` read an agent that status did not give through `Seen`.

A start's watch is read once per status, whatever the readers. All of them read the same answer, so a count and a place's agent cannot disagree on whether the agent lives.

- Not taken: a field of the held state as the observation status reads. The record is a cache that the observation overrides, and status shows an exit before a settle writes it.
- Not taken: reading the host part first and handing its observations to the places. A place's agent reads whole, and the memo gives both depths one life.
- Not taken: handing `Seen` to each reader as an argument. A place's reading reaches the life through `read_agent`, `state_of` and `started`, so each would carry it.

### 5. The starts behind each count

`Queue` gains `holding: Vec<HoldingStart>`, one for each start that it counts. `HoldingStart`, in `answer.rs`, carries:

- `place` and `stage`;
- `identity`;
- `state`, its stage's state, delivered and never begun among them;
- `stream`, `label`, none where the start runs under none, and `account`, its pool and name, none where it runs under none;
- `observation`.

Every count is read from the same list in one pass: the host's `running` is its length, a stream's the length of its part, a label's those under its name, and an account's those under its pool and name. A start whose label its stream no longer declares counts in its stream and no label, as now.

`HostStatus`, each `StreamStatus`, each `LabelStatus` and each `AccountStatus` gain `holding`, the starts behind their `running`. A start's observation there is the whole observation its place's agent gave, where status gave the start so, and its life from `Seen` otherwise. Both share the life, so the two never disagree on it.

**The person's form.** `print.rs` gives:

- under each label's line, each of the label's starts as `<place> <stage> on <pool>/<account>: <observation>`, or `on no account`;
- after the labels, `no label: <n> agents running`, with the starts that no label's line gives under it, the same way;
- under each account's line, `holding <place> <stage>, …`.

Each `holding` is given in every answer, an empty list where no start makes the count, as `labels` is.

- Not taken: naming a start by its identity alone under a label or an account. The person reads which place and stage hold the room.
- Not taken: giving `holding` in the cloud's capacity. The socket's published schemas stay as they are, and the capacity names no account.

### 6. `kept` reads what a tidy recorded

The seam's doc comment for `Terminal::kept` says it answers from what the terminal's tidies recorded and asks its program nothing. The fake's `kept` reads its own state and stays as it is. The printed profile's keeps nothing.

**herdr.** Where a pane flume did not open stands in the place's own tab, `tidy` keeps the tab and writes the words of what holds it into the tab's record as `kept`. A tab so recorded is a gone place's: it counts as no live place's tab, so its workspace is read, and recorded, as held by that pane too. `tidy_workspace` writes the words of what holds a workspace that it keeps into its record as `kept`. It drops them where it finds a live place's tab there, and drops the record where it closes the workspace or herdr answers it gone, as now. It closes no workspace whose panes herdr gives no answer for. `kept()` names, from the records alone, each tab record whose `kept` is set, and each workspace record whose `kept` is set, unless a live place's tab record, one with no `kept`, names that workspace on that server. It makes no call. A kept tab's record goes once a tidy on the base finds herdr no longer lists the tab, or with its workspace's record once herdr answers the workspace gone. A place launched again at that location whose agent opens in that tab takes the tab as its own, its `kept` dropped.

**Rex.** `tidy_window` writes `kept` beside `tidied`, and `tidy_session` writes `kept` into the base's record where it keeps a Rex session. `kept()` names each window record that `tidied` marks, by its `kept` words. It names each Rex session record whose `kept` is set, unless a window record of a live place names that Rex session on that server. A window record that `tidied` marks but that holds no `kept`, written before this change, is named `the window <label> (<id>), kept by a tidy for a block flume did not open`. It makes no call. A kept window's record goes once a tidy on the base finds its Rex session no longer lists the window, or with its Rex session's record.

A record's `kept` names what held it when the tidy read it, and status says no more than that tidy found. A pane or block that a person closes after the tidy stays named until a later tidy on that base, a launch's open on it, or a show that the terminal answers gone drops the record.

- Not taken: asking the terminal once at flume host's start about records written before. A workspace kept for a person is rare, and the next tidy on its base records it.

### 7. A show that hears a workspace, window or Rex session gone drops its record

**herdr.** In herdr's `show`, a `workspace report-metadata` that herdr refuses with `workspace_not_found` removes that workspace's record file. It counts as no failure, so the show answers shown or shows none from what is left. A pane that herdr answers gone is already passed over by `found`.

**Rex.** Rex's `labelled` tells apart not found from a server that does not run. In `show`, a window or Rex session that Rex answers not found has its record removed. One whose server does not run is passed over and kept, since a server that flume starts again may still hold it.

So the next show, `kept`, `shown_at` and a later tidy read no record of it, and nothing asks about it again.

### 8. The fake terminal logs each read of a watch

`FakeWatch::heard` pushes `heard <identity>` to the fake terminal's log at each read, beside the `watch <identity>` line of each arm. A scenario counts a status's reads with `log.count`.

### 9. A copy the terminal brought back is ended before the place's next start

`claim` in `start.rs` runs `end_copies(id, &held, index)`, new in `end.rs`, before the start is written, beside `end_over_agents`, under the room lock, once it has read that the stage is no command stage: a command's run takes no room and no account, and reads no copy. It reads each stage's start of the place that ran an agent, a command's run left out, whose observation is exited. For each, it reads its terminal's state under the start's identity:

| What the claim reads | What it does |
|---|---|
| stopped, or a terminal that holds no agent | nothing |
| standing, in a conversation's pane | nothing: the start waits for room while it stands |
| standing, quiet | `close()`, as a stop with no force, and one line of flume host's log; on a refusal, `failed_end`, and the start waits for room |
| standing, not quiet or unread | the start waits for room while it stands |

An agent that stands under the identity of a start whose watch heard its exit is never that start's agent: the terminal brought it back (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`). It is quiet as `quiet_as` reads it, from its terminal's state, as `end_foreign` reads it. One in a conversation's pane is left there, since a person may be talking in it.

What stands is read by `Engine::stands`, as every such read is. Only a terminal that holds its agents, by the seam's `Terminal::holds_agents`, can hold a copy. The printed command holds none: a person ran each command it printed, and it reads every agent's state unknown, so its unknown under an exited start is no copy. A terminal that holds its agents and reads unknown, as herdr does while its server gives no answer, may hold a copy, so the start waits. So does a start whose terminal no profile answers for.

A caller's retry of a stage that is not a conversation ends what stands in its stage's last pane before this claim, or is refused naming it (`end_left_behind` in `acts.rs`). A conversation's retry waits on the agent left in its pane by `left_holds`, whose answer comes before this one. So `end_copies` acts where no caller asked: the start of a next stage, or of a stage that waited for room, beside a copy of any earlier stage's start.

The never-begun step has one call for each agent it may read. `close_step` runs `begun_after`, then `end_never_begun` for the start's own living agent, then `brought_back` for what stands in the pane of one that exited.

`end_copies` gives what holds the start, none where nothing stands: a `LiveRead` whose `unread` is `the agent the terminal brought back under <identity> still stands, <not quiet | in its conversation's pane | not ended: <reason>>`. `claim` takes it as `session_holds`'s answer, after that answer, so the stage waits for room with it in its wait, which status gives as `waits_on_session`. The room's loop claims the stage again at each settle with room, and that claim reads the copy again. The log line is `flume ended the agent the terminal brought back under <identity> in <place>, before the start of <stage>`.

- Not taken: passing over every terminal state read unknown. A copy that herdr could not be read for would then work beside the next start.
- Not taken: ending the copy at the settle that writes its start's exit. A delivered stage's settle goes on to the next stage at once, and a never-begun one's start already has its own step; the next start reads every stage's start once.
- Not taken: opening the start beside a copy that is not quiet and reporting it. Two agents would run in the place, and the copy holds a seat that no count gives.
- Not taken: a herdr setting or a change of herdr's restore. herdr has none and is not flume's.

## Risks / Trade-offs

- **A not-quiet agent holds room with no limit.** An agent held at a dialog holds its stream's room until a person answers it or stops the place. → Status names it with `outlives_since`, under its stream's, label's and account's starts, and the trace and the log say it once.
- **A stale `kept`.** Status names what the last tidy found, so a person's pane closed since is still named. → It is named only while a record stands, and any show, open or tidy that hears the workspace gone drops it.
- **Records written before carry no `kept`.** A herdr workspace kept by an earlier release's tidy is not named until a tidy on its base runs again. A tab an earlier release's tidy kept stays recorded as a live place's, and is not named. → A Rex window's `tidied` mark is still named, and a place's tidy on the base records it again.
- **`ended_quiet_at` trusts the terminal's close.** A close answered `Closed` whose agent never exits holds room with nothing more said. → herdr's close reads the pane gone, and Rex's the block, before either answers `Closed`, and the watch hears the exit.
- **A claim reads each earlier start's terminal.** A place's claim reads the terminal of each stage's start whose exit was heard, under the room lock. → A place has a handful of stages, each read is bounded by its terminal's own bound, and a pane that flume closed reads stopped at once.
- **A copy that never goes quiet holds the start.** A copy a person types into holds the place's next start with no limit. → Status gives the wait with the copy's identity, and a caller's stop of the place ends it.
- **A status holds a memo of every start's life.** Its size is the host's live starts, tens at most.
- **The status answer grows.** Each start appears under the host, its stream, its label and its account. → It is a command's answer, not a socket schema. The cloud's capacity is unchanged.

## Migration Plan

A start's record written before reads `outlives_since` and `ended_quiet_at` unset. A live never-begun start whose agent still runs is read by the first settle of this release, which ends it once quiet or reports it once. herdr's and Rex's records gain `kept` at the next tidy that keeps a workspace, window or Rex session, and a record written before is read as decision 6 says. An earlier release ignores the new keys of each record, so going back loses only the reports. No document needs a rewrite.
