# live-controls Specification

## Purpose
flume host doing each live control that a member asks in flume's store once, in the store's settled order, and answering it once: what each of the five acts does, which host does it, and the record that decides its answer.

## Requirements

### Requirement: flume host learns each live control through its store's wait

flume host's lead SHALL do, one at a time in the store's settled order, each live control of each store it serves that the host has not answered: at its start, once a minute, and at each wake of weir-resident's wait on the controls of any of its stores, which runs over that store's controls alone. A control that a store brings SHALL wake the wait with no settle. Where a store's wait cannot be taken, the lead SHALL say so once, take it again at each run, and do the controls meanwhile.

#### Scenario: A control the store brings

- **WHEN** the unit test `a_control_the_store_holds_wakes_the_lead` starts flume host's lead in weir-resident's kit over an open store holding a live place at priority 0, and commits a `LiveControlAsked` that reprioritises it to 5 to the open store as its sync would bring it, with no settle asked
- **THEN** the unit waits on the control's answer with weir-resident's `Watch::until` on the kit's paused clock, before the wait's minute, and the store holds the control answered done, and the place at priority 5

#### Scenario: Two controls of one stream in their order

- **WHEN** a `pause` of `work` and then a `resume` of `work` are committed together in the fake drive store of `local`, and flume host does the controls over the fakes
- **THEN** each is answered done, the pause's answer before the resume's, and status gives `work` neither paused nor draining

### Requirement: A stream's control holds for its drive's places on each host

A control of a stream SHALL hold for the places of the store's drive in that stream, on each host that serves the drive, and for no other drive's places. Each such host SHALL do it and answer it once, under its own id for the drive, whatever another host answered. A host that runs no such stream, neither one its configuration declares nor `default`, SHALL answer it not done, naming the stream.

#### Scenario: A pause of an attached drive's stream

- **WHEN** the host declares `work` at one agent, a place of an attached drive whose attachment names the host `hst-a` and a place of `local` are each launched in `work` while a third place of `local` runs its code stage there, and a `pause` of `work` is committed in the attached drive's fake store, and flume host does the controls over the fakes
- **THEN** that store holds the control answered done naming `hst-a`, and once the third place's code stage delivers, the place of `local` starts, and the attached drive's place still waits, naming the pause

#### Scenario: A control another host answered

- **WHEN** the attached drive's fake store holds a `pause` of `work` answered done by the host `hst-b`, and flume host does the controls over the fakes as `hst-a`
- **THEN** the store holds a second answer of the control, done, naming `hst-a`, and `work` is paused for the drive on this host

#### Scenario: A stream the host does not run

- **WHEN** a `pause` of `nightly` is committed in the fake drive store of `local`, whose host declares no `nightly`, and flume host does the controls over the fakes
- **THEN** the control is answered not done, its words naming `nightly`, and status gives no stream paused

### Requirement: Pause, drain and resume set a stream's marks for the drive

`pause` SHALL mark the stream paused for the store's drive, and `drain` SHALL mark it draining, each leaving the other mark as it stands. `resume` SHALL end both marks. A control that finds the stream already as it asks SHALL be done, its words saying that nothing changed.

#### Scenario: Pause, drain and resume

- **WHEN** a `pause` of `work`, a `drain` of `work` and a `resume` of `work` are committed in turn in the fake drive store of `local`, and flume host does the controls over the fakes after each
- **THEN** status gives `work` paused for `local` after the first, paused and draining after the second, and neither after the third, and each control is answered done

#### Scenario: A pause of a paused stream

- **WHEN** a second `pause` of `work` is committed while `work` is paused for `local`, and flume host does the controls over the fakes
- **THEN** the second control is answered done, its words saying that `work` was paused already, and status gives the first control's pause with its time

### Requirement: A draining stream takes no new place of its drive

While a stream drains for a drive, a launch of a place of that drive into the stream SHALL be refused, naming the stream and the control that drains it, with nothing made. The stream's places SHALL run on to their end, and a launch of another drive's place into it SHALL be taken.

#### Scenario: A launch into a draining stream

- **WHEN** a `drain` of `work` is done for an attached drive over the fakes, then a fix of that drive and a fix of `local` are each launched in `work`
- **THEN** the first launch is refused, its words naming `work` and the control, and nothing of it is made; and the second is taken

#### Scenario: A place already in the stream

- **WHEN** a `drain` of `work` is done for `local` over the fakes while a fix of `local` runs its code stage in `work`, and its code stage delivers
- **THEN** the fix's next stage starts in `work`

### Requirement: Reprioritise sets a place's priority as flume priority does

`reprioritise` SHALL set the place's priority through the act that `flume priority` runs, which commits `PlacePriorityChanged` before it writes. A priority equal to the place's SHALL be done, its words saying that nothing changed. Where the act refuses, the control SHALL be answered not done with the act's words.

#### Scenario: A waiting place reprioritised

