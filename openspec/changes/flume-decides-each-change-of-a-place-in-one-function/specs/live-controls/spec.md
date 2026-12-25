# Spec Delta

## MODIFIED Requirements

### Requirement: A place's control is done by the host that holds the place

A control of a place SHALL be done only by the host that registered the place. A host SHALL leave unanswered a control of a place that the store holds live and that it did not register. A control of a place whose work is over SHALL be answered not done, saying so. A control of a place the store does not hold is the store's error, which flume host SHALL say in one line while it stands, and answer not.

#### Scenario: A place this host does not hold

- **WHEN** a `reprioritise` names a place that the fake drive store holds launched and not ended, and that this host did not register, and flume host does the controls over the fakes
- **THEN** it does nothing for the control, and commits no answer of it

#### Scenario: A move of a place this host does not hold

- **WHEN** the engine scenario `a_move_of_a_place_this_host_does_not_hold` commits a `move` to `personal` of a place that the fake drive store holds launched in `work` and not ended, and that this host did not register, and flume host does the controls over the fakes
- **THEN** it does nothing for the control, commits no answer of it, and the store gives the place the stream `work`

#### Scenario: A place whose work is over

- **WHEN** a `move` names a place that the fake drive store holds ended `dropped`, and flume host does the controls over the fakes
- **THEN** the control is answered not done, its words saying that the place's work is over

#### Scenario: A place the store lacks

- **WHEN** the unit test `a_control_of_a_place_the_store_lacks_is_said_once` has flume host's lead run three times over a store that holds a `reprioritise` of a place it holds no launch of
- **THEN** the lead says the control and the place in one line, once

### Requirement: The act's record decides a control's answer

The act SHALL record the control in the write that changes what it asks: a stream's marks in the drive's controls of the store of the host, a place's priority or stream in the event of the place. A control recorded SHALL be answered done with the record's words, and never done again, after a restart too. A record SHALL go once the store holds this host's answer of it. A tidied place that records a control SHALL stay on the host.

#### Scenario: A restart before the answers

- **WHEN** a `pause` of `work` and then a `resume` of `work` are done over the fakes while the fake drive store refuses each `LiveControlAnswered`, and a core built afresh over the same held state does the controls again once the store takes them
- **THEN** both are answered done, `work` is neither paused nor draining, and the host's record of the drive's controls holds neither

#### Scenario: A place's record outlives its tidy

- **WHEN** a `reprioritise` of a fix is done over the fakes while the store refuses each `LiveControlAnswered`, then the fix is dropped, and the controls are done again once the store takes the answer
- **THEN** the fix stays on the host, tidied, while it records the control, the control is answered done once, and its record goes

#### Scenario: A refused answer

- **WHEN** the unit test `a_refused_control_answer_is_committed_again` has flume host's lead do a `reprioritise` while its store refuses each `LiveControlAnswered`, and then run again once the store takes it
- **THEN** the first run says the refusal in a line, the second commits the answer done, and the store holds one `PlacePriorityChanged` of the control

#### Scenario: A move done before a restart

- **WHEN** the engine scenario `a_move_done_before_a_restart` does a `move` of a running change from `work` to `personal` over the fakes while the fake drive store refuses each `LiveControlAnswered`, and a core built afresh over the same held state does the controls again once the store takes them
- **THEN** the store holds one answer of the move, done; status gives the change's stream `personal` from `move`; and the change records no control

### Requirement: A move gives a live place the stream it asks

The host that holds a live place SHALL do a `move` of it to a stream that the host runs and that does not drain for the place's drive by one write of the place. The write SHALL give the place that stream, from `move` and naming the control, and record the control, and the host SHALL answer the move done. A move to the place's own stream SHALL be done, its words saying that nothing changed (`a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents`).

#### Scenario: A running change moved

- **WHEN** the engine scenario `a_move_gives_a_running_change_a_new_stream` declares `work` and `personal`, a change runs its construct stage in `work`, a `move` of it to `personal` is committed in the fake drive store of `local`, and flume host does the controls twice over the fakes
- **THEN** the store holds one answer of the control, done, its words naming `personal`; status gives the change's stream `personal`, from `move`, naming the control; and the change records no control once the store holds the answer

#### Scenario: A move to the place's own stream

- **WHEN** the engine scenario `a_move_to_the_places_own_stream` commits a `move` to `work` of a change that runs in `work` from `launch`, and flume host does the controls over the fakes
- **THEN** the control is answered done, its words saying that the change ran in `work` already, so nothing changed, and status gives the change's stream `work` from `launch`

### Requirement: A move to a stream the host does not run, or that drains, is not done

A move to a stream that the host does not run, neither one its configuration declares, an attached drive's own nor `default`, or to one that drains for the place's drive, SHALL record nothing. The host SHALL answer it not done, once, naming the stream and why, and the control that drains it where one does. The place SHALL keep its stream.

#### Scenario: A stream the host does not run

- **WHEN** the engine scenario `a_move_to_a_stream_the_host_does_not_run` commits a `move` to `nightly`, which the host does not declare, of a change that runs in `work`, and flume host does the controls twice over the fakes
- **THEN** the store holds one answer of the control, not done, its words naming `nightly` and that the host's configuration does not declare it; status gives the change's stream `work` from `launch`; and the change records no control

#### Scenario: A stream that drains

- **WHEN** the engine scenario `a_move_to_a_draining_stream` does a `drain` of `personal` for `local`, then commits a `move` to `personal` of a change that runs in `work`, and flume host does the controls over the fakes
- **THEN** the move is answered not done, its words naming `personal` and the drain's control; and status gives the change's stream `work` from `launch`

### Requirement: Each control is answered once, after its act

flume host SHALL answer each control once with `LiveControlAnswered`: whether it was done, what flume says of it, the host's own id for the store's drive, as the attachment of the account that holds the drive names it, or none, and the time. It SHALL answer once the events of the control's act are committed.

#### Scenario: The host's id in the answer

- **WHEN** a `pause` of `work` is committed in the fake store of a drive whose attachment names the host `hst-a`, and another in the fake store of `local`, and flume host does the controls over the fakes
- **THEN** the first store's answer names `hst-a`, the second's names no host, and neither store holds an event of the other's control

### Requirement: A read does no control

A `read` ask's run of flume host's lead SHALL do no live control.

#### Scenario: A read ask

- **WHEN** the unit test `a_read_of_every_place_runs_no_lead` reads every place of a store
- **THEN** no run of the lead begins, so no member's move and no live control is done
