# Spec Delta

## MODIFIED Requirements

### Requirement: Reprioritise sets a place's priority as flume priority does

`reprioritise` SHALL set the place's priority through the act that `flume priority` runs, which commits `PlacePriorityChanged` before it writes. A priority equal to the place's SHALL be done, its words saying that nothing changed. Where the act refuses, the control SHALL be answered not done with the act's words.

#### Scenario: A waiting place reprioritised

- **WHEN** over the fakes, a `reprioritise` of a fix waiting for room to 7 is committed, and flume host does the controls
- **THEN** the fake store's log holds `PlacePriorityChanged` 7 before the control's `LiveControlAnswered` done, and status and the store give the place the priority 7

#### Scenario: A priority the store refuses

- **WHEN** the same is done while the fake drive store refuses each `PlacePriorityChanged`
- **THEN** the control is answered not done with the store's words, and status gives the place the priority 0

### Requirement: A member's control reaches a place through flume host

A live control that flume's store holds SHALL reach the place it names through flume host alone, with no command of flume's asked.

#### Scenario: End to end

- **WHEN** the end-to-end test `a_live_control_reprioritises_a_place_through_flume_host` launches a fix on a scratch host whose flume host the kit serves, and commits a `LiveControlAsked` that reprioritises it to 5 through flume host's `commit` ask
- **THEN** one `flume store --json` read after the commit gives the control answered done, and `flume status --json` gives the place the priority 5

#### Scenario: A move end to end

- **WHEN** the end-to-end test `a_live_control_moves_a_place_through_flume_host` launches a fix in `work` on a scratch host whose configuration declares `work` and `personal`, and commits a `LiveControlAsked` that moves it to `personal` through flume host's `commit` ask
- **THEN** one `flume store --json` read after the commit gives the control answered done and the place's `stream` `personal`, its launch keeping `work`, and `flume status --json` gives the place's stream `personal` from `move`

### Requirement: A moved place's later agents start in the new stream

A moved place's later agents SHALL start in the new stream's session, terminal and pool, with the settings the host gives that stream. A stage that waits for room SHALL wait in the new stream's queue, and its wait in the store SHALL go on (`a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents`).

#### Scenario: The next stage after the move

- **WHEN** the engine scenario `a_move_gives_a_running_change_a_new_stream` has moved the change from `work` to `personal`, and its construct stage delivers
- **THEN** its code agent opens in `personal`'s session, and status gives it the stream `personal`

#### Scenario: A waiting stage moved

- **WHEN** the engine scenario `a_waiting_stage_moved_waits_in_the_new_stream` declares `work` at one agent and `personal` at one, a fix runs its code stage in `work` while a second fix's code stage waits for room in `work`, and a `move` of the second fix to `personal` is done
- **THEN** the second fix's code stage starts in `personal`'s session while the first fix's code runs on, and the store holds one wait of it, begun before the move and ended at its start

#### Scenario: The new stream's pool

- **WHEN** the engine scenario `a_moved_places_later_agent_takes_the_new_pools_account` declares `work` on the pool `work`, holding work-1, and `personal` on the pool `personal`, holding personal-1, a change's construct stage runs in `work` under work-1, a `move` of it to `personal` is done, and construct delivers
- **THEN** the change's code stage starts under personal-1, chosen by the pool's strategy, and the construct's start keeps work-1