- **WHEN** over the fakes, a `reprioritise` of a fix waiting for room to 7 is committed, and flume host does the controls
- **THEN** the fake store's log holds `PlacePriorityChanged` 7 before the control's `LiveControlAnswered` done, and status and the store give the place the priority 7

#### Scenario: A priority the store refuses

- **WHEN** the same is done while the fake drive store refuses each `PlacePriorityChanged`
- **THEN** the control is answered not done with the store's words, and status gives the place the priority 0

### Requirement: A place's control is done by the host that holds the place

The host whose own store registered a place SHALL do and answer each control of it, also after it let the place go. Every other host SHALL leave the control unanswered, also where the place's work is over. A control of a place whose work is over SHALL be answered not done, saying so. A control of a place the store does not hold is the store's error, which flume host SHALL say in one line while it stands, and answer not.

#### Scenario: A place this host does not hold

- **WHEN** a `reprioritise` names a place that the fake drive store holds launched and not ended, and that this host did not register, and flume host does the controls over the fakes
- **THEN** it does nothing for the control, and commits no answer of it

#### Scenario: A move of a place this host does not hold

- **WHEN** the engine scenario `a_move_of_a_place_this_host_does_not_hold` commits a `move` to `personal` of a place that the fake drive store holds launched in `work` and not ended, and that this host did not register, and flume host does the controls over the fakes
- **THEN** it does nothing for the control, commits no answer of it, and the store gives the place the stream `work`

#### Scenario: A place whose work is over

- **WHEN** one `move` names a place that this host dropped, and another a place that the fake drive store holds ended `dropped` and that this host did not register, and flume host does the controls over the fakes
- **THEN** the first is answered not done, its words saying that the place's work is over, and the second is left unanswered

#### Scenario: An ended place of another host

- **WHEN** the engine scenario `an_ended_place_of_another_host` has a host drop a place and let it go, a `reprioritise` of the place is asked, and two hosts of the drive do the controls twice each over the fakes
- **THEN** the host that registered the place answers it not done, once, and the other writes nothing

#### Scenario: A place the store lacks

- **WHEN** the unit test `a_control_of_a_place_the_store_lacks_is_said_once` has flume host's lead run three times over a store that holds a `reprioritise` of a place it holds no launch of
- **THEN** the lead says the control and the place in one line, once

### Requirement: Each control is answered once, with its act

flume host SHALL answer each control once with `LiveControlAnswered`: whether it was done, what flume says of it, the host's own id for the store's drive, as the attachment of the account that holds the drive names it, or none, and the time. While its place stands, the place's queue SHALL write the answer in the turn that does the control. A stream's answer, and that of a place let go, SHALL be written beside the queues.

#### Scenario: One turn holds the change and its answer

- **WHEN** a `reprioritise` of a fix that waits for room is done over the fakes
- **THEN** one commit of the fake drive store holds its `PlacePriorityChanged` and its `LiveControlAnswered`, and no other event

#### Scenario: No queue is open

- **WHEN** the test `a_standing_places_queue_answers_its_moves_and_controls_and_none_does_once_it_is_let_go` does a `reprioritise` of a place that stands while the drive's store is open and its queues are shut, and again once they are open
- **THEN** the first run writes nothing, and the second changes the priority and answers the control done

#### Scenario: The host's id in the answer

- **WHEN** a `pause` of `work` is committed in the fake store of a drive whose attachment names the host `hst-a`, and another in the fake store of `local`, and flume host does the controls over the fakes
- **THEN** the first store's answer names `hst-a`, the second's names no host, and neither store holds an event of the other's control

### Requirement: A read does no control

A `read` ask's run of flume host's lead SHALL do no live control.

#### Scenario: A read ask

- **WHEN** the unit test `a_read_of_every_place_runs_no_lead` reads every place of a store
- **THEN** no run of the lead begins, so no member's move and no live control is done

### Requirement: A member's control reaches a place through flume host

A live control that flume's store holds SHALL reach the place it names through flume host alone, with no command of flume's asked.

#### Scenario: End to end

- **WHEN** the end-to-end test `a_live_control_reprioritises_a_place_through_flume_host` launches a fix on a scratch host whose flume host the kit serves, and commits a `LiveControlAsked` that reprioritises it to 5 through flume host's `commit` ask
- **THEN** one `flume store --json` read after the commit gives the control answered done, and `flume status --json` gives the place the priority 5

#### Scenario: A move end to end

- **WHEN** the end-to-end test `a_live_control_moves_a_place_through_flume_host` launches a fix in `work` on a scratch host whose configuration declares `work` and `personal`, and commits a `LiveControlAsked` that moves it to `personal` through flume host's `commit` ask
- **THEN** one `flume store --json` read after the commit gives the control answered done and the place's `stream` `personal`, its launch keeping `work`, and `flume status --json` gives the place's stream `personal` from `move`

### Requirement: A move gives a live place the stream it asks

