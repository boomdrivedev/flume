# statechart-kinds Specification

## Purpose
flume launching and running a statechart kind on weir's engine beside
simple kinds: what a launch of one is refused for, the stage template
flume binds and its sessions, a settle's ticks, each over evidence read
at one head, a stage's end, the run's end and its submission, and the
decisions a caller answers (4, 175 to 178, S76, S77).

## Requirements

### Requirement: A launch naming what flume does not bind is refused

A launch of a statechart kind SHALL be refused, naming it and making
nothing, where its statechart names a template other than `stage` and
`command`, a rule other than `every-file`, an evidence other than
`region.entered`, `place.submission`, `place.submissions` and
`stage.exit`, or any effect (4, 175, 178).

#### Scenario: A template flume does not bind

- **WHEN** a statechart kind's state runs `session`
- **THEN** its launch is refused naming the template, and the fakes record no make and no held state (4, 175)

#### Scenario: An atom flume does not bind

- **WHEN** a statechart kind's transition reads `ev = "lamp.switch"`, and another's performs `do = "start_sessions"`
- **THEN** each launch is refused naming the atom, and nothing is made (4, 178)

#### Scenario: A rule flume does not bind

- **WHEN** a stage-template state's agents give `rule = "every-persona-definition"`
- **THEN** its launch is refused naming the rule and the state (4, 175)

#### Scenario: Both templates taken

- **WHEN** a statechart kind runs one state by `stage` and another by `command`
- **THEN** its launch refuses neither template

### Requirement: A stage flume cannot run is refused

A launch of a statechart kind SHALL be refused, naming the state and
making nothing, where a state that runs the stage template gives no
`prompt`, no deliverable or one flume cannot read, names `{{file}}` in a
deliverable while its agents are a list, or joins by a count above the
agents it lists (4, 175, C.2).

#### Scenario: A stage with no prompt

- **WHEN** a stage-template state's `params` give agents and deliverables and no `prompt`
- **THEN** its launch is refused naming the state and its prompt (4, C.2)

#### Scenario: A file no rule gives

- **WHEN** a stage-template state lists two agents and delivers `committed:out/{{file}}`
- **THEN** its launch is refused naming the state and the part (4, C.2)

#### Scenario: A count above the agents listed

- **WHEN** a stage-template state lists two agents and joins by `count:3`
- **THEN** its launch is refused naming the state and its join (4, 175)

### Requirement: A statechart kind's landing fix is refused

A launch of a statechart kind that names its landing fix SHALL be
refused, naming the kind and its `landing_fix`, until how that fix lands
beside the statechart's own place is designed (4, 175).

#### Scenario: A landing fix named

- **WHEN** a statechart kind that lands names `landing_fix = "flume/fix@1"`
- **THEN** its launch is refused naming the field, and nothing is made (4, 175)

### Requirement: The stage template is flume's own

flume SHALL bind one template, `stage`, a statechart of its own in
weir's format, whose region `run` starts at `working`, plans
`start_sessions` there until `stage.started` proves it, and moves to the
final state `passed`, `sent-back` or `stopped` that `stage.end` names
(175, 178, C.2).

#### Scenario: The template's ends

- **WHEN** a stage's evidence reads `stage.end` as `passed`, then in another place as `sent-back`, then in a third as `stopped`
- **THEN** each stage's region `run` moves to the final state of that name at that settle's tick, and the kind's `{ final = "<end>" }` transitions read it at the next tick, which the same settle takes (175, 176)

### Requirement: Each tick of a statechart place reads one head

A settle of a place of a statechart kind SHALL step its sessions, read
the place's branch's head once, serve every evidence at it, tick its
statechart once, write the next state by compare-and-set with each
effect the tick planned performed, and step the sessions those effects
started; flume SHALL move no region itself (176, core.42).

#### Scenario: One tick over one head

- **WHEN** a statechart place is settled twice with nothing changed between
- **THEN** the first settle ticks until a tick fires nothing, and the second's tick fires nothing and performs no effect, since every effect's proof is present (74, 176)

### Requirement: A tick that fired settles the place again

