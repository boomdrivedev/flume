# agent-observation Specification

## Purpose
The one observation of a start's agent: whether it lives, from the watch its terminal arms on its exit, what it does and said while it lives, what reads the observation, and flume's record of it as a cache that the observation overrides.

## Requirements

### Requirement: One observation says whether a start's agent lives

The core SHALL observe a start's agent by one function, which answers coming up, lives, unknown, or exited with why. Once the terminal names the agent, the core SHALL take whether it lives from the watch its terminal armed for the start alone: exited once the watch heard the exit, unknown while its sender is out of reach, and lives otherwise. It SHALL ask the agent nothing and read no process to learn it (`one-observation-says-whether-a-starts-agent-lives`).

#### Scenario: An agent lives until its exit is heard

- **WHEN** the engine scenario `observations: an agent lives until its exit is heard` launches a fix whose fake agent begins and works, settles twice, and then the fake terminal sends its program's exit with code 3
- **THEN** status gives the agent living and working at both settles, then exited with code 3, and the fake agent's and fake terminal's logs hold no send to the agent and no read of a process between its begin and its exit

### Requirement: A start comes up until its terminal names its agent

Before the terminal's open names a start's agent, the observation SHALL be coming up while flume's opening command runs, and exited, never opened, once it runs no more with no agent named and no unanswered open recorded. A start whose watch has no sender yet, as a printed start before its first renewal, SHALL be coming up until its stage's limit passes from its start, and then exited, never renewed (`one-observation-says-whether-a-starts-agent-lives`).

#### Scenario: An opening that ends with no agent named

- **WHEN** the engine scenario `observations: an opening that ends with no agent named is never opened` launches a fix whose opening command the fake host ends before the fake terminal's open answers
- **THEN** status gives the start coming up while the command runs, then exited, never opened, and the next settle closes the stage never begun and frees its room

#### Scenario: A watch with no sender past its stage's limit

- **WHEN** the engine scenario `observations: a start whose watch has no sender is never renewed past its limit` launches a fix whose fake terminal arms a watch with no sender yet, and the fake clock passes the stage's limit
- **THEN** status gives the start coming up until the limit, then exited, never renewed, and the next settle closes the stage never begun

### Requirement: A living agent's doing comes from its terminal and its words from its own record

While a start's agent lives, the observation SHALL give whether it works, waits or asks from its terminal, and what it said, started, received or asking, from its own record. A terminal's reading of it stopped while its watch heard no exit SHALL give its doing as unknown, so it is not quiet, and no flag that a plugin keeps SHALL say whether it works or waits (`one-observation-says-whether-a-starts-agent-lives`).

#### Scenario: A pane read stopped before its exit is heard

- **WHEN** the engine scenario `observations: a pane read stopped before the exit is heard is not quiet` reads a begun fix's agent stopped from the fake terminal while its watch has heard nothing, settles, and then the fake terminal sends the exit
- **THEN** the settle reads it living with its doing unknown and ends nothing; once the exit is heard, the next settle reads it exited and closes the stage lost

### Requirement: Status, the room count, stop, message and every step read the observation

Status, the room count, a stop, a message and each step of a settle SHALL take whether a start's agent lives from the observation alone, never from a flag flume wrote. A start SHALL count against room from when it takes room until its observation is exited, whatever its close (`one-observation-says-whether-a-starts-agent-lives`, `live`).

#### Scenario: A delivered start holds room until its exit is heard

- **WHEN** the engine scenario `observations: a delivered start holds room until its exit is heard` runs a host of one agent, a fix that delivers while the fake terminal holds its agent's exit back, and a second fix waiting for room, and then the fake terminal sends that exit
- **THEN** the second fix waits for room while the first start, closed delivered, is observed living, and it starts at the settle after the exit is heard

#### Scenario: A stop of a place whose agent exited

- **WHEN** the engine scenario `observations: a stop of a place whose agent exited closes nothing` stops a place whose begun agent's exit the fake terminal sent and no settle has read
- **THEN** the stop closes no agent, and the stage reads stopped

#### Scenario: A message to a place whose agent exited