The host that holds a live place SHALL do a `move` of it to a stream that the host runs and that does not drain for the place's drive in one turn of the place. The turn SHALL give the place that stream, from `move` and naming the control, and answer the move done. A move to the place's own stream SHALL be done, its words saying that nothing changed (`a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents`).

#### Scenario: A running change moved

- **WHEN** the engine scenario `a_move_gives_a_running_change_a_new_stream` declares `work` and `personal`, a change runs its construct stage in `work`, a `move` of it to `personal` is committed in the fake drive store of `local`, and flume host does the controls twice over the fakes
- **THEN** the store holds one answer of the control, done, its words naming `personal`; status gives the change's stream `personal`, from `move`, naming the control; and the change holds the answer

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

- **WHEN** the engine scenario `a_waiting_stage_moved_waits_in_the_new_stream` declares `work` at one agent and `personal` at one, a fix runs its code stage in `work` while a second fix's code stage waits for room in `work`, and a `move` of the second fix to `personal` is done
- **THEN** the second fix's code stage starts in `personal`'s session while the first fix's code runs on, and the store holds one wait of it, begun before the move and ended at its start

#### Scenario: The new stream's pool

- **WHEN** the engine scenario `a_moved_places_later_agent_takes_the_new_pools_account` declares `work` on the pool `work`, holding work-1, and `personal` on the pool `personal`, holding personal-1, a change's construct stage runs in `work` under work-1, a `move` of it to `personal` is done, and construct delivers
- **THEN** the change's code stage starts under personal-1, chosen by the pool's strategy, and the construct's start keeps work-1

### Requirement: A move to a stream the host does not run, or that drains, is not done

A move to a stream that the host does not run, neither one its configuration declares, an attached drive's own nor `default`, or to one that drains for the place's drive, SHALL change nothing. The host SHALL answer it not done, once, naming the stream and why, and the control that drains it where one does. The place SHALL keep its stream.

#### Scenario: A stream the host does not run

- **WHEN** the engine scenario `a_move_to_a_stream_the_host_does_not_run` commits a `move` to `nightly`, which the host does not declare, of a change that runs in `work`, and flume host does the controls twice over the fakes
- **THEN** the store holds one answer of the control, not done, its words naming `nightly` and that the host's configuration does not declare it; status gives the change's stream `work` from `launch`; and the change holds the answer

#### Scenario: A stream that drains

- **WHEN** the engine scenario `a_move_to_a_draining_stream` does a `drain` of `personal` for `local`, then commits a `move` to `personal` of a change that runs in `work`, and flume host does the controls over the fakes
- **THEN** the move is answered not done, its words naming `personal` and the drain's control; and status gives the change's stream `work` from `launch`

### Requirement: A control is done once and answered alike each time

A stream's control SHALL be recorded in the write that sets the stream's marks, answered done with the record's words, and never done again, after a restart too. Its record SHALL go once the store holds this host's answer. A place's control SHALL be done and answered in one turn of the place, so a turn that the store refused leaves neither. The place SHALL keep the answer while it stands, and a control asked again SHALL get that answer and write nothing.

#### Scenario: A restart before the answers

- **WHEN** a `pause` of `work` and then a `resume` of `work` are done over the fakes while the fake drive store refuses each `LiveControlAnswered`, and a core built afresh over the same held state does the controls again once the store takes them
- **THEN** both are answered done, `work` is neither paused nor draining, and the host's record of the drive's controls holds neither

#### Scenario: A refused control of a place dropped since

- **WHEN** a `reprioritise` of a fix is done over the fakes while the store refuses each `LiveControlAnswered`, then the fix is dropped, and the controls are done again once the store takes the answer
- **THEN** the fix's priority stays as it was, and the control is answered not done, once, since the fix's work is over

#### Scenario: A turn that the store took and answered as refused

- **WHEN** the engine scenario `a_control_the_store_took_and_answered_as_refused` does a `reprioritise` and a `move` of a change over the fakes, and the store takes the events of each control's turn and answers that it does not hold them
- **THEN** the store holds one answer of each control, done, and status gives the change the new priority and stream

#### Scenario: A refused answer

- **WHEN** the unit test `a_refused_control_answer_is_committed_again` has flume host's lead do a `reprioritise` while its store refuses each `LiveControlAnswered`, and then run again once the store takes it
- **THEN** the first run says the refusal in a line and changes nothing, the second commits the priority and the answer done in one turn, and the store holds one `PlacePriorityChanged` of the control

#### Scenario: A move done before a restart

- **WHEN** the engine scenario `a_move_done_before_a_restart` does a `move` of a running change from `work` to `personal` over the fakes while the fake drive store refuses each `LiveControlAnswered`, and a core built afresh over the same held state does the controls again once the store takes them
- **THEN** the store holds one answer of the move, done; status gives the change's stream `work` before that answer and `personal` from `move` after it; and the change holds the answer
