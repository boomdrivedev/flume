# Spec Delta

## Purpose

How Flume decides each change of a place: one function that answers events or a refusal, one writer that every event goes through, one queue for each place, and the acts that run beside it.

## ADDED Requirements

### Requirement: One function decides each change of a place

Flume SHALL decide each change of a place in one function. It SHALL take the place's state and one message: a request, an act's end, an act with no recorded end, an event that another writer's store sent, or news. News SHALL hold no content. It SHALL answer the events to write with the acts to start, or a refusal with its reason, and SHALL make no call that waits (`the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it`).

#### Scenario: Each request in each state
- **WHEN** the unit test `each_request_in_each_state_follows_the_table` gives the function each request in each state of a place
- **THEN** each answer is the events or the refusal that the design's table names

#### Scenario: One message twice
- **WHEN** the unit test `the_same_state_and_message_give_the_same_answer` gives the function one state and one message two times
- **THEN** both answers are the same

### Requirement: A request that no state takes is refused

Flume SHALL refuse a request that the place's state does not take. The refusal SHALL name the place and say why, and Flume SHALL write no event and start no act for it.

#### Scenario: A finish of a place with no conversation
- **WHEN** the unit test `a_refused_request_writes_nothing` asks to finish a place that runs no conversation
- **THEN** the answer names the place and says that it runs no conversation, the store holds no new event, and the fakes record no call

### Requirement: An outcome is always recorded

Flume SHALL record what an act's end says happened, whatever was decided since the act began, and SHALL decide what follows on the place's state at that time (`an-act-is-done-only-after-its-event-is-committed`).

#### Scenario: A drop before the agent's opening ends
- **WHEN** the unit test `an_outcome_after_a_drop_is_recorded` drops a place while its agent opens, and the terminal then says that the agent opened
- **THEN** the store holds the act's end, and the next act closes that agent

### Requirement: Every event goes through one writer

Flume SHALL write each event of a drive's store and of the store of the host through one function. A file outside it that commits to a store SHALL fail the repository's checks.

#### Scenario: A second way to a store
- **WHEN** `root:fence` runs on a tree where a file other than the writer calls a store's commit
- **THEN** it fails and names the file and the line

### Requirement: The writer refuses a host path

The writer SHALL refuse a turn whose event of a drive holds an absolute path of a computer or a path from a home folder, and SHALL name the event and the field. An event of the store of the host SHALL hold a path only in a field that its schema types as a host path.

#### Scenario: A path in an event of a drive
- **WHEN** the unit test `the_writer_refuses_a_path` writes events whose fields hold `/Users/a/atlas`, `~/atlas` and `file:///srv/atlas`
- **THEN** each turn is refused naming its event and field, and the store holds none of its events

#### Scenario: A path in the store of the host
- **WHEN** the unit test `a_host_event_holds_a_path_only_in_its_path_field` writes `PlaceRegistered` with its folder, and `CluesShown` with a path in its clues
- **THEN** the first is written and the second is refused

### Requirement: The writer refuses a secret

The writer SHALL refuse a turn whose event holds the secret of a start or a value shaped as a credential, in either store. The refusal SHALL name the event and the field and SHALL NOT repeat the value.

#### Scenario: A secret in an event
- **WHEN** the unit test `the_writer_refuses_a_secret` writes an event with a live start's secret in its words, and one with a token of a known form
- **THEN** both turns are refused, and no refusal holds the value

### Requirement: The writer refuses a repeat

The writer SHALL refuse a turn whose cause, the id of what the turn comes from, the store already holds, and SHALL answer it with the events of the first turn. A repeat SHALL start no act (`every-act-of-flume-is-safe-to-repeat`).

#### Scenario: One request asked twice
- **WHEN** the unit test `the_writer_answers_a_repeat_as_the_first` drops a place two times with one request id
- **THEN** both answers are the same, the store holds one `PlaceEnded`, and the fakes record one close

### Requirement: Outside words are cleaned before they are decided on

Flume SHALL replace each host path and each secret in words that come from a person, an agent or a tool before it decides on them. Where that changed the words, or they are over 8000 characters, it SHALL keep the whole text in a file of the place, named in the event by its fingerprint. Words so cleaned SHALL always pass the writer.

#### Scenario: Any words
- **WHEN** the property test `cleaned_words_always_pass_the_writer` draws texts that hold paths, secrets and long lines
- **THEN** the writer takes each text once cleaned

#### Scenario: A question that names a file
- **WHEN** the unit test `a_question_with_a_path_keeps_its_whole_text` has an agent stop short with words that name a file under its worktree
- **THEN** the event names `<place>/` for the worktree, and the file that it names holds the words as the agent gave them

### Requirement: A material is written once

Flume SHALL write a secret, a prompt, resolved settings and each long text as a material: a file in the place's folder, named by its SHA-256 and readable by the host's user alone, before the event that names it. It SHALL never change such a file, SHALL read no state from it, and SHALL remove it with the place's folder.

#### Scenario: One text two times
- **WHEN** the test `a_material_is_written_once_for_its_user_alone` writes one text two times
- **THEN** one material stands under its fingerprint with mode 0600, and its content gives that fingerprint

### Requirement: Each place has one queue

`flume host` SHALL decide the messages of one place one at a time, each on the state that the message before it left. The queues of two places SHALL run side by side (`flume-host-decides-each-places-events-in-turn`).

#### Scenario: A stop and a retry at once
- **WHEN** the unit test `two_requests_at_once_are_decided_in_turn` asks for a stop and a retry of one place at one time
- **THEN** the second is decided on the state that the first left, and the place has at most one agent