- **WHEN** the engine scenario `observations: a message to an agent that exited waits for the next session` sends a message to a place whose agent's exit the fake terminal sent
- **THEN** the message is recorded and waits, and nothing is posted or typed to the agent that exited

### Requirement: flume's record of an agent is a cache that the observation overrides

A start's record SHALL keep its last observation and its time. Where the observation differs from it, status SHALL give the observation with the record and its time, and the next settle SHALL write the observation and the close it implies in every state of the start: coming up, begun, kept open, hibernating, or closed while its agent ran (`flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now`).

#### Scenario: Status gives an exit before a settle writes it

- **WHEN** the engine scenario `observations: status gives an exit before a settle writes it` has the fake terminal send a begun fix's agent's exit, asks status, and then settles
- **THEN** status gives the agent exited, with the record's living observation and its time beside it; the settle writes the exit and closes the stage lost, and status then gives no record beside the observation

#### Scenario: A kept-open start whose agent exits

- **WHEN** the engine scenario `observations: a kept-open start whose agent exits is let go` has a fix's agent stop short and be kept open, and then the fake terminal sends its exit
- **THEN** the next settle writes the exit and lets the start go, and its room is free

### Requirement: A start whose watch is out of reach holds room and is said once

A start whose watch's sender is out of reach SHALL be observed unknown, with why, and SHALL hold room. Status SHALL give it with why and since when. The first settle that reads it unknown SHALL write one record of it in the place's trace and one line of flume host's log, each naming the room it holds: its stream, its label and its account. A later settle that reads it unknown again SHALL write none (`one-observation-says-whether-a-starts-agent-lives`, `live`).

#### Scenario: A sender out of reach, then its exit

- **WHEN** the engine scenario `observations: a watch out of reach holds room and is said once` runs a host of one agent, puts a begun fix's watch out of reach on the fake terminal, launches a second fix, settles three times, and then brings the sender back and sends the exit
- **THEN** status gives the first start unknown with why and since the first of those settles, the second fix waits for room, the fake telemetry holds one record of the unknown naming the first start's account, and after the exit the first start is exited and the second fix starts

### Requirement: A start's watch is armed once its agent is named and dropped at its exit

The core SHALL arm a start's watch at its first observation once its terminal names its agent, and again at the settle after one that read its sender lost; it SHALL arm none for a start whose record holds its exit, and SHALL drop the watch once the record holds the exit or the place is tidied (`an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: One watch for each start

- **WHEN** the engine scenario `observations: each start arms one watch` runs a fix through two stages, settling five times in each, the fake terminal putting the first stage's watch out of reach once and bringing it back
- **THEN** the fake terminal's log holds two arms of the first start's watch, one at its open and one at the settle after it was lost, one arm of the second's, and no arm of either after its exit was written

#### Scenario: A round's wait on an agent that exited

- **WHEN** the unit test `a_rounds_wait_that_writes_an_exit_drops_its_watch` arms a begun start's watch, ends its fake terminal agent, and has its stage wait on the person's round
- **THEN** the round's write holds the start's exit, and the engine holds no watch of the start

### Requirement: The start's secret is not the observation

No process that carries a start's secret SHALL keep its start living: a start whose watch heard its agent's exit SHALL be observed exited while its pane's shell or a process its agent left running carries the secret, and the secret SHALL still mark each process that the start's hold ends (`one-observation-says-whether-a-starts-agent-lives`, `every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: A process left with the secret

- **WHEN** the engine scenario `observations: a process left with the secret keeps no start living` has the fake terminal send a begun fix's agent's exit while the fake host holds a process carrying its start's secret
- **THEN** the next settle observes the start exited, closes the stage lost and frees its room, and ends the start's hold, naming that process

### Requirement: A start begun before the host booted is exited by the reboot

A start whose terminal named its agent, whose record holds no exit, and that began before the host's last boot SHALL be observed exited, with the why `rebooted`, whatever its terminal answers for its identity, and no watch SHALL be armed for it. A host that gives no boot time SHALL leave the observation to the start's watch (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`, `one-observation-says-whether-a-starts-agent-lives`).

#### Scenario: A terminal that still answers for the agent after a reboot

