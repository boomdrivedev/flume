## ADDED Requirements

### Requirement: A store that does not speak version 3 is given no event of it

flume SHALL commit an event of version 3 only to a store that speaks version 3, as the drive store seam says. To a store that does not, a launch SHALL commit `v1.PlaceLaunched`, and a change of priority and a wait for room SHALL commit nothing (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`, `weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store`).

#### Scenario: A store that speaks versions 1 and 2

- **WHEN** over the fakes, on a host of one agent whose fake drive store speaks versions 1 and 2, a fix runs, a second fix is launched and its code stage waits for room, a caller raises the second fix's priority, and the first fix lands so the second's code stage starts
- **THEN** the fake drive store's log holds `v1.PlaceLaunched` of each fix and no event of version 3, the fake refused no commit, and the second's code stage runs

### Requirement: A launch holds its place's stream and priority where its store speaks version 3

Where the place's store speaks version 3, a launch SHALL commit `v3.PlaceLaunched`, holding the place's stream and its priority as the launch fixes them, whoever launched it: planning's offer, a caller on the host or a role's run (`flumes-store-records-each-wait-for-room-and-each-priority`).

#### Scenario: A caller's launch and a role's run

- **WHEN** over the fakes, the fake drive store speaking versions 1, 2 and 3, a fix is launched in the stream `work` at priority 5, and a standing role's run is woken
- **THEN** the fake drive store's log holds the commit of `v3.PlaceLaunched` of each before the fake store's first write of its place, and the store gives the fix the stream `work` and the priority 5, and the role's run the stream and priority that status gives it

### Requirement: A change of priority is committed before it is written

Where the place's store speaks version 3, a caller's change of a live place's priority SHALL commit `PlacePriorityChanged`, with the new priority and the time flume took it, before flume writes it. Where the store refuses, flume SHALL write nothing and refuse the change with the store's words. A priority equal to the place's SHALL commit nothing (`an-act-is-done-only-after-its-event-is-committed`).

#### Scenario: A priority raised

- **WHEN** over the fakes, the fake drive store speaking versions 1, 2 and 3, a caller raises a live fix's priority from 0 to 7, and then sets it to 7 again
- **THEN** the fake drive store's log holds one commit of `PlacePriorityChanged` 7, before the fake store's write of the priority, and the store and status give the place the priority 7

#### Scenario: A priority the store refuses

- **WHEN** over the fakes, the fake drive store speaking versions 1, 2 and 3 and refusing every commit, a caller raises a live fix's priority from 0 to 7
- **THEN** the change is refused with the store's words, and status gives the place the priority 0

### Requirement: A wait for room begins in the store with the write that makes it

Where the place's store speaks version 3, a write that leaves a stage of a live or making place waiting for room, whose wait the store does not hold open, SHALL first commit `RoomWaitBegan`, with the stage and the time the stage came to wait (`flumes-store-records-each-wait-for-room-and-each-priority`).

#### Scenario: A stage that comes to wait

- **WHEN** over the fakes, on a host of one agent whose fake drive store speaks versions 1, 2 and 3, a fix runs and a second fix is launched
- **THEN** the fake drive store's log holds the commit of `RoomWaitBegan` of the second fix's code stage before the fake store's write of its wait, its time is the `since` that status gives the stage, and the store gives the stage's wait open

### Requirement: A wait for room ends in the store with the write that ends it

Where the store holds a stage's wait open, the write that leaves the stage waiting for room no more SHALL first commit `RoomWaitEnded`, with the stage and the write's time, whether the stage started, was held, its place's work is over, or it left the wait otherwise. A stage that waits again SHALL begin a new wait with its own time.

#### Scenario: A wait that ends in a start

- **WHEN** over the fakes, on a host of one agent whose fake drive store speaks versions 1, 2 and 3, a second fix's code stage waits for room, and the first fix lands
- **THEN** the fake drive store's log holds the commits of the second fix's `StageStarted` and of `RoomWaitEnded` of its code stage before the fake store's write of the start, and the store gives the stage's one wait ended

#### Scenario: A wait that ends in a hold, and a wait again

- **WHEN** over the fakes, on a full host whose fake drive store speaks versions 1, 2 and 3, a caller holds a code stage that waits for room, and then retries it, so it waits again
- **THEN** the store gives the stage two waits, the first ended at the hold's time, the second open, begun at the retry's time

#### Scenario: A wait that ends with its place

- **WHEN** over the fakes, on a full host whose fake drive store speaks versions 1, 2 and 3, a caller drops a fix whose code stage waits for room
- **THEN** the store gives the place ended `dropped` and the stage's wait ended

### Requirement: A wait the store does not take is not written

Where the store refuses the commit of a wait's begin or end, flume SHALL write nothing of that write, and the next settle SHALL read the wait again (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: A begin the store refuses

- **WHEN** over the fakes, on a host of one agent whose fake drive store speaks versions 1, 2 and 3 and refuses each commit that holds `v3.RoomWaitBegan`, a fix runs and a second fix is launched, and then a settle runs once the store takes those commits again
- **THEN** after the launch the store holds no wait of the second fix's code stage, and after the settle the store gives its wait open and status gives the stage waiting for room

### Requirement: A repeated wait or change of priority commits nothing

The store SHALL take `RoomWaitBegan` of a stage whose wait stands open, `RoomWaitEnded` of a stage with no wait open, and `PlacePriorityChanged` of the priority its place holds now as repeats, whatever their time, and SHALL commit nothing of them (`every-act-of-flume-is-safe-to-repeat`).

#### Scenario: Each committed twice

- **WHEN** the drive store scenario commits a place's `v3.PlaceLaunched` at priority 5, `RoomWaitBegan` of its code stage twice at two times, `RoomWaitEnded` of it twice, `PlacePriorityChanged` 5, and `PlacePriorityChanged` 7 twice
- **THEN** the store gives one wait of the code stage, begun at the first begin's time and ended at the first end's, and the place's priority 7, and its event log holds one `PlacePriorityChanged`

### Requirement: A wait or a change of priority out of turn is refused

A `RoomWaitBegan` of a place the store does not hold, or holds ended, and a `RoomWaitEnded` or `PlacePriorityChanged` of a place it does not hold, SHALL be refused, naming the place, and the store SHALL commit nothing of that batch.

#### Scenario: A wait of no place and of an ended place

- **WHEN** the drive store scenario commits `RoomWaitBegan` of a place the store does not hold, and then a batch of a launched place's `PlaceEnded` and `RoomWaitBegan`
- **THEN** each commit is refused, naming its place, and the store gives the launched place with no end and no wait

### Requirement: A place's end ends its open waits

A `PlaceEnded` SHALL end each wait of its place that the store holds open, at the end's time, so no wait outlives its place (`flumes-store-records-each-wait-for-room-and-each-priority`).

#### Scenario: Two waits and an end

- **WHEN** the drive store scenario commits a place's `v3.PlaceLaunched`, `RoomWaitBegan` of two stages, `RoomWaitEnded` of the first, and the place's `PlaceEnded`
- **THEN** the store gives the first wait ended at its own end's time and the second ended at the place's end's time

### Requirement: Status and the store agree on a place's stream, priority and waits

For every place whose document stands and whose launch the store holds in version 3, status and the store SHALL give the same stream, the same priority, and the same stages that wait for room now.

#### Scenario: Through a waiting place's life over the fakes

- **WHEN** over the fakes, on a host of one agent whose fake drive store speaks versions 1, 2 and 3, a second fix waits for room, a caller raises its priority, and the first fix lands so the second's code stage starts, the store brought into line after each step
- **THEN** after each step, status's places read for the store equal the fake store's places, their streams, priorities and open waits among them
