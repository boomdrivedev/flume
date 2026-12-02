# Design

## Context

See proposal.md for why.

**flume today.** Every act writes a place's document of held state through three functions of the core, `Engine::create`, `Engine::update` and `Engine::remove_held` (`crates/flume-core/src/held.rs`), at about 85 sites in 23 modules. `update` reads the document, lets the act change it, and writes it by compare-and-set, reading again where the version moved. `stamp` then sets since-times and waits on the written state, and `trace` names spans and gives telemetry's signals from the change between the two states. Side effects run between those writes, in whichever process asked: each command builds the core in its own process (`crates/flume/src/commands/mod.rs`, `build()`), and flume host runs the watch's settles and serves status. flume host then reads every document and commits the difference to flume's store (`Engine::keep_drive`, `events_between`, `facts_of_held`, `crates/flume-core/src/drive.rs`). A place's document holds the whole `HeldState` (`crates/flume-seams/src/held.rs`): its record, with the kind and its prompts, the location and the repository's folder, the agents' settings and the brief, and its phase, stages and starts, submission, ends, holds, waits, trace, fixes and a statechart's engine state.

**flume's store.** It is a LiveStore store per drive, `flume_local` on a host that is not attached, in `$XDG_STATE_HOME/flume/stores/flume_local/`, which flume host alone opens (`crates/flume/src/profiles/drive/livestore.rs`). Its materializers write SQL statements from each event's arguments, and LiveStore hashes each materializer's statements with no query at hand (`livestore-sync`, `materializer_hashes`), so a materializer is a pure function of its event. A materializer sees the event's sequence number in `ctx.event`. `Store::subscribe_stream` gives a query's results each time the tables change. Version 1 of the schema is in `crates/flume-events/schema/v1/`, and no reader pins it (the cloud's main holds no pin of it). weir's check takes no key at an event's root but `x-permission` and `$defs`, so an event cannot be marked client-only, and every event of the store syncs once the store has a backend.

**The person's words.** On 2026-12-01: "isn't this context sensitive? i don't get how there is a universal rule for this. livestore is "event" driven. in some cases the event is before the action and in some cases it is after." Then: "why are we comparing things. do you not understand the architecture of cqrs and append only logs and eventing?" Then: "we might even consider using state machine integration ... our rust tools won't use xstate but we could use it in our cloud console. flume is a state machine meant to take ideas from xstate, e.g. side effects, etc." And on the card "Make flume's log its truth: each place a state machine built from its events, whose side effects write their outcomes as events?": "Yes: each place is a state machine built from its events". LiveStore's pages on side effects and on state machines say one firm thing: the machine listens to query results, and its side effects commit new events.

This design relies on these claims:

- `each-place-is-a-state-machine-built-from-its-events`, the person's ruling, which this change proposes (decisions 1 to 12).
- `each-tool-keeps-its-own-store-for-each-drive`: one process leads the store, and a call carries an id so that a retry commits once (decisions 7, 8).
- `the-shared-framework-is-livestore-and-effect`: the store is LiveStore's, its tables built by its materializers (decision 9). flume has no TypeScript, so it takes no Effect.
- `each-stores-events-have-one-schema-and-one-generator` and `each-stores-schema-is-closed-json-schema-one-folder-per-version`: the events are closed JSON Schema in `crates/flume-events/schema/v1/`, and weir's generator writes their Rust (decision 3).
- `the-cloud-leads-each-stores-schema`: no reader pins version 1, so version 1 changes in flume at no cost (decision 3).
- `a-tools-store-holds-no-repository-content` and `an-event-holds-its-text-inline-and-erasing-a-customer-deletes-all-their-stores`: no event holds a path, a kind's text, a prompt, an agent's settings or a task's output. A person's words, such as an answer or a message, are inline (decision 2).
- `a-place-is-named-in-flumes-store-by-its-trace`: a place's id in the store is its trace's id, which its launch's request names (decision 2).
- `flumes-events-name-the-permissions-a-host-a-planner-and-an-operator-hold`: each event that flume host commits needs `fw.host.report` (decision 3).
- `each-leased-event-names-its-lease-and-each-act-runs-once` and `every-act-of-flume-is-safe-to-repeat`: each event of a place names its lease, and each side effect commits one outcome across restarts (decision 5).
- `the-cloud-learns-flumes-status-from-flumes-store`: a place's events are in the order flume made them (decisions 4, 9).
- `one-resident-per-tool`, `reads-go-through-the-resident`, `flume-host-serves-status-and-its-subscription-on-its-socket`, `residents-speak-json-lines-over-a-unix-socket` and `the-service-manager-starts-each-resident`: every act and every read runs in flume host, and a command asks it (decisions 7, 8).
- `a-residents-core-stays-synchronous-behind-a-tokio-edge` and `a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`: the machine is synchronous core code that says what to do now, and the edge runs one task for each place with an inbox, effects as tracked child tasks, and core calls on the blocking pool (decisions 4, 7).
- `flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition`: the engine decides every transition of a statechart kind's regions. The place's machine commits each tick's state, and moves no region (decision 11).
- `flume-confirms-an-outcome-only-once-it-acted-on-it`: flume confirms a merge queue's outcome once the events of its act are committed (decision 5).
- `each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`: a hook exits 0 where flume host does not answer (decision 8).
- `flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`: a restart reads each place from its events (decision 5).
- `code-outside-a-profile-names-no-tool`, `a-profile-implements-its-seams-interface-and-nothing-of-the-core` and `one-conformance-suite-holds-every-profile-to-flumes-contracts`: the fold is flume's one meaning of the events, and one set of scenarios holds the fake drive store and the LiveStore profile to it (decision 9).
- `logic-is-tested-as-units-and-few-tests-run-the-binary`, `a-tool-has-no-mode-that-only-its-tests-use` and `a-gate-test-asserts-no-real-time-bound`: the machine is tested as units and over the fakes, the suite drives the same step functions that flume host drives, and the binary's tests are few (decision 13). The core runs one way: each side effect a place runs beside its task is handed to the engine's effects seam, which flume host leaves to its reaction, a child task of the place's, and which the fakes' world runs and concludes at once; no flag of the engine changes what an act does.
- `each-part-is-a-moon-project`, `one-task-per-check`, `each-tracked-file-has-a-formatter`, `the-gate-validates-specs-strictly`, `open-changes-archive-cleanly` and `one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify`: no project is added, and each task names its own narrow check.