#### Scenario: A slow act of another place
- **WHEN** the unit test `a_slow_act_holds_no_queue` lets one place's submit wait, and asks for a hold of that place and of another
- **THEN** both holds are answered while the submit still waits

### Requirement: Each act has an event before it and one after it

Flume SHALL write the event that begins an act before it starts the act, and SHALL write the act's end, a failure and a reached time limit among them. Each act SHALL have a time limit. An act that only reads SHALL need no event.

#### Scenario: An act that fails
- **WHEN** the unit test `each_act_that_waits_records_how_it_ended` makes each kind of act slow, failed and late in turn
- **THEN** the store holds one start and one end for each, and the end says which it was

### Requirement: A restart loses no request, act or news

`flume host` SHALL lose nothing that it answered as taken when it stops at any point. For an act that began and has no end it SHALL first look at what the act changes, and SHALL do the act again only where it did not happen (`an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated`).

#### Scenario: A stop before the event
- **WHEN** the unit test `a_stop_with_a_request_in_the_queue` stops `flume host` with a drop in the queue and no event of it
- **THEN** the asker is told that the request was not taken, and the same request asked again is taken once

#### Scenario: A stop before the act
- **WHEN** the unit test `a_stop_after_the_event_and_before_the_act` stops it once an act's start is written and its call is not made
- **THEN** the act is looked at after the restart, and is done once

#### Scenario: A stop before the outcome
- **WHEN** the unit test `a_stop_after_the_act_and_before_its_end` stops it once the call took effect and its end is not written
- **THEN** the act is not done again, and its end is written

#### Scenario: A stop before news is read
- **WHEN** the unit test `a_stop_with_news_not_read` stops it with an agent's message in the place's folder that it did not read
- **THEN** the message is read after the restart, and its change is written once

### Requirement: One place's start takes no room that another's took

`flume host` SHALL offer room to waiting stages through one queue of the host, to one place at a time, in the order that the host's queue gives them. It SHALL make the next offer only once that place started or declined, on a count of the runs that the stores then hold as open.

#### Scenario: One room and two places
- **WHEN** the unit test `one_room_is_given_once` lets two places wait for one room
- **THEN** the place first in line starts, and the other waits until that run ends

### Requirement: An event of the cloud's between a decision and its sync changes no act

An act SHALL wait for its event to be written on the host, and SHALL NOT wait for the cloud. Where the cloud orders another event before it, the place's state after the sync SHALL be what the events in that order give, and no act SHALL be done twice.

#### Scenario: A move answered while a drop syncs
- **WHEN** the test `an_event_of_the_clouds_before_a_sync_repeats_no_act` puts a member's move in the store's order between a drop's decision and its sync
- **THEN** the place reads dropped, the move is answered as not taken, and the fakes record one close

### Requirement: What a hook leaves in the place's folder is taken once

`flume host` SHALL take each message that a hook or a run's wrapper left in a place's folder as news of that place, and SHALL commit what it says once, under the message's id. At its start it SHALL take those that were left while it was stopped. It SHALL remove a message once its events are written or `decide` refused it. A message that does not read SHALL stay as it is, and SHALL be named with its path and why.

#### Scenario: Messages left while flume host was stopped
- **WHEN** the unit test `a_message_left_while_flume_host_was_stopped_is_committed_at_its_start` leaves each kind of message in a place's folder with no flume host, starts it, and starts it again
- **THEN** each message's change is in the store or the state once, and no message stands

#### Scenario: A message that does not read
- **WHEN** the same test leaves a file that is no message
- **THEN** the file stands byte for byte, and flume's log and `flume status` name its path and why

### Requirement: A start's hold is committed before its program starts

Flume SHALL commit the hold of each start, with the start's identity, its scope and the fingerprint of its secret, to the store of the host before the terminal starts the program (`flume-holds-each-start-by-its-secret-and-the-hosts-scope`).

#### Scenario: A stop before the open
- **WHEN** the unit test `a_starts_hold_is_committed_before_its_program_starts` stops flume host after each step of a start
- **THEN** each time the fake terminal logged an open, the store of the host already held that start's hold, no event holds the secret, and a hold with no start is ended at the next settle

### Requirement: A member's move is answered after its act

Flume SHALL claim a member's move in the turn that decides it, SHALL record it as taken in the turn that first changes the place for it, and SHALL answer it once, in the turn that ends its last act. It SHALL answer done only a move that was taken, after a restart too (`flume-host-does-a-members-move-once-while-its-question-takes-it`).

#### Scenario: A close that fails
- **WHEN** the unit test `a_move_is_answered_after_its_act` makes a member's retry of a stage whose agent must first be closed, and the close fails
- **THEN** the store holds the move claimed and not taken, and answered not done with the close's words

#### Scenario: A stop after the move was taken
- **WHEN** the same test stops flume host once the move is taken and before its answer, and starts it again
- **THEN** the move is answered done once, and its act ran once

### Requirement: A made place's first stage always starts or is held

Where a made place's first stage never began and nothing holds it or waits on it, Flume SHALL start it at the next news of the place, as the launch does (`a-settle-starts-a-live-places-first-stage-that-its-launch-did-not-start`).

#### Scenario: A first start that the store refused
- **WHEN** the unit test `news_starts_a_first_stage_that_never_began` refuses the commit of a launch's first start and then settles
- **THEN** the stage starts once, and a stage that a hold names is held instead
