# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Each control is answered once, after its act`
- TO: `### Requirement: Each control is answered once, with its act`

## MODIFIED Requirements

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

### Requirement: A move gives a live place the stream it asks

The host that holds a live place SHALL do a `move` of it to a stream that the host runs and that does not drain for the place's drive in one turn of the place. The turn SHALL give the place that stream, from `move` and naming the control, and answer the move done. A move to the place's own stream SHALL be done, its words saying that nothing changed (`a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents`).

#### Scenario: A running change moved

- **WHEN** the engine scenario `a_move_gives_a_running_change_a_new_stream` declares `work` and `personal`, a change runs its construct stage in `work`, a `move` of it to `personal` is committed in the fake drive store of `local`, and flume host does the controls twice over the fakes
- **THEN** the store holds one answer of the control, done, its words naming `personal`; status gives the change's stream `personal`, from `move`, naming the control; and the change holds the answer

#### Scenario: A move to the place's own stream

- **WHEN** the engine scenario `a_move_to_the_places_own_stream` commits a `move` to `work` of a change that runs in `work` from `launch`, and flume host does the controls over the fakes
- **THEN** the control is answered done, its words saying that the change ran in `work` already, so nothing changed, and status gives the change's stream `work` from `launch`

### Requirement: A move to a stream the host does not run, or that drains, is not done

A move to a stream that the host does not run, neither one its configuration declares, an attached drive's own nor `default`, or to one that drains for the place's drive, SHALL change nothing. The host SHALL answer it not done, once, naming the stream and why, and the control that drains it where one does. The place SHALL keep its stream.

#### Scenario: A stream the host does not run

- **WHEN** the engine scenario `a_move_to_a_stream_the_host_does_not_run` commits a `move` to `nightly`, which the host does not declare, of a change that runs in `work`, and flume host does the controls twice over the fakes
- **THEN** the store holds one answer of the control, not done, its words naming `nightly` and that the host's configuration does not declare it; status gives the change's stream `work` from `launch`; and the change holds the answer

#### Scenario: A stream that drains

- **WHEN** the engine scenario `a_move_to_a_draining_stream` does a `drain` of `personal` for `local`, then commits a `move` to `personal` of a change that runs in `work`, and flume host does the controls over the fakes
- **THEN** the move is answered not done, its words naming `personal` and the drain's control; and status gives the change's stream `work` from `launch`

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

## REMOVED Requirements

### Requirement: The act's record decides a control's answer

**Reason**: A place's control and its answer are one turn of the place, so no record of it waits for an answer, and none outlives a tidy.
**Migration**: "A control is done once and answered alike each time" says how a stream's control and a place's are each done once.

## ADDED Requirements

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
