## ADDED Requirements

### Requirement: A move gives a live place the stream it asks

The host that holds a live place SHALL do a `move` of it to a stream that the host runs and that does not drain for the place's drive by one write of the place's document. The write SHALL give the place that stream, from `move` and naming the control, and record the control, and the host SHALL answer the move done. A move to the place's own stream SHALL be done, its words saying that nothing changed (`a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents`).

#### Scenario: A running change moved

- **WHEN** the engine scenario `a_move_gives_a_running_change_a_new_stream` declares `work` and `personal`, a change runs its construct stage in `work`, a `move` of it to `personal` is committed in the fake drive store of `local`, and flume host does the controls twice over the fakes
- **THEN** the store holds one answer of the control, done, its words naming `personal`; status gives the change's stream `personal`, from `move`, naming the control; and the change's document records no control once the store holds the answer

#### Scenario: A move to the place's own stream

- **WHEN** the engine scenario `a_move_to_the_places_own_stream` commits a `move` to `work` of a change that runs in `work` from `launch`, and flume host does the controls over the fakes
- **THEN** the control is answered done, its words saying that the change ran in `work` already, so nothing changed, and status gives the change's stream `work` from `launch`

### Requirement: A moved place's running agent stays where it opened

A moved place's running agent SHALL stay in the session, the terminal and the stream it opened in, and SHALL count against the new stream from the move, toward its label's share there. Status SHALL give the agent the stream it opened in, and the place the new stream (`each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened`).

#### Scenario: The construct agent after the move

- **WHEN** the engine scenario `a_move_gives_a_running_change_a_new_stream` has moved the change from `work` to `personal` while its construct agent runs
- **THEN** the construct agent runs on in `work`'s session, status gives it the stream `work`, and status gives `work` running none and `personal` one, the construct's start among `personal`'s starts

#### Scenario: The person's form of a moved agent

- **WHEN** the unit test `a_moved_agents_stream_line` prints the status of a place in `personal`, from `move`, whose agent opened in the session `work` of the stream `work`
- **THEN** the place's line gives `stream personal (from the move <control>)`, and the agent's session line ends `opened in the stream work`

### Requirement: A moved place's later agents start in the new stream

A moved place's later agents SHALL start in the new stream's session, terminal and pool, with the settings the host gives that stream. A stage that waits for room SHALL wait in the new stream's queue, and its wait in the store SHALL go on (`a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents`).

#### Scenario: The next stage after the move

- **WHEN** the engine scenario `a_move_gives_a_running_change_a_new_stream` has moved the change from `work` to `personal`, and its construct stage delivers
- **THEN** its code agent opens in `personal`'s session, and status gives it the stream `personal`

#### Scenario: A waiting stage moved

- **WHEN** the engine scenario `a_waiting_stage_moved_waits_in_the_new_stream` declares `work` at one agent and `personal` at one, the fake drive store speaking versions 1, 2 and 3, a fix runs its code stage in `work` while a second fix's code stage waits for room in `work`, and a `move` of the second fix to `personal` is done
- **THEN** the second fix's code stage starts in `personal`'s session while the first fix's code runs on, and the store holds one wait of it, begun before the move and ended at its start

#### Scenario: The new stream's pool

- **WHEN** the engine scenario `a_moved_places_later_agent_takes_the_new_pools_account` declares `work` on the pool `work`, holding work-1, and `personal` on the pool `personal`, holding personal-1, a change's construct stage runs in `work` under work-1, a `move` of it to `personal` is done, and construct delivers
- **THEN** the change's code stage starts under personal-1, chosen by the pool's strategy, and the construct's start keeps work-1

### Requirement: A move to a stream the host does not run, or that drains, is not done

A move to a stream that the host does not run, neither one its configuration declares, an attached drive's own nor `default`, or to one that drains for the place's drive, SHALL record nothing. The host SHALL answer it not done, once, naming the stream and why, and the control that drains it where one does. The place SHALL keep its stream.

#### Scenario: A stream the host does not run

- **WHEN** the engine scenario `a_move_to_a_stream_the_host_does_not_run` commits a `move` to `nightly`, which the host does not declare, of a change that runs in `work`, and flume host does the controls twice over the fakes
- **THEN** the store holds one answer of the control, not done, its words naming `nightly` and that the host's configuration does not declare it; status gives the change's stream `work` from `launch`; and its document records no control

#### Scenario: A stream that drains

- **WHEN** the engine scenario `a_move_to_a_draining_stream` does a `drain` of `personal` for `local`, then commits a `move` to `personal` of a change that runs in `work`, and flume host does the controls over the fakes
- **THEN** the move is answered not done, its words naming `personal` and the drain's control; and status gives the change's stream `work` from `launch`