- **WHEN** the engine scenario `observations: a start begun before the host's reboot is exited whatever its terminal answers` begins a fix's code start, reboots the fake host, keeps the fake terminal's agent running under the start's identity, and asks status before any settle
- **THEN** status gives the agent exited, the host rebooted, the room count holds no agent for it, and the fake terminal's log holds no arm of a watch for it after the reboot

#### Scenario: A start begun after the boot

- **WHEN** the unit test `observe_a_start_begun_after_the_hosts_boot_by_its_watch` reboots the fake host, then begins a fix's code start
- **THEN** the start is observed living, by the watch its terminal armed

### Requirement: Every step of a start observes its agent before it acts

Each step of a settle that acts on a start SHALL take whether its agent lives from the observation of the stage's own agent before it acts, in every state of the start, a start closed never begun or lost among them. What else stands under the start's identity in its terminal SHALL never answer whether the stage's agent lives (`every-step-of-a-start-reads-whether-its-agent-lives-first`).

#### Scenario: A never-begun start's agent that speaks after its exit

- **WHEN** the engine scenario `observations: a never-begun start whose exit is heard never goes on as begun` closes a fix's code start never begun at its limit, the fake terminal sends its agent's exit, and the fake agent's record then says it started and received its prompt
- **THEN** the next settle observes the start exited, and the stage stays never begun with its room free

#### Scenario: A lost stage whose pane holds a bare agent

- **WHEN** the engine scenario `observations: a lost stage observes its own agent, never the bare one in its pane` closes a fix's code start lost at its agent's exit, and the fake terminal then brings an agent back bare under its identity, working
- **THEN** status and each settle observe the start exited, the room count holds no agent for it, and the bare agent is ended by the first settle that reads it quiet

### Requirement: A start still open closes at its agent's exit as its state names

At the settle that writes a start's exit, a start still open SHALL close as its state names: one starting or started never begun, one begun delivered where its deliverable is met and lost otherwise, and one kept open let go. A carried start that said it started SHALL be read as a carried start that did not receive its prompt (`a-start-holds-room-only-while-its-agent-lives`, `never-begun`).

#### Scenario: A started start whose agent exits

- **WHEN** the engine scenario `observations: a start that said it started and exits closes never begun` launches a fix whose fake agent says it started and does not receive its prompt, and the fake terminal sends its program's exit before a second sending
- **THEN** the next settle closes the stage never begun, never lost, with its end `stage/code/1/never-begun`, frees its room, and the stage waits on its caller's retry

#### Scenario: A begun start whose agent exits with its deliverable

- **WHEN** the engine scenario `observations: a begun start whose agent exits with its deliverable closes delivered` has a begun fix's fake agent commit its deliverable while its terminal reads it working, and then the fake terminal sends its program's exit
- **THEN** the next settle closes the stage delivered, never lost, frees its room, and the next stage follows

### Requirement: What an agent left is taken in before its exit is judged

Once a settle reads an agent exited, and before it judges the start, `flume host` SHALL take in each message that stands in the place's `messages/` folder and read the agent's record again. A start whose agent received its prompt SHALL then be read as begun, and one whose account was spent SHALL go on under the pool's next account (`a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another`).

#### Scenario: An exit heard before what the agent left

- **WHEN** the test `an_exit_heard_before_what_the_agent_left_goes_on_under_the_next_account` has an agent under the first of two accounts take its prompt, stop at its account's limit and exit, with every message, all but its start's word, or all but its start's word and its prompt's receipt still standing when the settle reads its exit
- **THEN** that settle starts the stage again under the second account, and the stage is not closed never begun or lost

#### Scenario: An exit with nothing left

- **WHEN** the test `an_exit_of_an_agent_that_left_nothing_is_never_begun` has an agent say it started and exit with no message standing
- **THEN** the settle closes the stage never begun under its first account, and starts nothing

### Requirement: A limit told after the exit was judged still moves the stage on

Where a hook's word that comes once the exit was judged tells of the account's limit, the account SHALL be marked spent, also where a later start took the stage. A stage still closed never begun or lost by that start SHALL go on under the pool's next account at the next settle, waiting on no caller (`a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another`).

#### Scenario: A limit told in each order