It departs from these claims, and proposes the versions below in their place:

- `an-act-is-done-only-after-its-event-is-committed`: an outcome is committed after its act, so the claim says the order by case.
- `a-place-document-is-written-whole-by-compare-and-set`: no document of a place is written.
- `flume-keeps-its-held-state-on-its-host-outside-every-repository`, `flume-keeps-only-the-live-state-of-its-places`, `held-state`, `no-act-leaves-a-worktree-or-branch-that-the-held-state-does-not-name`, `a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it`, `a-report-kept-beside-the-held-state-goes-with-the-place` and `flumes-list-answers-at-once-from-the-held-state`: each said a place's document, or a folder beside it.
- `flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription` and `flumes-one-process-is-its-resident-and-no-other-command-waits-on-the-merge-queue`: each let a command settle a place in its own process.
- The proposed `flume-host-brings-flumes-store-into-line-with-the-held-state`: the compare step goes. The person withdraws it.

### The versions proposed to Boom

Each revision names `each-place-is-a-state-machine-built-from-its-events` as its cause, so one `boom accept --cause each-place-is-a-state-machine-built-from-its-events` takes them. The narrative `flumes-held-state` includes the ones it explains.

| Claim | Version | What it is |
|---|---|---|
| `each-place-is-a-state-machine-built-from-its-events` | `a733eec463e5` | New decision, the person's ruling, the cause of the others |
| `flume-host-decides-each-places-events-in-turn` | `c057441ea2f6` | New invariant, which supersedes `a-place-document-is-written-whole-by-compare-and-set@5956d1bbca28` |
| `each-command-of-flume-asks-flume-host` | `581e577415d8` | New invariant: what a command does when flume host does not answer, starting it on a bare install and naming the service manager where that keeps it |
| `each-event-of-a-place-holds-its-own-facts` | `bde0230e4ee6` | New invariant, the person's ruling: each event holds its own facts, its meaning is its name's for the fold and the materializers alike, and no event is made by comparing two states |
| `an-act-is-done-only-after-its-event-is-committed` | `7047238b8340` | Amends `12ce2d13c231`: a request before its act, an outcome after it |
| `flume-keeps-its-held-state-on-its-host-outside-every-repository` | `55c958c3e86d` | Amends `4079a4ff047f`: the state of the places is in flume's store |
| `flume-keeps-only-the-live-state-of-its-places` | `857c5efa9b04` | Amends the proposed `ce8ed750f08c`: the tables keep the live places, the log every event |
| `held-state` | `c42a5eee6ef7` | Amends `a8b4d73fdce4`: the term names what the store holds of the places |
| `no-act-leaves-a-worktree-or-branch-that-the-held-state-does-not-name` | `3586834dfec9` | Amends `7d23001be979`: the store names each place |
| `a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it` | `82d40d35fd75` | Amends `06ee1ddf435a`: the folder by the place's id, and its materials |
| `a-report-kept-beside-the-held-state-goes-with-the-place` | `ff497848ce0c` | Amends `91af67675eba`: a report in the place's own folder |
| `flumes-list-answers-at-once-from-the-held-state` | `a183e61fbc6b` | Amends `b21becbea8eb`: the list reads flume's store through flume host |
| `flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription` | `9ddf12b60005` | Amends `dc8e622116da`: every settle runs in flume host |
| `flumes-one-process-is-its-resident-and-no-other-command-waits-on-the-merge-queue` | `3bd2d3ae9707` | Amends `9ef5758d1fd0`: no command settles in its own process |
| `flumes-held-state` (narrative) | `f3550f974646` | Amends `fd522d72f081`: the held state as the events of the places |

## Goals / Non-Goals

**Goals:**

