# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A launch holds its place's stream and priority where its store speaks version 3`
- TO: `### Requirement: A launch holds its place's stream and priority`

## REMOVED Requirements

### Requirement: A store that does not speak version 5 is given no decline

**Reason**: Its scenario names a store of versions 1, 2 and 4, which takes no launch and no run's start now.

**Migration**: `No decline is committed to a store without version 5` states it.

### Requirement: A store that does not speak version 4 is given no delivery event

**Reason**: Its scenario names a store of versions 1 and 2, which takes no launch and no run's start now.

**Migration**: `No delivery is recorded in a store without version 4` states it.

### Requirement: A store that does not speak version 3 is given no event of it

**Reason**: Every store that flume opens speaks each version of the pinned set, version 3 among them, so a launch, a change of priority and a wait for room have one form each.

**Migration**: None. `A launch holds its place's stream and priority` states the one form of a launch. A `v1.PlaceLaunched` that a store holds stays read, as drive-store-schema states.

## MODIFIED Requirements

### Requirement: A launch holds its place's stream and priority

A launch SHALL commit `v3.PlaceLaunched`, holding the place's stream and its priority as the launch fixes them, whoever launched it: planning's offer, a caller on the host or a role's run (`flumes-store-records-each-wait-for-room-and-each-priority`).

#### Scenario: A caller's launch and a role's run

- **WHEN** over the fakes, a fix is launched in the stream `work` at priority 5, and a standing role's run is woken
- **THEN** the fake drive store's log holds the commit of `v3.PlaceLaunched` of each before the fake store's first write of its place, and the store gives the fix the stream `work` and the priority 5, and the role's run the stream and priority that status gives it

### Requirement: A change of priority is committed before it is written

A caller's change of a live place's priority SHALL commit `PlacePriorityChanged`, with the new priority and the time flume took it, before flume writes it. Where the store refuses, flume SHALL write nothing and refuse the change with the store's words. A priority equal to the place's SHALL commit nothing (`an-act-is-done-only-after-its-event-is-committed`).

#### Scenario: A priority raised

- **WHEN** over the fakes, a caller raises a live fix's priority from 0 to 7, and then sets it to 7 again
- **THEN** the fake drive store's log holds one commit of `PlacePriorityChanged` 7, before the fake store's write of the priority, and the store and status give the place the priority 7

#### Scenario: A priority the store refuses

- **WHEN** over the fakes, the fake drive store refusing every commit, a caller raises a live fix's priority from 0 to 7
- **THEN** the change is refused with the store's words, and status gives the place the priority 0

### Requirement: A wait for room begins in the store with the write that makes it

A write that leaves a stage of a live or making place waiting for room, whose wait the store does not hold open, SHALL first commit `RoomWaitBegan`, with the stage and the time the stage came to wait (`flumes-store-records-each-wait-for-room-and-each-priority`).

#### Scenario: A stage that comes to wait

- **WHEN** over the fakes, on a host of one agent, a fix runs and a second fix is launched
- **THEN** the fake drive store's log holds the commit of `RoomWaitBegan` of the second fix's code stage before the fake store's write of its wait, its time is the `since` that status gives the stage, and the store gives the stage's wait open

### Requirement: A wait for room ends in the store with the write that ends it

Where the store holds a stage's wait open, the write that leaves the stage waiting for room no more SHALL first commit `RoomWaitEnded`, with the stage and the write's time, whether the stage started, was held, its place's work is over, or it left the wait otherwise. A stage that waits again SHALL begin a new wait with its own time.

#### Scenario: A wait that ends in a start

- **WHEN** over the fakes, on a host of one agent, a second fix's code stage waits for room, and the first fix lands
- **THEN** the fake drive store's log holds the commits of the second fix's `StageStarted` and of `RoomWaitEnded` of its code stage before the fake store's write of the start, and the store gives the stage's one wait ended

#### Scenario: A wait that ends in a hold, and a wait again

- **WHEN** over the fakes, on a full host, a caller holds a code stage that waits for room, and then retries it, so it waits again
- **THEN** the store gives the stage two waits, the first ended at the hold's time, the second open, begun at the retry's time