- **WHEN** the test `a_limit_and_an_exit_end_alike_in_each_order` has an agent's limit taken in before its exit, left after its exit and before it is judged, and left once its exit was judged
- **THEN** each ends with the first account spent and the stage's second start under the second account

#### Scenario: A limit told of a start read lost

- **WHEN** the test `a_limit_told_of_a_begun_start_read_lost_goes_on` leaves the limit of a begun start once its exit was judged lost
- **THEN** the account is spent, and the stage goes on under the second account

#### Scenario: A limit told after a retry

- **WHEN** the test `a_limit_told_after_a_retry_marks_the_account_alone` leaves the limit of a start that its caller's retry replaced
- **THEN** the first account is spent, and nothing more is started

### Requirement: A late limit has its stage wait for room at once

The look that takes a late limit in SHALL record, in the place's own events, that the stage waits for room. The host's next settle SHALL then start the stage, whether or not somebody asked for a settle of the place and whether or not its stall is recorded (`a-settle-reads-only-the-places-where-something-is-pending`). Where flume's store refuses that record, the hook's word SHALL stay in the place's folder and be taken in again.

#### Scenario: A limit whose ask for a settle is lost

- **WHEN** the test `a_late_limit_that_only_a_look_heard_goes_on_at_the_next_watch_settle` has a look take in the limit of a stage whose stall is recorded, and nobody asks for its settle
- **THEN** the next settle of the pending places starts the stage under the second account

### Requirement: A late limit leaves to its caller what is its caller's

A limit told once the exit was judged SHALL start nothing where the stage delivered, where its caller asked to stop that start, where its agent began without its settings, or where its pane holds an agent left for a person. The stage SHALL then wait for its caller.

#### Scenario: A limit told after a stop before the start began

- **WHEN** the engine scenario "account pools: a limit told of a start that its caller stopped before it began leaves the stage to its caller" has the limit told once the stopped agent exited
- **THEN** the stage stays never begun, with its one start

### Requirement: A caller's stop has the last word over a limit

Once a caller asked to stop a start, no limit that its agent tells of SHALL start its stage again, whatever comes in later and in whatever order; the account SHALL still be marked spent (`a-stop-ends-the-agent-and-nothing-else`). This SHALL hold where the agent exited before the stop and no settle judged it, where its stage was read never begun while it ran, and where the terminal refused the stop's close.

#### Scenario: A stop in each state of the start

- **WHEN** the engine scenario "account pools: a caller's stop has the last word over a limit told later, of an agent that exited before the stop and no settle judged, one still running of a stage read never begun, one whose exit is heard after its prompt's receipt, and one whose close was refused; each account is spent" runs
- **THEN** each stage keeps its one start and waits on its caller, and its account is spent

#### Scenario: A limit told after a caller's stop

- **WHEN** the test `a_limit_told_after_a_callers_stop_marks_the_account_alone` has the agent of a starting and of a begun stage exit, its caller stop it before a settle judges that, and its hooks' last words come then
- **THEN** the first account is spent, and nothing more is started

#### Scenario: A limit told before the stopped agent's exit is heard

- **WHEN** the test `a_limit_of_a_stopped_agent_whose_exit_is_not_heard_marks_its_account` has the caller stop the living agent of a never-begun stage, and the agent tell of its limit and then exit
- **THEN** the first account is spent, and nothing more is started

### Requirement: A limit of an agent begun without its settings is no limit of its account

Before it marks an account spent for a start, live, over or replaced, flume SHALL read the agent's own word of how it began, and SHALL mark none where the agent began without its start's settings: that agent can have run under another account (`a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word`).

#### Scenario: A late limit of another account

- **WHEN** the test `a_late_limit_of_an_agent_begun_otherwise_spends_no_account` leaves, once the exit was judged, the words of an agent that ran under another configuration home, with its start still its stage's and with a retry's in its place
- **THEN** the start's account is not spent, and nothing more is started

### Requirement: A copy that the terminal brought back is ended before the place's next start

Before a start opens in a place, flume SHALL end, once quiet and as a stop with no force ends it, each copy that the terminal brought back: an agent standing under the identity of an earlier start of the place whose exit was heard, as herdr's restore brings back a plain `claude --resume`. Such a copy SHALL count in no room (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: A copy that waits, after a delivery