- One record of each place: its events in flume's store, and the tables that they build.
- Each place a state machine in flume's own code: requests that a guard takes or refuses, side effects that begin with an event and commit their outcome, and a reaction to each change.
- Every act and every read of a place in flume host, one place's events at a time.
- No held-state document, no compare step and none of their tests.

**Non-Goals:**

- The host's own documents. The deliveries, each account's spent time and reading, each intent's affinity, the host's watch and each stream's charges stay documents of the store seam, written by compare-and-set. They are the host's, not a place's.
- Syncing, leases and live controls. The store has no backend, and acting on an offer, a lease or a live control is a change of its own. Each event still names its lease, null for a local launch.
- xstate, or any framework of state machines in Rust.
- Code that moves a host's documents into events. The Migration Plan says how it is done once.
- A second version of the schema. Version 1 changes in place, since no reader pins it.

## Decisions

### 1. A place's state is `HeldState`, built by one fold of its events

`HeldState` stays the type of a place's state, so that the core's reading of a place keeps its shape. It is no longer written. `flume-seams` gives `meaning(event, at)`, the one meaning of each event by its name: the steps it takes on a place's state. A step sets a value, appends to a list, takes items off a list, sets a field of the items that match, counts, records an end by its key, adds a stage, or stands a stage or the submission in a state since the event's `at`. `HeldState::apply(&mut self, &Event)` takes those steps, and `HeldState::of(events)` is the fold of a place's events from none. The LiveStore profile's materializers take the same steps on its tables, so the tables and the fold give one state (`each-event-of-a-place-holds-its-own-facts`). The fold reads no clock and no seam. An event that names a place the fold has no launch for changes nothing, and a second `LaunchAsked` for a place changes nothing.

The parts of `PlaceRecord` that the store must not hold move into `Materials` (decision 2): the location and the repository's folder, the kind with its stages' prompts, the stage template's text, the brief, each stage's settings, `every_stage`, `repository_settings`, `repository_agents` and the binding. `PlaceRecord` keeps their digest, the kind's name, version, identity and stages by name, and the location's digest. `ChartHeld.template` and each `ChartSession`'s declaration become digests of materials. The core reads a place's materials through the store seam by their digest, and keeps them in memory while flume host runs, since they never change.

Alternatives: a new state type shaped like the tables. The core's 29,000 lines read `HeldState`, and a new type would change every read for no gain in meaning. The fold in `flume-events`, as `Places` was. `flume-events` cannot name `HeldState`, which `flume-seams` holds and which needs the seams' types.

### 2. Materials: what an event names by its digest

A material is content of a place that the store does not hold (`a-tools-store-holds-no-repository-content`). It is a file in the place's own folder, `materials/<sha256>`, its bytes the material's JSON, written beside and renamed over, readable by the host's user alone. It is written whole before the event that names it is committed, and never changed. Writing it again is the same act. A material that no committed event names is left in a folder that the place's tidy removes, or, for a launch refused before its request was committed, removed by that refusal.

The launch's material holds what `Materials` holds. A statechart session's declaration, with its prompt, is a material of its own. A readiness step's output and a start's settings file stay files of the place's folder, as they are today. A person's words, such as an answer, a message or a stop-short's words, are inline in their event (`an-event-holds-its-text-inline-and-erasing-a-customer-deletes-all-their-stores`). A repository is named by its `owner/name`, or by its id (`repository_id` of its common git directory) where it has no origin. A location is named by the SHA-256 of its path, so flume host finds the live place at a location by a query of its tables.

The place's own folder is `places/<id>/` under the host's state directory, by the place's id in the store, the trace's id. A later launch at a tidied place's location has a new trace, so a new folder. Agents learn the folder from their start, as they do today.

Alternatives: the content inline in its event. It would put a repository's kinds and an agent's settings into a store that syncs. Client-only events of LiveStore, which never sync. weir's check refuses a key at an event's root that would mark one, so it needs a change to weir's format first, and the family's rule is that the format is weir's.

### 3. Version 1's events

Every event of a place carries `place`, its id of 32 hexadecimal digits, `lease`, the launch and the lease's number or null, and `at`, when it happened in RFC 3339 in UTC. Every one needs `fw.host.report`. `LaunchOffered`, `LeaseTaken`, `LiveControlAsked` and `LiveControlAnswered` stay as they are, and `LaunchDeclined` joins them, so version 1 holds a decline before the cloud's planning change marks it spoken (`a-launch-is-offered-only-to-hosts-that-can-take-it`). This change adds its schema and its generated Rust alone; flume's later step that takes launches from the cloud's offer commits it. `PlaceLaunched`, `PlacePhaseChanged`, `StageChanged`, `QuestionAsked` and `QuestionAnswered` go: a phase, a stage's state and a question are what the events below give. `PlaceRemoved` and `EndRecorded` stay, with the meaning below.