Where a settle's tick of a statechart place wrote transitions, the
settle SHALL settle the place again in the same command, a new read at
the head and one tick, until a tick fires nothing or the settle's bound
of steps is spent, whether an agent's going quiet, the host's watch or
a caller's command runs it (46, 176).

#### Scenario: A sibling sees a move at the next tick

- **WHEN** two regions run side by side and one reads the other by `{ region = { name, in } }` as the other moves
- **THEN** the reader moves at the tick after the one the other moved in, which the same settle takes (176)

#### Scenario: A stage's end carries the place into the next entry in one settle

- **WHEN** change@15's apply session stops short with found work, its verify session does, or its propose session delivers, and its agent's going quiet settles the place once
- **THEN** that settle ends the stage, moves the region `main` to the stage the kind enters next and starts that stage's next entry's sessions, a found work's words in their prompt (22, 46, 176)

#### Scenario: A statechart that fires at every tick

- **WHEN** a statechart's transitions fire at every tick
- **THEN** one settle of its place ticks it more than once, ends within the settle's bound of steps, and leaves the place live with no failure (46, 176)

### Requirement: A stage's sessions

`start_sessions` SHALL record one session for each agent a stage lists,
with its settings, or, for `every-file`, one for each file of the
branch at the settle's head matching its glob, numbered from 1 in that
order, then start each; a session SHALL be named `<path>#<entry>/<n>`,
its entry counting the stage's entries from 1 (30, 33, 175, C.2).

#### Scenario: One session per persona

- **WHEN** a stage's agents are `{ rule = "every-file", pattern = "personas/*.md" }` and the branch holds `personas/a.md`, `personas/b.md` and `notes/c.md`
- **THEN** the stage records two sessions, `stages.test#1/1` for `personas/a.md` and `stages.test#1/2` for `personas/b.md`, each starting one fresh agent whose identity names its session (30, 33, 175)

#### Scenario: A stage entered again

- **WHEN** a stage sent back is entered again
- **THEN** its sessions are recorded afresh under entry 2, and those of entry 1 stay in status as they ended (175, 176)

### Requirement: A session runs by flume's own rules

Each session SHALL start, wait for room, take an account, be prompted,
end, stop short, be answered, be held, be retried and be reported as a
simple kind's stage is, under the layers that give every stage's
settings with its entry's settings as its own; a place of a statechart
kind SHALL run at most one agent per session (30, 32, 42, 45, 49, core.10).

#### Scenario: Several agents in one place

- **WHEN** a stage of three sessions starts on a host with room for two
- **THEN** two agents run in the place and the third waits for room, starting once one of the two ends (30, 70)

#### Scenario: A session asks and is answered

- **WHEN** a session stops short needing an answer and its caller tells it the answer naming the stop-short's key
- **THEN** the place waits on that answer, the answer reaches the session kept open, and the other sessions work on (42, 198)

#### Scenario: A lost session retried

- **WHEN** a session's agent goes with nothing delivered and nothing said, and its caller retries naming the session
- **THEN** the place waits on its caller until the retry, which starts the session again with one fresh agent (45, 49)

### Requirement: A session's deliverables are its stage's

A session SHALL deliver its stage's deliverables, each read as 24 and
25 read a stage's, made since that session started, with `{{session}}`
and `{{file}}` in a path filled with its number and its rule's file; a
deliverable naming neither SHALL be read the same for every session
(24, 25, 175, C.2).

#### Scenario: Each persona's own report

- **WHEN** a stage of two sessions delivers `committed:results/{{file}}` and only `results/personas/a.md` is committed
- **THEN** the session for `personas/a.md` reads delivered and the other does not (24, 175)

#### Scenario: A session's second start delivers on its first start's commit

- **WHEN** the conformance scenario "a session's second start, a retry after its first start committed, stopped short and was let go at its time" retries `main.build#2/1` with words once its first start's agent committed, stopped short needing an answer and was let go
- **THEN** the second start's agent makes no commit and goes quiet, and the session delivers at the head of the first start's commit (25, 49, 175)

### Requirement: A stage's end

A stage SHALL end passed once its join is met by sessions that
delivered; sent back once a session found work while the stage was sent
back fewer times than its bound; stopped once a session found work past
it, or its sessions are too few for its join. A session live once its
stage ended SHALL be ended once quiet (31, 112, 131, 175).