- **WHEN** the engine scenario `observations: a copy the terminal brought back is ended before the next start` has a begun stage's fake agent commit its deliverable, then the fake terminal's agents end, as at its restart, and the fake terminal brings that start's agent back bare, waiting
- **THEN** the next settle closes the stage delivered, ends the brought-back agent through the fake terminal with no force before the next stage's start opens, and the next stage's start opens (77, 70)

### Requirement: A copy that is not quiet holds the place's next start

While a copy that the terminal brought back stands not quiet, unread or in a conversation's pane, flume SHALL NOT end it, and the place's next start SHALL wait for room, its wait naming the copy. A terminal that says it holds no agent SHALL hold no start. A caller's retry SHALL first end what stands in its own stage's last pane, or be refused, as held-state says (`each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one`, `flume-never-ends-an-agent-that-is-not-quiet-unless-forced`).

#### Scenario: A copy that works holds the next start

- **WHEN** the engine scenario `observations: a copy the terminal brought back that works holds the next start` has a begun stage's fake agent commit its deliverable and exit, the fake terminal brings that start's agent back bare and reads it working for two settles, and then reads it waiting
- **THEN** the stage is delivered and the next stage waits for room, its wait naming the brought-back agent, no settle ends that agent while it works, and the settle after it reads waiting ends it with no force before the next stage's start opens (77, 70, 31)

#### Scenario: A copy that flume cannot read

- **WHEN** the engine scenario `observations: a copy flume cannot read holds the next start` does the same, the fake terminal reading the brought-back agent's state unknown
- **THEN** the next stage waits for room, its wait naming that agent, and no settle ends it (77, 70, 31)

#### Scenario: A terminal that holds no agent

- **WHEN** the engine scenario `observations: a terminal that holds no agent holds no next start` delivers a stage at its agent's exit under a fake terminal that holds no agent and reads every state unknown
- **THEN** the next stage's start opens and no agent is ended (77, 70, 32)

### Requirement: flume host stops the agent of a start closed never begun once it is quiet

A start closed never begun whose agent lives SHALL hold room and its account. Each settle of its place SHALL first read whether its agent began after all, save one whose open went unanswered, and else end it once quiet, as a stop with no force does, its stage left never begun. An agent read not quiet, or whose state flume cannot read, SHALL NOT be ended (`a-start-holds-room-only-while-its-agent-lives`, `flume-never-ends-an-agent-that-is-not-quiet-unless-forced`).

#### Scenario: A never-begun agent that waits

- **WHEN** the engine scenario `observations: a never-begun start's agent is stopped once it is quiet` runs a host of one agent, a fix whose fake agent says it started and does not receive its prompt after two sendings while its terminal reads it waiting, the fake terminal holding its exit back, and a second fix waiting for room, and then the fake terminal sends that exit
- **THEN** the first stage closes never begun, a settle ends its agent through the fake terminal with no force, the second fix waits for room while the exit is held back, and it starts at the settle after the exit is heard, the first stage still never begun

#### Scenario: A never-begun agent that works

- **WHEN** the engine scenario `observations: a never-begun start's agent that is not quiet is reported once` closes a fix's stage never begun as the scenario above does, while its fake terminal reads its agent working, settles three times, and then the fake terminal reads it waiting
- **THEN** no settle ends the agent while it works, and the settle after it reads waiting ends it with no force

### Requirement: An agent that outlives its start's close is reported once

Where a settle reads the agent of a start closed never begun not quiet, flume SHALL report it once, naming the start and the room it holds: its stream, its label and its account. The report SHALL be one record in the place's trace and one line of flume host's log, and status SHALL give that settle's time with the place's agent until its exit; a later settle SHALL report nothing more (`a-start-holds-room-only-while-its-agent-lives`, `never-begun`).

#### Scenario: Reported once while it works

- **WHEN** the engine scenario `observations: a never-begun start's agent that is not quiet is reported once` runs
- **THEN** status gives the agent's `outlives_since` at the first of the three settles, the fake telemetry holds one `agent holds room` record under the start's span naming its account, and flume's log holds one line naming the start, its stream, its label and its account