| Group | Events | Committed when |
|---|---|---|
| Requests | `LaunchAsked`, `RetryAsked`, `StopAsked`, `FinishAsked`, `DropAsked`, `DoneAsked`, `HibernateAsked`, `ResumeAsked`, `TidyAsked`, `AnswerGiven`, `MessageAsked`, `HoldAsked`, `PriorityAsked`, `NeedsSaid` | A caller or an agent asked, and a transition takes it. Each carries the request's id. |
| Side effects | `EffectBegun` | The machine decides to run a side effect. Its `effect` names its key, `<act>/<n>`, and its act, a `oneOf` tagged by `act`: `make`, `ready`, `start`, `close`, `hand`, `submit`, `confirm`, `launch-fix`, `show`, `open-branch`, `close-branch` and `tidy`, each with what it acts on. A `hand` names the words, when they were given, its bound, whether the agent's profile takes them, and the answer it records where it answers a stop-short. |
| Outcomes | `PlaceMade`, `ReadinessRan`, `AgentStarted`, `AgentNotOpened`, `AgentClosed`, `WordsHanded`, `Submitted`, `OutcomeConfirmed`, `FixLaunched`, `FixRefused`, `CluesShown`, `BranchOpened`, `BranchClosed`, `PlaceTidied`, `PlaceRemoved`, `EffectFailed` | A side effect ended. Each names its effect's key. `EffectFailed` carries its words. `MessageUntaken` is a step of a `hand` that leaves it open. |
| Launches | `LaunchDeclined` | A host saw an offer of a launch that it cannot take. It names the launch, the lease's number, the host by the id that `LeaseTaken` names, the first thing the host lacks, its repository, the kind's version or what the repository declares to make ready, each with its name, and when. It needs `fw.host.report`. Planning raises the launch as uncovered from it, naming the lack and the host. |
| Decisions and readings | `AccountMoved`, `AgentAnswered`, `AgentAsking`, `AgentDialog`, `AgentGone`, `AgentHibernated`, `AgentHibernating`, `AgentLost`, `AgentNeverBegun`, `AgentPastLimit`, `AgentQuiet`, `AgentReady`, `AnswerClaimLet`, `AnswerClaimed`, `AnswerTaken`, `ChartTicked`, `ChartWordsRead`, `CheckoutsMoved`, `EndRecorded`, `FailureRead`, `FixEnded`, `ForecastRead`, `HandingMarked`, `HeadMoved`, `HibernationRefused`, `HibernationStopped`, `HoldLifted`, `LandingRefused`, `LandingRetaken`, `MessageOffered`, `MessageTaken`, `MessageTakenBack`, `PlaceGone`, `PlaceKept`, `PlaceStalled`, `PromptReceived`, `PromptSent`, `RoleUnwoken`, `RoomAwaited`, `RoomCarryCleared`, `RoomRead`, `SentBack`, `SessionEnded`, `SessionLeftInPane`, `SessionLetGo`, `StageEndRead`, `StageEnded`, `StageOnHold`, `StageRequeued`, `StageStopped`, `StageStuck`, `StagesUnreached`, `StartRefused`, `StartUncarried`, `StartUnsettled`, `SubmissionDecided`, `SubmissionDue`, `SubmissionRead`, `SubmissionTaken`, `SubmissionUnread`, `SubmissionWaits`, `TidiedPending`, `TraceEnded`, `WaitEnded`, `WaitMarked`, `WaitOpened`, `WaitingRead`, `WorkOver` | The machine decided a step of the place, or flume read something of the world that changes it. |

Each event holds only its own facts: what was asked, what began, what an effect gave, or what flume read, with a material's digest in place of each part of decision 2. No event holds the place's state whole, or a part of it that its act did not decide; a whole value that its act made, such as a start begun with its start or an end recorded with its end, is one fact (`each-event-of-a-place-holds-its-own-facts`). A settle's watch of an agent commits each fact that moved as an event of its own, read from what the agent said against what the place holds: `AgentAsking`, `HeadMoved`, `AgentQuiet`, `AgentPastLimit` and `StageStuck`. `RoomRead` holds what a live read said of the session that holds a stage's wait for room, and `CheckoutsMoved` each checkout's move by its folder; no event is made by changing a copy of the place's state and comparing it. `EndRecorded` is every end, of a stage, a submission, a stall or the work, by its key, with what flume read of it; a stage's end is the end of its start. A stop-short that needs an answer is a question by its end's key, and a statechart decision by its id, as status gives them. `AnswerGiven` is the answer flume took for either. An answer to an agent kept open is claimed on its stop-short by `AnswerClaimed` before its `hand` begins; the hand's conclusion records it with `AnswerTaken`, or lets the claim go with `AnswerClaimLet`. A settle is no request: it commits only what it reads and the side effects it begins.

Each event's file gives at least one example, and `shared.schema.json` gives the place's id, a time, a lease, a digest of 64 hexadecimal digits, a request's id, an effect's key, a repository by `owner/name` or id, a stage's state in status's words and why work is over.

Every field of version 1 has a closed schema. Five of flume's own enums are written in a form of version 1's own: the merge queue's verdict and forecast, why a fix was launched, why work is over in an end, and why a place is kept. Each is an object whose field `is` names what it is beside the facts it holds: a `oneOf` tagged by `is` where each of its kinds holds a fact, and one object with `is` and each kind's facts beside it where a kind holds none, since weir's generator writes no type for a kind that holds only its tag. A place's event is made in that form from flume's types by `flume_seams::forms`, and meaning reads it back, so status and the other answers keep the form they give today (`version-one-writes-flumes-own-enums-by-their-name-in-is`). The files a conflict contests and what a kept place's checkouts hold are materials, so no event holds a path (`a-tools-store-holds-no-repository-content`).