#### Scenario: A wait that ends with its place

- **WHEN** over the fakes, on a full host, a caller drops a fix whose code stage waits for room
- **THEN** the store gives the place ended `dropped` and the stage's wait ended

### Requirement: A wait the store does not take is not written

Where the store refuses the commit of a wait's begin or end, flume SHALL write nothing of that write, and the next settle SHALL read the wait again (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: A begin the store refuses

- **WHEN** over the fakes, on a host of one agent whose fake drive store refuses each commit that holds `v3.RoomWaitBegan`, a fix runs and a second fix is launched, and then a settle runs once the store takes those commits again
- **THEN** after the launch the store holds no wait of the second fix's code stage, and after the settle the store gives its wait open and status gives the stage waiting for room

### Requirement: A start the store refuses waits for the next settle

Where the store refuses a start's `StageStarted`, flume SHALL write no start and open nothing, SHALL answer the store's words, and SHALL write the stage waiting to start with its words kept, whichever act started it. The next settle SHALL start the stage (`an-act-is-done-only-after-its-event-is-committed`).

#### Scenario: A start the store refuses

- **WHEN** a retry starts a fix's held code stage over the fakes while the fake drive store refuses each commit of `StageStarted`, and then a settle runs once the store takes commits again
- **THEN** the retry answers the store's words, the fake terminal opens nothing, and the code stage waits to start; after the settle the fake terminal has opened its agent and the store holds the code stage's run 1

#### Scenario: A start the store refuses, whichever act started it

- **WHEN** over the fakes, while the fake drive store refuses each commit of `StageStarted`, a fix launches, a fix's failed submission starts its fix round, an end wakes a standing role, and a statechart kind launches its one session, and then a settle of each place runs once the store takes commits again
- **THEN** after each refusal the stage waits to start, current, with nothing opened; after the settle its agent has opened and the store holds its run, and the fix round's agent holds the merge queue's words

### Requirement: Status and the store agree on a place's stream, priority and waits

For every place whose document stands and whose launch the store holds in version 3, status and the store SHALL give the same stream, the stream of its newest move that a host answered done, else the one its launch fixed, the same priority, and the same stages that wait for room now (`flumes-store-records-each-wait-for-room-and-each-priority`).

#### Scenario: Through a waiting place's life over the fakes

- **WHEN** over the fakes, on a host of one agent, a second fix waits for room, a caller raises its priority, and the first fix lands so the second's code stage starts, the store brought into line after each step
- **THEN** after each step, status's places read for the store equal the fake store's places, their streams, priorities and open waits among them

#### Scenario: Through a move over the fakes

- **WHEN** the engine scenario `through_a_move_over_the_fakes`, on a host declaring `work` and `personal`, launches a fix in `work`, and a live control moves it to `personal`, the store brought into line after each step
- **THEN** after each step, status's places read for the store equal the fake store's places; after the move both give the fix the stream `personal`, and the store's launch of it keeps `work`

### Requirement: A store as the cloud speaks it is given each decline

flume host SHALL commit `v5.LaunchDeclined` for an open offer it cannot take to each store that speaks version 5, a store as the cloud speaks it among them, once for each lack of each lease (`a-host-declines-an-offer-once-for-each-lack-it-names`, `a-launch-is-offered-only-to-hosts-that-can-take-it`).

#### Scenario: A store of the versions the cloud speaks

- **WHEN** the engine scenario `a_store_as_the_cloud_speaks_it_is_given_a_decline` opens the fake drive store as it stands, brings an offer of a repository the fake host has no clone of, and flume host decides the store's offers twice
- **THEN** the store holds one decline of the offer's lease, naming the host and `repository`, and holds no take

### Requirement: A retry ends a wait before its fresh run

Where the store holds a stage's wait open, a retry of the stage SHALL commit `RoomWaitEnded` of that wait, at the retry's time, before its fresh run's `StageStarted` or `RoomWaitBegan` (`each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one`).

