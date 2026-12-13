## REMOVED Requirements

### Requirement: Move gives a live place a new stream

**Reason**: A launch fixes a place's stream (`a-launch-fixes-what-its-place-runs`), so a move of a place's agent to another stream is no act (`flume-host-does-each-live-control-once-and-its-record-decides-the-answer`). Its scenarios, "A running place moved" and "A move flume refuses", name a move done and a move refused for its stream; a MODIFIED block keeps every scenario name it had, so the requirement is removed and added.

**Migration**: "A move is answered not done, since the launch fixes a place's stream" holds what flume host does of a move.

## ADDED Requirements

### Requirement: A move is answered not done, since the launch fixes a place's stream

The host that holds a live place SHALL answer a `move` of it not done, its words naming the stream the launch fixed and saying that the launch fixes a place's stream (`a-launch-fixes-what-its-place-runs`). It SHALL change nothing and record nothing: the running agent stays where it opened and counts against the place's stream, and the place's later agents start there.

#### Scenario: A move answered not done

- **WHEN** the host declares `work` and `personal`, a change runs its construct stage in `work`, a `move` of it to `personal` is committed in the fake drive store of `local`, and flume host does the controls twice over the fakes
- **THEN** the store holds one answer of the control, not done, its words naming `work` and that the launch fixes the place's stream; status gives the change's stream `work` from `launch`, its agent where it opened, `work` running one and `personal` none; its document records no control; and once construct delivers, code opens in `work`'s session

## MODIFIED Requirements

### Requirement: The act's record decides a control's answer

The act SHALL record the control in the write that changes what it asks: a stream's marks in the host's document of the drive's controls, a place's priority in the place's document. A control recorded SHALL be answered done with the record's words, and never done again, after a restart too. A record SHALL go once the store holds this host's answer of it. A tidy SHALL keep a document that records a control.

#### Scenario: A restart before the answers

- **WHEN** a `pause` of `work` and then a `resume` of `work` are done over the fakes while the fake drive store refuses each `LiveControlAnswered`, and a core built afresh over the same held state does the controls again once the store takes them
- **THEN** both are answered done, `work` is neither paused nor draining, and the host's document of the drive's controls records neither

#### Scenario: A place's record outlives its tidy

- **WHEN** a `reprioritise` of a fix is done over the fakes while the store refuses each `LiveControlAnswered`, then the fix is dropped, and the controls are done again once the store takes the answer
- **THEN** the tidy keeps the fix's document while it records the control, the control is answered done once, and its record goes

#### Scenario: A refused answer

- **WHEN** the unit test `a_refused_control_answer_is_committed_again` has flume host's lead do a `reprioritise` while its store refuses each `LiveControlAnswered`, and then run again once the store takes it
- **THEN** the first run says the refusal in a line, the second commits the answer done, and the store holds one `PlacePriorityChanged` of the control