Alternatives: one generic event for requests, one for outcomes and one for readings, each a `oneOf`. It reads less well to the cloud, whose console names an event by what happened, and it gives one permission to what a planner and a host write. One event for each field that changes, which is the compare step's grain and says no act.

### 4. The machine, in `flume-core`

`crates/flume-core/src/machine/` holds the machine. It is synchronous and reads no seam itself:

- `Request`: one variant for each request, with the id and the words of its command.
- `decide(state, request, readings) -> Result<Decided, Refused>`: the guards, and the request's event, from the place's state, the request and what its act read of the world: the host's clock, how many places stand on a base place's branch, and, for a stop-short, what was read of its agent. A hold, a priority, a decision's answer, a stop-short and a launch are decided so too, and their acts commit the event the machine gives. A request that no transition of the state takes is refused, naming the state, with no event. A request whose transition the state already took, or whose id the state already holds, answers as the first did, with no event. The request's event is carried by its act's first commit of the place, after the act's own guards, or committed alone once the act took it with nothing committed; so a request its act refuses commits nothing, and a refused commit that carried it ends its act.
- `react(state, readings, now) -> Reaction`: the reaction to a state and to what a settle read of the world. It gives the readings' events and the `EffectBegun` of each side effect that the state calls for and that is not open.
- `Effect` and `Engine::run_effect(place, key) -> Outcome`: one side effect, through its seam, giving its outcome events, or `EffectFailed` with its words. It commits nothing.
- `answer(state, request) -> Option<Answer>`: the answer of a request once its state stands, as the command gives it today: a launch once its first stage started, queued or held, or its make failed; a retry once its agent started or its start failed; a stop once its agent closed; an answer, a message and a hold once taken. An act whose answer waits on a side effect it began, such as a message's `hand`, answers `Awaiting` with the effect's key and bound, and `Engine::awaited` gives its answer once the effect has ended: refused in its failure's words, or the place's status.
- The reactions read from the next state alone, never from a state read and a state changed: an end the state shows that its ends do not hold, the move a waiting place waits on, a wait opened or ended, and a trace's end. Each is committed with the facts that call for it.

The guards and side effects are the acts of today, cut where they wrote: the refusals at the head of each act are the guards, each write between two side effects is the event of a decision or of an outcome, and each side effect is an effect. A state's transitions are those of `Phase`, `StageState` and the submission's states as the core has them. The engine's step functions are `Engine::ask(place, request)` (decide, then commit), `Engine::react(place)` (read the world, decide, commit, give the effects to run) and `Engine::conclude(place, outcome)` (decide the outcome against the state, then commit). Each commits through the drive store seam.

Alternatives: the machine as a table of states and transitions read at run time, as xstate's config is. flume's states are few and its guards read much of the state, so Rust's `match` says them better, and the compiler checks each case. A machine for each stage beside one for the place. A stage's state reads the place's, so two machines would ask each other.

### 5. A side effect runs once, under its lease

`EffectBegun` names the effect's key and the place's lease. The machine never begins an effect whose key is open. Its outcome names the same key, and `conclude` refuses an outcome for a key that is not open, so an outcome is committed once. After a restart, flume host's start wakes each place with an effect open, and `react` runs each again. A tidy commits as it runs, so `react` runs it again itself, in the place's task; it gives every other to run beside the task. Each effect is safe to repeat (`every-act-of-flume-is-safe-to-repeat`):

| Effect | Run again, it takes what its first run did by |
|---|---|
| `make` | the place seam's make, which finds the worktree on its branch at the location, or a standing role's checkouts standing; then the readiness and the first stage follow, as at the launch |
| `start` | the terminal's agent under the start's identity, which it takes as started before it opens one |
| `ready` | the place seam's readiness, run again |
| `close` | the terminal, which takes an agent it reads gone as closed |
| `hand` | the words' receipt read from the agent before they are sent again; where the agent's profile takes them, the take read from the place's state |
| `submit` | the merge queue's submit by name, which gives the submission standing |
| `confirm` | the merge queue's own record of what it took |
| `launch-fix` | the place at the fix's location, taken as launched |
| `show` | the clues shown again |
| `open-branch` | the merge queue's open; where it refuses since the branch stands, that branch at its head taken as made |
| `close-branch` | the merge queue's close, which takes a branch that is gone as closed |
| `tidy` | each step of the place seam, which finds what is already gone |

A place being made whose make, branch's open or undo's close of its branch is open is run again, never undone; only a launch whose command died before any of them began is undone. An effect whose outcome the store refused stays open, and the act that ran it is answered with the store's words. A tidy begins before its first step, and a place is tidied only once no other effect of it is open, so no effect is left with no outcome.

