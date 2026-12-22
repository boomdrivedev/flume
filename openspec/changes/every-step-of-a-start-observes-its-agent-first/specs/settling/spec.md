## RENAMED Requirements

- FROM: `### Requirement: flume host arms every live start's watch when it starts`
- TO: `### Requirement: flume host observes every live start before it watches for anything else`

## MODIFIED Requirements

### Requirement: flume host observes every live start before it watches for anything else

When flume host starts, after a reboot too, it SHALL open its stores and bind its socket, then observe every live start of every place: a start whose agent exited SHALL close as it stood by its stage's own step, freeing its room; one observed unknown SHALL hold its room, said once; a living one SHALL have its watch armed. The stages waiting for room SHALL start next, and only then its claims, subscription, keepers and settles (`every-step-of-a-start-reads-whether-its-agent-lives-first`).

#### Scenario: A restart after a reboot

- **WHEN** the unit test `flume_host_observes_every_live_start_before_it_watches` starts the resident over a core holding two begun starts, one whose fake terminal agent ended while flume host was down and one that still runs, and a fake merge queue whose subscription logs its hold
- **THEN** the core's log holds the host start's observation of both starts before the subscription's hold and before the first settle, the host start closes the first start lost and leaves the second begun, and flume host says once how many live starts it observed and closed

#### Scenario: The host start frees room for what waits

- **WHEN** the unit test `the_host_start_closes_each_exited_start_and_starts_what_waits` builds a core over a host of two agents holding a fix whose code start was starting when the host stopped, its fake terminal agent gone, a fix whose watch's sender is out of reach, and a third fix waiting for room behind them, and runs the host start alone, with no settle
- **THEN** the first fix's code reads never begun with its room free, the waiting fix's code has started, the second fix's start is written unknown with one record in its place's trace, and nothing was stopped

### Requirement: A watch reads only the places where something is pending

A watch's settle, and the settle an acting command or a wait runs first
where none keeps watch, SHALL read only the places where something is
pending, read from each place's held state, the host's deliveries and
the clock alone, and SHALL read nothing of a place that waits only on
an answer, its caller's word or a drop and holds no room. A start that
holds room, in any state, SHALL make its place pending whatever the
place waits on (119, 208, 225; core.62).

#### Scenario: Places with nothing pending

- **WHEN** a host holds a fix waiting on an answer whose agent has ended, a chore whose launch held its submission, waiting on its caller, a fix whose code stage was read lost, and a fix whose code agent runs, and a caller settles with a bound
- **THEN** the fake merge queue, terminal and agent program are asked nothing of the first three, the running fix is read, and status gives each of the first three as it gave it before that settle (42, 45, 47, 225)

#### Scenario: An unwatched drop

- **WHEN** no caller keeps watch, a fix waits on an answer whose agent has ended, and a caller drops another place
- **THEN** the drop's settle asks the fake merge queue, terminal and agent program nothing of the waiting fix (119, 225)

#### Scenario: A never-begun start whose agent still runs

- **WHEN** the unit test `a_start_that_holds_room_is_pending_whatever_its_place_waits_on` holds a fix whose code start closed never begun after two sendings, its fake agent working, the place waiting on its caller's retry, then sends that agent's exit and settles the place
- **THEN** the fix is pending while its start's record holds no exit, and once the settle writes the exit it is pending no more

## ADDED Requirements

### Requirement: flume host's start waits on no merge queue

flume host's start SHALL read each start's agent from its terminal and the host's own records alone, and SHALL take no step of a place that reads the merge queue: no submission's outcome, take, forecast, conflict's entries or tidy. The merge queue's part of each place SHALL wait for the place's own settle once the watch runs, so a merge queue that does not answer holds no place at the host's start (`every-step-of-a-start-reads-whether-its-agent-lives-first`, `places-are-independent`).

#### Scenario: The host start waits on no merge queue

- **WHEN** the unit test `the_host_start_waits_on_no_merge_queue` builds a core over a fix whose code start was begun when the host stopped, its deliverable committed and its fake terminal agent gone, runs the host start alone, and then settles the place
- **THEN** the host start reads code delivered with its room free and asks the fake merge queue nothing, and the settle after it submits the fix