## MODIFIED Requirements

### Requirement: A place's control is done by the host that holds the place

A control of a place SHALL be done only by the host that holds the place's document. A host SHALL leave unanswered a control of a place that the store holds live and of which it holds no document. A control of a place whose work is over SHALL be answered not done, saying so. A control of a place the store does not hold is the store's error, which flume host SHALL say in one line while it stands, and answer not.

#### Scenario: A place this host does not hold

- **WHEN** a `reprioritise` names a place that the fake drive store holds launched and not ended, and the fake store holds no document of it, and flume host does the controls over the fakes
- **THEN** it does nothing for the control, and commits no answer of it

#### Scenario: A move of a place this host does not hold

- **WHEN** the engine scenario `a_move_of_a_place_this_host_does_not_hold` commits a `move` to `personal` of a place that the fake drive store holds launched in `work` and not ended, and of which the fake store holds no document, and flume host does the controls over the fakes
- **THEN** it does nothing for the control, commits no answer of it, and the store gives the place the stream `work`

#### Scenario: A place whose work is over

- **WHEN** a `move` names a place that the fake drive store holds ended `dropped`, and flume host does the controls over the fakes
- **THEN** the control is answered not done, its words saying that the place's work is over

#### Scenario: A place the store lacks

- **WHEN** the unit test `a_control_of_a_place_the_store_lacks_is_said_once` has flume host's lead run three times over a store that holds a `reprioritise` of a place it holds no launch of
- **THEN** the lead says the control and the place in one line, once

### Requirement: The act's record decides a control's answer

The act SHALL record the control in the write that changes what it asks: a stream's marks in the host's document of the drive's controls, a place's priority or stream in the place's document. A control recorded SHALL be answered done with the record's words, and never done again, after a restart too. A record SHALL go once the store holds this host's answer of it. A tidy SHALL keep a document that records a control.

#### Scenario: A restart before the answers

- **WHEN** a `pause` of `work` and then a `resume` of `work` are done over the fakes while the fake drive store refuses each `LiveControlAnswered`, and a core built afresh over the same held state does the controls again once the store takes them
- **THEN** both are answered done, `work` is neither paused nor draining, and the host's document of the drive's controls records neither

#### Scenario: A place's record outlives its tidy

- **WHEN** a `reprioritise` of a fix is done over the fakes while the store refuses each `LiveControlAnswered`, then the fix is dropped, and the controls are done again once the store takes the answer
- **THEN** the tidy keeps the fix's document while it records the control, the control is answered done once, and its record goes

#### Scenario: A refused answer

- **WHEN** the unit test `a_refused_control_answer_is_committed_again` has flume host's lead do a `reprioritise` while its store refuses each `LiveControlAnswered`, and then run again once the store takes it
- **THEN** the first run says the refusal in a line, the second commits the answer done, and the store holds one `PlacePriorityChanged` of the control

#### Scenario: A move done before a restart

- **WHEN** the engine scenario `a_move_done_before_a_restart` does a `move` of a running change from `work` to `personal` over the fakes while the fake drive store refuses each `LiveControlAnswered`, and a core built afresh over the same held state does the controls again once the store takes them
- **THEN** the store holds one answer of the move, done; status gives the change's stream `personal` from `move`; and its document records no control

### Requirement: A member's control reaches a place through flume host

A live control that flume's store holds SHALL reach the place it names through flume host alone, with no command of flume's asked.

#### Scenario: End to end

- **WHEN** the end-to-end test `a_live_control_reprioritises_a_place_through_flume_host` launches a fix on a scratch host whose flume host the kit serves, and commits a `LiveControlAsked` that reprioritises it to 5 through flume host's `commit` ask
- **THEN** one `flume store --json` read after the commit gives the control answered done, and `flume status --json` gives the place the priority 5

#### Scenario: A move end to end

- **WHEN** the end-to-end test `a_live_control_moves_a_place_through_flume_host` launches a fix in `work` on a scratch host whose configuration declares `work` and `personal`, and commits a `LiveControlAsked` that moves it to `personal` through flume host's `commit` ask
- **THEN** one `flume store --json` read after the commit gives the control answered done and the place's `stream` `personal`, its launch holding none, since flume host's store speaks no version 3, and `flume status --json` gives the place's stream `personal` from `move`

## REMOVED Requirements

### Requirement: A move is answered not done, since the launch fixes a place's stream

**Reason**: A live control's move now gives a live place the stream it asks, for its later agents (`a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents@bab1931c718f`, `a-launch-fixes-what-its-place-runs@a0550184dd3e`).

**Migration**: None. A move that an earlier version answered not done stays answered, and a member asks it again to move the place.