An effect runs only while the host holds the place's lease. A local launch has none, and its places are the host's alone. A merge queue's outcome is confirmed by the effect `confirm`, which the machine begins once the events of the outcome's act are committed (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

### 6. The engine over the drive store

`Engine` holds the drive store beside the store seam, and reads every place through it: `held(place)` is the drive store's state of the place, by the id that the location's digest finds. `Engine::create`, `Engine::update`, `Engine::remove_held`, `Step`, `TRIES`, `stamp` and `refresh_waiting` go. Every act reads the state, decides, and commits through `ask`, `react` and `conclude`. Status and the list read each place's state from the drive store, and each live fact where it lives, as they do today (`status-reads-each-fact-where-it-lives-and-changes-nothing`).

Telemetry's signals come from each commit: `signals_between(before, after)` reads the state before the commit and the state its events give, and changes neither. Every span id that it names is in an event, `AgentStarted`'s start span and `WaitOpened`'s span, made by the machine from the host's secret before the commit, so no signal names an id that no event holds. flume host is the one process that sends, chosen from the managed layer's table and its own environment; it holds an act's signals apart and sends them once the command has its answer, and sends nothing while an act's answer is not yet written (`flumes-telemetry-goes-only-where-the-hosts-managed-layer-says`).

### 7. flume host: one task for each place

flume host opens the drive store at its start, and refuses to run, naming the store's folder, where it does not open. It keeps one task for each place with an `mpsc` inbox and a child of its root token, the actor pattern of `a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`. The place's task takes, in turn:

- a request from a command, which it runs by `ask`, then answers once `answer` gives one;
- a change of the place's tables, from the store's subscription, which it runs by `react`;
- an outcome of an effect, which it runs by `conclude`.

Each runs as one core call on the blocking pool. Each effect that `react` gives runs as a child task tracked by flume host's tracker, its core call `run_effect` on the blocking pool, and its outcome comes back to the place's inbox. So the place's task is free to decide a stop while its readiness runs, and the place's events are decided one at a time (`flume-host-decides-each-places-events-in-turn`). A launch and a retry begin their readiness with what follows it, and answer `Awaiting` it; its conclusion, in the task, starts the stage, or a statechart place's first tick, unless a stop, a hold or another start reached the stage meanwhile (`a-readiness-runs-beside-its-places-task`). flume host reads an awaited answer in the place's task every half second, so it reads a conclusion and what follows it whole. A make, a branch's open, a submit, a fix's launch, a show, a confirm and an undo's close of a branch run beside the task too: the act begins each and hands it to the engine's effects seam, and its conclusion goes on with what follows it, a make's with the readiness or a standing role's first stage, a submit's with the outcome the merge queue decided at once; flume host answers the act's command once each effect it began has ended. A start, an agent's close and a tidy run within the act, in the task. Where an act of one place would commit to another, it sends that work to the other place's task: a make, a start's open, a claim of the room a settle frees, a session read again, a fix's end written onto its base place, and a role's run resumed by a delivery. A settle claims room for its own place's stages alone, counts each other place's that the queue reaches as taking its room, and sends that place a start of what waits there. Where the host's watch has lapsed, an act sends each pending place a settle, and each unread place its wake step, in that place's own task, and settles no other place from its own; a round's end does the same. A wait runs beside every task, settles nothing and commits nothing, whether or not a caller keeps watch. Each item of a task holds the host's turn while its call runs, and an act that makes another place lets go of it while it waits on the make in that place's task, which takes a turn of its own, so no writer queued between them makes either wait on the other. A stop ends each task's item at once and each effect's task with it; flume host then waits at most five seconds for the blocking calls they leave, which a restart runs again. A launch's place has no task until its request: the launch is decided in a task for the new id. The watch's settles send each pending place a settle, and a settle of the host sends each place one.

The store's subscription is the profile's: `subscribe_stream` over a query of the places' change counters, which gives the id of each place whose tables changed, whoever committed. A commit of flume host's own wakes its place as one from elsewhere does, so the machine has one way in. The subscription tells only of the changes after it, so flume host, as it starts, wakes the task of each place with an effect open, whose reaction runs each again. A reaction drives no merge queue a round: the watch's rounds and a caller's settle do, once each for each queue, however many of its places settle.

No act waits in the place's task on an agent's hook (`each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`). Words handed to an agent are the effect `hand`, which runs beside the task; flume host answers the act's command once the effect has ended, reading the store in the place's task. A settle sends a start's prompt and reads its receipt at the settle after it. An agent's acks and its hooks run beside its place's task, reading or writing the agent's record alone, but for the deliver part's take, which commits the place's events and runs in the task; after an ack, and after a hook that changed what the place's settle reads, a mark that its agent asks a person, that mark cleared, a refusal, a failed turn or the session's end, flume host wakes the task, which reads what the agent did; a tool's use that clears no mark wakes nothing. A hook waits at most 15 seconds for its answer, under the 20 its plugin gives it. A stop-short whose answer is still being handed has that hand concluded first, so it waits on nothing.

A round of settles, the watch's or a caller's watch or a settle of every place, begins alone on the host, which writes the watch and picks its places; each place's settle runs in that place's task, all at once; and the round ends alone on the host.

Alternatives: one task for the host, which would hold every place behind the slowest effect. Effects run inside the place's task, which would hold a stop behind a readiness that runs for minutes.

### 8. Each command asks flume host

flume host's socket takes `{"ask":"act","request":"<id>","folder":"<path>","env":{...},"act":<the command>}`. The command's act is the `Command` that clap parsed, which derives `Serialize` and `Deserialize`, and `env` holds only the variables that the command reads, such as an agent's identity and secret for `flume needs`. A hook's `env` holds its whole environment: the start check compares each variable its start's record names, which the hook cannot read, and flume host reads no other of them. The command makes the request's id, 32 hexadecimal digits from the system's random source. flume host builds the request, sends it to the place's task, and answers one `{"document": <answer>}` line once the act's answer stands, then closes the connection. Status, the list, `prompt` and `store` are asks of their own, as `status` and `store` are today.

Where no flume host answers on the socket, the command reads `[host] managed` of the host's settings alone, as a command of sluice reads `[daemon] managed` (`the-service-manager-starts-each-resident`; sluice's `host_process/client.rs`, whose start this follows: the start lock, the bounded wait, and the resident in a session of its own). Where it is `true`, the host's service manager keeps flume host: the command refuses, naming the socket and the service manager, and commits nothing, acts on nothing and starts no process. Its exit is the one `flume status` gives for the same refusal. On a bare install the command starts its own executable's `flume host` under `host.start.lock` in flume's state folder, in a session of its own, working in `/`, its output in `host.log` there and the previous start's kept as `host.log.1`, with the host's own environment: the login names, `PATH`, the locale, the XDG folders, the agent that holds the user's keys, git's settings, OpenTelemetry's variables and `FLUME_USER_SCRATCH`, and nothing that names the caller's place, agent or terminal. Two commands at once take the lock in turn, so the second finds the first's flume host answering. The two tools differ in two ways. The command that starts flume host keeps the log of the start before, since flume host writes its output to that log and holds no log of its own; sluice's resident turns its own log over. And a refusal where the service manager keeps flume host names the socket and the service manager, not a log: the service manager keeps flume host's output where its own unit says, which flume does not read. The command waits at most 30 seconds for it to answer, since flume host opens its store before it binds its socket, and otherwise refuses naming the log. flume's modules set `[host] managed` where they run `flume-host`. A hook, `flume hook`, `flume ack started`, `flume ack received` and `flume settle --on-quiet`, exits 0 instead, says on its error stream that flume host did not answer, and does nothing. flume host reads that agent where it lives at its next settle. Where the connection ends before the answer, the command says that it does not know whether flume host took the request, and that `flume status` gives the place. `flume wait` holds its connection while flume host waits on the place's end, and `flume relay` asks flume host for the place's terminal and relays a person's input itself. `flume kinds lock` reads no place, and runs in its own process.