#### Scenario: A retry that ends a wait

- **WHEN** over the fakes, on a full host, a caller retries a code stage that waits for room with words, then again with other words, and the first fix lands
- **THEN** the store gives the stage three waits, the first ended at the first retry, the second begun then and ended at the second, the third begun at the second retry; each `RoomWaitEnded` is committed before the next `RoomWaitBegan`, the two retries' ends before the stage's `StageStarted`; and one agent opens, given the second retry's words and not the first's

## ADDED Requirements

### Requirement: No decline is committed to a store without version 5

flume SHALL commit no `v5.LaunchDeclined` to a store that does not speak version 5, and SHALL take and launch the offers of that store all the same (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`).

#### Scenario: A store of every version but 5

- **WHEN** the engine scenario `a_store_of_no_version_five_is_given_no_decline` opens the fake drive store speaking every version but 5, brings an offer of a repository the fake host has no clone of and one of a repository it has a clone of, and flume host decides the store's offers
- **THEN** the store holds no decline, and holds the host's take of the second offer

### Requirement: No delivery is recorded in a store without version 4

flume SHALL commit an event of version 4 only to a store that speaks version 4, as the drive store seam says. For a store that does not, flume SHALL record no delivery, hand-over or confirm, and its ends SHALL read owed with no key (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`, `weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store`).

#### Scenario: A store that speaks every version but 4

- **WHEN** over the fakes, a fix for `ops` whose fake drive store speaks every version but 4 delivers its code end, with `ops` waiting
- **THEN** the fake drive store's log holds the run's `StageEnded` and no event of version 4, the fake refused no commit, no notice goes to `ops`, and status gives the end owed to `ops` with no key

### Requirement: A run's start says whether it runs an agent

A start of a stage's run SHALL commit `v8.StageStarted`, whose `runs` SHALL be `command` where the stage runs its kind's command and `agent` otherwise. Every store that flume opens SHALL be given that one form.

#### Scenario: An agent's run

- **WHEN** the drive store scenario `a run's start says it runs an agent` launches a fix over the fakes
- **THEN** the fake drive store's log holds one `v8.StageStarted` of the code stage, whose `runs` is `agent`, and no `v1.StageStarted`

#### Scenario: A command's run

- **WHEN** the command stages scenario `a command's start says it runs a command` launches a place whose first stage runs a command and whose second runs an agent, and the command exits 0
- **THEN** the log holds the first stage's `v8.StageStarted` whose `runs` is `command`, and the second's whose `runs` is `agent`

### Requirement: A launch refused before its place holds its stream and priority

Where flume refuses a launch from an offer it took before the launch's place is committed, the `v3.PlaceLaunched` it commits with the place's end SHALL hold the offer's priority and the stream that the launch would have asked: the offer's, else the one the host's configuration gives its repository and kind, else the drive's own, else `default`.

#### Scenario: A refused take of an offer that names a stream, and of one that names none

- **WHEN** the launch offers scenario `a_launch_refused_after_its_take_ends_refused` refuses the taken launch of an offer naming the stream `work` at priority 4, and of an offer naming no stream in a drive whose stream is `atlas`
- **THEN** the store gives each place ended `refused`, the first launched in `work` at 4, the second in `atlas` at the offer's priority

### Requirement: A start whose wait the store refuses too starts at the next settle

Where the store refuses a start's `StageStarted` and then the begin of the stage's wait, flume SHALL write no wait and open nothing, and SHALL answer the store's words, whichever act started the stage. The next settle SHALL start the stage (`a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it`).

#### Scenario: A start whose wait the store refuses too

- **WHEN** over the fakes, while the fake drive store refuses each commit of `StageStarted` and of `RoomWaitBegan`, a retry starts a fix's held code stage, a fix's failed submission starts its fix round, and a statechart kind launches its one session, and then a settle of each place runs once the store takes commits again
- **THEN** after each refusal nothing opened, the stage stands not reached and the store holds no wait of it, and the retry answers the store's words; after the settle its agent has opened and the store holds its run, and the fix round's agent holds the merge queue's words