### Requirement: One status reads each start's observation once

A status SHALL read each start's observation once, and SHALL give that one observation wherever it names the start: among the starts behind the host's, a stream's, a label's or an account's count of room, and as its place's agent, which adds what a living agent does and said. So the counts of room and the place's agent never disagree on whether an agent lives (`one-observation-says-whether-a-starts-agent-lives`).

#### Scenario: One read of each watch

- **WHEN** the engine scenario `observations: a status reads each start's observation once` asks status of a host where two fixes' agents live, one of them working, and a third fix's exit the fake terminal sent and no settle wrote
- **THEN** the fake terminal's log holds one read of each start's watch for that status, the two living starts are among their stream's starts with the observation their place's agent gives, and the third is among no count and its place's agent gives it exited

### Requirement: A start whose open went unanswered is unknown and holds its room

A start whose open the terminal left unanswered SHALL close its stage never begun at once, in words that say the terminal did not answer and never that it refused. Its observation SHALL be unknown, with the terminal's words, and it SHALL hold its room and its account, in every count and in status, until what the open left is found or the terminal answers that nothing of it runs (`one-observation-says-whether-a-starts-agent-lives`).

#### Scenario: An open with no answer

- **WHEN** the engine scenario `late opens: an open with no answer reads unknown and holds its room` runs a host of one agent, a fix whose open the fake terminal leaves unanswered, and a second fix, and settles three times
- **THEN** the first fix's code reads never begun with an end that says the terminal did not answer and holds no `refused`; status gives its agent unknown with the terminal's words, among the starts behind the host's count; and the second fix waits for room

#### Scenario: flume host comes back before the terminal answers

- **WHEN** the engine scenario `late opens: an unanswered open is still unknown after flume host comes back` rebuilds the engine over the same store after such an open, and the fake terminal then brings the agent up
- **THEN** the start reads unknown and holds its room at the host's start, and the next settle reads the agent under the same start

### Requirement: What an unanswered open left is stopped once it is quiet

flume SHALL end what an unanswered open left, once it is found, as it ends the agent of a start closed never begun. A pane that the terminal reads running nothing but its shell SHALL count as quiet there. An agent that comes up late SHALL NOT be taken as its stage's, and SHALL be sent no prompt (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`, `flume-never-ends-an-agent-that-is-not-quiet-unless-forced`).

#### Scenario: A workspace that comes up late

- **WHEN** the engine scenario `late opens: a workspace that comes up late is found and closed` leaves a fix's open unanswered on a host of one agent, a second fix waiting for room, and the fake terminal then brings up what the open made with no program in it
- **THEN** the next settle closes it under the start's identity, the start is exited at its exit, and the second fix's code starts

#### Scenario: An agent that starts late

- **WHEN** the engine scenario `late opens: an agent that starts late is counted and stopped once quiet` brings up the agent of an unanswered open working, the fake agent saying it started, settles twice, and then has the terminal read it waiting
- **THEN** status gives it living and working in the host's count at both settles with no close logged; the settle after it waits closes it with no force; no prompt is sent to it, and the stage stays never begun

### Requirement: An unanswered start ends only on the terminal's own answer

A start whose open went unanswered SHALL be exited only where its watch hears an exit, the terminal's answer that nothing of it runs among them, or its host rebooted. A call with no answer SHALL NOT end it. While it is not exited, flume SHALL open no other start of its stage, on a place of any kind (`each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one`).

#### Scenario: Nothing was left

- **WHEN** the engine scenario `late opens: an unanswered start ends once the terminal answers that nothing runs` leaves a fix's open unanswered, settles while the terminal does not answer, and then has it answer that nothing of the start runs
- **THEN** no settle before that answer frees the room, and the next one after it reads the start exited, gone, and frees its room, its stage never begun and waiting on its caller's retry

#### Scenario: A statechart that goes back to the stage

- **WHEN** the engine scenario `late opens: a statechart opens no other try of a stage beside an unanswered start` runs a kind whose stage's failure goes back to the same stage, its first open unanswered
- **THEN** no second session of the stage opens while the first start is unknown or its late agent lives, and one opens at the settle after its exit