The commands' tests start a scratch host's flume host for every command that asks it, as they do today for `status` and `store` (`asks_status`).

Alternatives: each command commits its request on the socket and acts itself. Two processes would then act on one place. Every command refuses where none answers. A bare install would then do nothing until a person ran `flume host`, which `the-service-manager-starts-each-resident` turns down. A variable of the command's environment says whether the service manager keeps flume host. Each caller would have to set it, and the host's settings already say how the host runs. The command keeps its request in a file for flume host to read later. A caller would read success where nothing acted, and a file would be a second record of the place.

### 9. The profile's tables, and a place's events in order

The LiveStore profile's tables hold a place's whole state: `places`, `stages`, `ends`, `effects` and `requests`, each row keyed by the place and the part's key, and `changes`, each place's count of changes, which the store's subscription reads. A part that events set whole is one JSON column of its row: a place's record, phase, readiness, submission, holds, waits, fixes, forecast, trace, moves, failures and its statechart's state are columns of `places`, and a stage, with its start, is one JSON column of its row of `stages`. A table `events` holds each event of a place, its sequence number from `ctx.event`, its name and its JSON, so the profile gives a place's events in the order committed. Each materializer is a pure function of its event. A place's removal deletes its rows from every table but `events`. `offers`, `leases` and `controls` stay.

The profile reads a place's rows back into `HeldState`. The conformance scenarios hold the profile's state of each place equal to `HeldState::of` its events, after each event of a script that holds the examples of every event of a place in an order the machine makes them. The fake drive store gives each place by `HeldState::of` over its events in memory, and holds each event to its JSON Schema, as it does today.

The drive store seam becomes: `id`, `commit(&[Event])`, `place(&str) -> Result<Option<HeldState>>`, `places() -> Result<Vec<HeldState>>`, the live places in order of id, `at(location_digest) -> Result<Option<String>>`, the live place at a location, and `events(&str) -> Result<Vec<Event>>`. `flume-events`' `Places` and `PlaceFacts` go.

### 10. The store seam narrows to folders, materials and the host's documents

The store seam's `read`, `read_every`, `write` and `Versioned` of a place go. It keeps `folder`, `made` and `write_file` of a place's own folder, now by the place's id in the store, and the host's documents. It gains `write_material(place, bytes) -> digest` and `material(place, digest) -> Option<bytes>`. The state folder profile keeps no `places/*.json`, and removes the place's folder at its tidy. The fake store loses its documents of places and its scripts of a moved document and a refused write. The fake drive store gains a refusal of every commit that holds an event of a told place.