#### Scenario: A join of all, of any and of a count

- **WHEN** three sessions run, two deliver and the third works on, once under `all`, once under `any` and once under `count:2`
- **THEN** under `all` the stage has not ended; under `any` it passed at the first delivery; under `count:2` it passed at the second; and each passed stage's working session is ended once quiet (31, 175)

#### Scenario: Found work sends the stage back with its words

- **WHEN** a session stops short having found work and its stage has been sent back fewer times than its `max_send_backs`
- **THEN** the stage ends sent back, and the sessions of the stage the kind enters next are prompted with the found words (112, 131, 175)

#### Scenario: Past its bound

- **WHEN** a session finds work after its stage was sent back as often as its bound
- **THEN** the stage ends stopped (112, 175)

#### Scenario: A rule that matches no file

- **WHEN** a stage's rule matches no file at the settle's head
- **THEN** the stage ends stopped, and status names the rule and its pattern (175)

### Requirement: A manual stage with another after it waits for a finish

Where a manual stage of a statechart delivered and its pass does not take
its top region to a final state, the stage SHALL end passed only once its
caller finished it, whether its kind lands or not, a command stage among
them. Until then no region SHALL move for it, and a retry with words SHALL
run it again (`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: A manual stage before another

- **WHEN** a statechart's manual stage with another after it delivers, flume starts again, its branch gains a commit, and its caller finishes the place, in a kind that lands and in one that does not
- **THEN** no agent starts before the finish, status gives the place waiting on a finish of that session for `delivered` with `flume finish <place>` in its words, and the finish starts the next stage's session

#### Scenario: Run again in place of the finish

- **WHEN** the caller of such a place retries that session with words
- **THEN** a fresh agent of it gets the words, and the place waits for a finish again once it delivers

### Requirement: A run that lands and ends in a manual stage waits for a finish

Where the stage that a top region ran last is manual and the kind lands,
the place SHALL be submitted only once its caller finished that stage
(`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: A run that lands and ends in a manual stage

- **WHEN** a statechart kind that lands, its last stage manual, reaches a final state in each top region
- **THEN** nothing is submitted and the place waits on its caller's finish, which submits it; where that submission's failure takes the run back, the place waits for a finish again once the stage passed again, and the earlier failure takes the run nowhere meanwhile (111, 130, 176)

### Requirement: The run's end submits or waits

Once every top region of a statechart holds a final state and no
session of its place is live, a place whose kind lands SHALL be
submitted as after a last stage's delivery, or end where it holds no
change against its base, and one whose kind does not
land SHALL end done with no caller's word, or wait for that word where
the stage that a top region ran last is manual (111, 114, 130, 176).
Either SHALL first wait on its caller where an amendment has reached no agent.

#### Scenario: Persona passes and is submitted

- **WHEN** a kind's build stage delivers and its test stage passes, its top region reaching `passed`, and the kind lands
- **THEN** flume submits the place's branch through the merge queue once, as after a last stage's delivery (111, 176, S76)

#### Scenario: A run that does not land

- **WHEN** a statechart kind that does not land, its last stage auto, reaches a final state in each top region
- **THEN** the place's work is over as `done` with no caller's word, and the merge queue is asked for no submission (114, 130)

#### Scenario: A run that does not land and ends in a manual stage

- **WHEN** a statechart kind that does not land, its last stage manual, reaches a final state in each top region
- **THEN** the place waits on its caller, whose done makes its work over (114, 130)

#### Scenario: A run that asks or fails

- **WHEN** a session of a statechart kind that does not land asks its caller, is lost, fails with an exit that no transition takes, or leaves a decision standing
- **THEN** the place stands and waits on its caller for that (114, 130)

#### Scenario: Nothing changed

- **WHEN** a kind that lands reaches a final state in each top region, and its branch holds no commit
- **THEN** the place's work is over as `done` and the merge queue is asked for no submission

#### Scenario: An amendment that no agent has

- **WHEN** the engine scenario `amendments: a run that ended waits on its caller for one` amends a place of a landing statechart kind, and one of a kind that does not land, as the last session ends
- **THEN** neither place is submitted or over, and each waits on its caller for the retry of its newest session

### Requirement: The submission's outcome is evidence

`place.submission` SHALL read the outcome of the place's newest
submission as flume confirmed it, and `place.submissions` how many times
flume submitted it. A tick that takes the run from a final state into a
stage on a failure SHALL count one going-back of the submission. A
failure no transition takes SHALL leave the place waiting on its caller,
whose retry submits again; a run over again SHALL wait on no earlier
failure (112, 130, 133, 176).

#### Scenario: A failure taken back to a stage

- **WHEN** a kind's final state `passed` has `{ when = { ev = "place.submission", is = "failed" }, to = "build" }` and the merge queue fails the submission
- **THEN** the next settle moves the region to `build`, the stage's sessions are prompted with the merge queue's words, and status gives the submission sent back once (112, 176)

#### Scenario: A failure nothing takes

- **WHEN** a kind's final states read no submission and the merge queue fails it
- **THEN** the place waits on its caller with the merge queue's words, and the caller's retry submits it again (112, 130)

### Requirement: A decision waits on its caller and is answered once

While a decision stands the place SHALL wait on its caller. `flume
answer` SHALL take an answer naming the region whose state carries a
standing decision, and refuse one naming no such region or given while
an earlier answer to it is unapplied; each tick SHALL be given the
oldest answer unapplied, applied once (74, 130, 176, core.54).

#### Scenario: A stopped stage's decision answered

- **WHEN** a kind's region reaches `stopped`, whose decision answers `retry` or `drop`, and the caller answers `retry` naming the region
- **THEN** the place waited on its caller from the decision's standing, the next settle applies the answer and moves the region to the stage `retry` names, and status gives the answer applied (130, 176)

#### Scenario: An answer refused

- **WHEN** a caller answers a region whose state carries no decision, then answers a standing decision twice before a settle
- **THEN** the first is refused naming the region, the second taken, and the third refused naming the answer taken, who gave it and when (176, core.54)

### Requirement: An answer to a decision ends each agent first

The answer to a decision is a retry of the entry the decision offers:
before it is recorded, each agent that runs in the place SHALL be ended
as a stop with no force ends one, with its record, and the answer SHALL
be refused, recording nothing, naming an agent that is not quiet and
`flume stop <place> --force` (31, 49, 51, 176).

#### Scenario: An answer ends each agent first

- **WHEN** the conformance scenario "an answer to a decision first ends each agent that runs in the place" answers `retry` to `main`'s decision while the agent of the stopped `main.work#1/1` works on, then once it is quiet
- **THEN** the first answer is refused, recording nothing, naming that agent and `flume stop <place> --force`; the second ends the agent before it is recorded, and once applied `main.work#2/1` is the one agent that runs (31, 51, 176)

### Requirement: A session of an entry that is over starts no agent

A session whose stage no longer works at its entry SHALL start no agent, but for an amendment or a word owed after the run's end, and any other retry naming it, forced or not, SHALL be refused naming the sessions of the entry that works and each one's `flume retry <place> --stage <session>`, or, with none, each decision standing and its answer. Before a session starts, flume SHALL end each live agent of such a session as an unforced stop would, and the session SHALL wait, its count not begun, while one works.

#### Scenario: A retry of an entry that is over

- **WHEN** the conformance scenario "a retry naming a session of a stage's entry that is over is refused" retries `main.build#1/1` once test found work and build was entered again
- **THEN** the retry is refused naming `main.build#2/1`, no agent opens, and `main.build#1/1` stays delivered (30, 49, 175)

#### Scenario: A decision's retry, then the older entry's

- **WHEN** the conformance scenario "a decision's retry, then a retry with words of the entry the decision ended, runs one agent" answers `retry` to the decision `main.work#1/1`'s stop left standing, then retries `main.work#1/1` with words, unforced and forced, as a caller did on 2026-12-18
- **THEN** the answer starts `main.work#2/1`; each retry is refused naming `main.work#2/1` and `flume retry <place> --stage main.work#2/1`, no agent opens, and `main.work#2/1` is the one agent that runs (30, 49, 176)

### Requirement: A retry of a session ends each agent but its entry's

A place SHALL run the agents of one stage entry at a time. A retry
naming a session or a stage's path SHALL first end each agent that runs
in the place but the other sessions of the entry it runs, as a stop
ends one and with its record, one that is not quiet only when forced
(30, 31, 49, 51, 175).

#### Scenario: A retry of the live entry ends each agent first

- **WHEN** the conformance scenario "a retry of the live entry first ends each agent that runs in the place" retries `main.test#1/1` while it waits on build's session that works on under a join of `any`, unforced, then forced, then retries it again once its agent is kept open for its answer
- **THEN** the unforced retry is refused naming build's agent and the force that ends it; the forced one ends that agent, its session read stopped, and opens test's; the last closes test's kept-open agent before its fresh agent opens, and one agent runs in the place throughout (30, 31, 49, 51, 175)

#### Scenario: An earlier agent ended before a later session starts

- **WHEN** the conformance scenario "an agent of a passed stage's session working on holds the next stage's session waiting" passes build under a join of `any` while its other session's agent works, and that agent commits test's report before it is quiet
- **THEN** test's session waits until that agent is quiet and ended, then starts, and does not deliver on the report the agent committed (25, 30, 31, 175)

### Requirement: A session that waits for room is its one run

Each session SHALL have at most one run, a session that waits for room counting as that run. Before a session starts, flume SHALL end the wait for room of each session whose stage no longer works at its entry (30, 49, 70, 175).

#### Scenario: A retry of a session that waits for room

- **WHEN** the conformance scenario "a retry naming a session that waits for room ends its wait" holds the host's room so `main.build#1/1` waits, then retries it with words twice
- **THEN** each retry ends the wait and the session alone waits anew since that retry, with its words, status's current run is `main.build#1/1`, and once room frees one agent opens, given the last retry's words and not the first's (30, 49, 70, 175)

#### Scenario: A waiting session of a passed stage

- **WHEN** over the fakes, on a host of one agent, build's second session waits for room while its first works, and the first delivers so build passes under a join of `any`
- **THEN** build's second session reads stopped, and the store holds its `StageStartDelayEnded` before test's session's `StageStarted` (30, 70, 175)

### Requirement: A command's exit is evidence

`stage.exit` SHALL read the exit of a command stage's run, an integer, for the transitions of the state that runs it, once that run ended with an exit recorded. It SHALL read nothing for a stage of agents, for a run that works or stopped with no exit recorded, for one that began otherwise than recorded, and in any other state (`each-atom-is-bound-to-one-operation-of-one-seam`).

#### Scenario: A guard reads an exit

- **WHEN** update@1's `main.move` has `{ when = { ev = "stage.exit", is = 4 }, to = "passed" }`, and its run exits 4
- **THEN** the region `main` moves to `passed` and no agent opens

#### Scenario: An exit no guard names

- **WHEN** that `main.move` also has `{ when = { final = "failed" }, to = "fix" }`, and its run exits 2
- **THEN** the run reads `failed` and `main.fix`'s agent starts with the failure's words

#### Scenario: The exit is read before the failure

- **WHEN** `main.move` lists its transition on `failed` before its transition on the exit 4, and its run exits 4
- **THEN** the region moves to `passed`, and `main.fix` never starts

#### Scenario: A kind that does not read the exit

- **WHEN** update@1, which reads no `stage.exit`, has its move exit 4
- **THEN** the run reads `failed` and `main.fix`'s agent starts, as for any exit but 0

#### Scenario: A start that differed

- **WHEN** the launcher's word says that the move began otherwise than recorded, and an exit 4 is recorded
- **THEN** no guard on the exit holds, and the run's failure goes to `main.fix`

### Requirement: A stage sent back gives each run its words until it passes

Each run of the first entry whose sessions run agents after a send-back SHALL keep the send-back's words. A later entry of a stage whose last entry did not pass SHALL keep that entry's, where no newer send-back gave others (`a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound`).

#### Scenario: A run that never began

- **WHEN** the engine scenario "statechart: a run sent back keeps its words through a start that never began" conflicts a statechart place's submission, has the start of `main.build#2/1` never begin, and its caller retries it with words
- **THEN** its agent's prompt holds the merge queue's words, then the retry's

#### Scenario: Entered again from a decision

- **WHEN** the engine scenario "statechart: a stage entered again after a stop keeps the words it was sent back with" stops a sent-back stage's entry at a decision whose answer enters it again
- **THEN** the new entry's agent gets the words that the last entry was sent back with

### Requirement: A retry of an agent stage's path is refused naming its runs

A retry that names the path of a statechart kind's agent stage SHALL be refused, naming each run of the stage, or saying that it has none yet, and SHALL end no agent and change nothing (`a-retry-runs-the-stage-it-names-afresh-with-its-words`).

#### Scenario: A stage with two runs, and one not entered

- **WHEN** the engine scenario `a_retry_of_a_stages_path_names_its_runs` retries the path of a stage whose entry has two runs, and the path of a stage that the kind has not entered
- **THEN** the first is refused naming both runs, the second saying that it has none yet, and no agent is opened or ended

### Requirement: A launch of a statechart kind makes its place

A launch of a statechart kind from a repository's declaration or a launch's SHALL make its place, keep the kind and the text of the templates flume binds, `stage` and `command`, as the launch read them, record its statechart's first state as the engine starts it, and settle the place once, so a first stage's sessions start at the launch (2, 21, 175, 176).

#### Scenario: A statechart kind launched

- **WHEN** a repository declares a statechart kind whose one region starts at a state running the stage template with one agent, and it is launched
- **THEN** the launch makes the place, its held state holds the kind's statechart and the text of both templates, its region holds its initial state, and the stage's one session has started (2, 21, 175, 176)

### Requirement: A simple kind's place runs by flume's own rules

A place of a simple kind SHALL run by flume's own rules whatever statechart kinds do, holding no statechart, and nothing of it ticked on the engine (21, 177, core.41).

#### Scenario: A change@2 place

- **WHEN** a place of flume's own change@2 is settled by an engine built anew after a restart while its code stage repeats
- **THEN** its next repetition, its verify stage and its submission run by flume's own rules, and no tick is made for it (21, 140, 177, S77)

### Requirement: A run that waits for a manual stage's word takes a retry of it

Where every top region holds a final state and the place waits for its
caller's word of its manual last stage, a retry of that stage's session, an
agent's, SHALL start one fresh agent of it with the retry's words. No region
SHALL move for it, nothing SHALL be submitted meanwhile, and the place SHALL
wait for the word again once the session delivers (`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: Run again, then finished

- **WHEN** the manual last stage of a kind that lands, of either format, delivers, its caller retries it with words, it delivers again, and its caller finishes the place
- **THEN** the fresh agent gets the words, nothing is submitted before the finish, and the finish submits the place at the newer head

#### Scenario: Run again, then finished on its question

- **WHEN** that fresh agent commits and stops short needing an answer, and its caller finishes the place
- **THEN** the place is submitted once

#### Scenario: Run again where nothing lands

- **WHEN** the manual last stage of a statechart that does not land is retried with words while the place waits for its caller's done
- **THEN** the place waits on nobody while the agent works, and for the done again once it delivers

### Requirement: A run that ended takes one retry for an amendment

Where every top region holds a final state, no agent of the place is live, the place is not in the merge queue and an amendment has reached no agent, a retry of the newest session that ran an agent SHALL start one fresh agent of that session. No region SHALL move for it. Once that session delivers, the run's end SHALL be read again, so that a kind that lands is submitted. Where it ends in another way, the place SHALL wait on its caller.

#### Scenario: A change whose verify is over

- **WHEN** the engine scenario `amendments: a statechart run that ended takes the retry that status names` amends a place of a kind of three agent stages after its run ended, and runs the retry that status names
- **THEN** the retry names the last stage's session, one fresh agent of it starts with the amendment at the end of its prompt, each region stays in its final state, and the place is submitted one time once the session delivers

#### Scenario: Any other retry of an entry that is over

- **WHEN** the engine scenario `amendments: a retry of an earlier session of a run that ended is refused` retries that place's first session
- **THEN** it is refused naming the retry of the newest session, and no agent opens

#### Scenario: The retried session stops short

- **WHEN** the engine scenario `amendments: a retried session of a run that ended waits on its caller where it stops short` has that fresh agent stop short with found work
- **THEN** the place is not submitted, no region moves, and the place waits on its caller with the agent's words