### 11. A statechart place's tick is an event

A settle of a statechart place ticks its engine once, as today, and commits `ChartTicked` with the engine's state of the statechart, its decisions standing, whether it is over and its words. Each effect that the tick planned is an `EffectBegun`, and each session that a stage records is `ChartSessionsRecorded`, with each session's declaration as a material. An answer given to a decision is `AnswerGiven`, and the engine applies it once at the next tick. flume moves no region (`flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition`).

### 12. What goes with the compare step

`Engine::keep_drive`, `Kept`, `events_between`, `launch_of`, `takes_back`, `facts_between`, `facts_of_held`, `held_places`, `phase_rank`, `facts_of_status` and `agreeing` go from `crates/flume-core/src/drive.rs`, which keeps `LOCAL_DRIVE`, `STORE`, `drive_of`, `store_id_of` and `store_id`. flume host's runs of the compare step go: at its start, after each settle, at each event of its state folder, and at each `store` ask. Their tests go: `crates/flume-core/src/tests/drive.rs`'s cases of the events between, the suite's `engine/drive_store.rs` scenarios of a store brought into line and of status agreeing, `tests/engine.rs`'s `the_drive_store_agrees_with_status`, and the walkthrough `a_fixs_store_agrees_with_status_as_it_lands`. The store seam's scenarios of a place's document, `engine/held_state.rs`'s scenarios of a refused write and a second first write, and `store_state_dir.rs`'s tests of a place's document go with the held-state documents.

### 13. Where each behaviour is proven

- The fold, as units in `flume-seams`: each event's meaning.
- The machine, as units in `flume-core`: each guard's refusal and repeat, each reaction's effects, each outcome's conclusion, and each answer.
- The engine over the fakes, in the conformance suite: every engine scenario of today, the world driving `ask`, `react`, `run_effect` and `conclude` in one thread as flume host drives them in tasks, and new scenarios for each requirement of `place-machine`. `tests/engine.rs` gives each module of scenarios a test of its own, so a task names the module that it changes.
- The drive store scenarios, over the fake and over the profile.
- flume host's tasks, as units of the resident on a runtime of one thread with its clock paused.
- The binary: `act` asks and their refusals in `crates/flume/tests/commands.rs`, and the walkthrough `a_fixs_events_are_in_the_order_flume_made_them` in the tools layer.

## Risks / Trade-offs

- [The change touches every act of the core, about 85 write sites in 23 modules.] → Each act's guards, its decisions and its effects are cut where it wrote, so its logic moves and does not change. The engine's scenarios of today stay, and pass over the store.
- [The tables and the fold are two meanings of one event.] → The conformance scenarios hold the profile's state equal to the fold's after each event of every kind, as they held `Places` before.
- [A place's whole state in tables is many materializers.] → A part that one event sets whole is one JSON column, so most materializers are one upsert.
- [An effect run again after a restart may act twice in the world.] → Each effect is safe to repeat by what it finds first (decision 5), and the scenarios run each effect twice.
- [A command now needs flume host.] → On a bare install the first command starts it. Where the host's settings say the service manager keeps flume host, a command that finds none refuses and names the service manager, so a stopped service is seen, never worked around.
- [A flume host that a command started runs past that command.] → It is the host's one resident, as the service manager's would be, and `the-service-manager-starts-each-resident` has the first command start it on a bare install. The service manager ends it on a host it keeps.
- [A hook that cannot reach flume host loses its report.] → flume host reads the agent where it lives at its next settle, as it reads an agent after a restart.
- [Materials in the place's folder are a second place for a place's content.] → They never change and are named by digest, so they hold no state that the events do not give, and the folder goes with the place.
- [Version 1 changes after a store on a host holds its old events.] → The Migration Plan starts each host's store anew. Nothing synced, and no reader pins version 1.

## Migration Plan

No code moves a host's documents. On each host that runs flume, once, an agent of the ops role does this when the change lands, by a program that it writes for the host and does not commit:

1. It stops flume host through the service manager, and installs the flume that holds this change.
2. It moves `stores/flume_local/` aside to `stores/flume_local@<at>`, since its events are the compare step's and of the old shapes. It deletes nothing.
3. For each place's document in `places/`, live or tidied with an end pending, it writes the place's materials into `places/<trace id>/materials/`, moves the place's own folder to `places/<trace id>/`, and commits to a fresh `flume_local`, through LiveStore's Rust client and flume-events at the installed revision, the events that give the document's state: its `LaunchAsked`, then the events of its making, its stages and starts, its submission, its holds and waits, its ends and their deliveries, its fixes and its statechart, each `at` the time the document gives. It holds `HeldState::of` those events equal to the document's state, but the parts that decision 2 moves.
4. It starts flume host, and holds `flume status --json` equal to the answer it read before step 1, place by place.
5. It then removes each document of `places/`, and leaves `stores/flume_local@<at>/` for the person to remove.

Rolling back: stop flume host, put back the documents and `stores/flume_local@<at>/`, and install the flume before this change. The documents go only after step 4 holds.
