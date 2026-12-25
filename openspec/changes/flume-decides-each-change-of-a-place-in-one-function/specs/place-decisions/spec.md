# Spec Delta

## Purpose

How Flume decides the changes of a place: one function that answers events or a refusal, one writer that every event goes through, one queue for each place, and the acts that run beside it.

## ADDED Requirements

### Requirement: One function decides a place's making, end and tidy

Flume SHALL decide the making of a place, its drop, its done, its tidy, the claim and the answer of a member's move, and each act's end in one function (`the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it`).

#### Scenario: Each request in each state
- **WHEN** the unit test `each_request_in_each_state_follows_the_table` gives the function a launch, a drop and a done in each state of a place
- **THEN** each answer is the events or the refusal that the design's table names

### Requirement: The function takes a state and one message

The function SHALL take the place's state and one message: a request, an act's end, an act with no recorded end, an event that another writer's store sent, or news, which holds no content. It SHALL answer the events to write with the acts to start, or a refusal with its reason, and SHALL make no call that waits.

#### Scenario: One message twice
- **WHEN** the unit test `the_same_state_and_message_give_the_same_answer` gives the function one state and one message two times
- **THEN** both answers are the same

### Requirement: A request that no state takes is refused

The function SHALL refuse a request that the place's state does not take. The refusal SHALL name the place and say why, and Flume SHALL write no event and start no act for it.

#### Scenario: A done of a kind that lands
- **WHEN** the unit test `a_refused_request_writes_nothing` declares a place done whose kind lands
- **THEN** the answer names the place and says that its kind lands, the store holds no new event, and the fakes record no call

### Requirement: An outcome is always recorded

Flume SHALL record what an act's end says happened, whatever was decided since the act began, and SHALL decide what follows on the place's state at that time (`an-act-is-done-only-after-its-event-is-committed`).

#### Scenario: A drop before the setup ends
- **WHEN** the unit test `an_outcome_after_a_drop_is_recorded` drops a place while its setup runs, and the setup then passes
- **THEN** the store holds the act's end after the place's end, and the tidy removes the place only after it

### Requirement: Every event goes through one writer

Flume SHALL write each event of a drive's store and of the store of the host through one function. A file outside it that commits to a store SHALL fail the repository's checks.

#### Scenario: A second way to a store
- **WHEN** `root:fence` runs on a tree where a file other than the writer calls a store's commit
- **THEN** it fails and names the file and the line

### Requirement: The writer refuses a host path

From version 10 on, the writer SHALL refuse a turn whose event of a drive holds an absolute path of a computer or a path from a home folder, and SHALL name the event and the field. An event of the store of the host SHALL hold a path only in a field that its schema types as a host path.

#### Scenario: A path in an event of a drive
- **WHEN** the unit test `the_writer_refuses_a_path` writes events whose fields hold `/Users/a/atlas`, `~/atlas` and `file:///srv/atlas`
- **THEN** each turn is refused naming its event and field, and the store holds none of its events

#### Scenario: A path in the store of the host
- **WHEN** the unit test `a_host_event_holds_a_path_only_in_its_path_field` writes `PlaceRegistered` with its folder, and `CluesShown` with a path in its clues
- **THEN** the first is written and the second is refused

### Requirement: The writer refuses a secret

From version 10 on, the writer SHALL refuse a turn whose event holds the secret of a start or a value shaped as a credential, in either store. The refusal SHALL name the event and the field and SHALL NOT repeat the value.

#### Scenario: A secret in an event
- **WHEN** the unit test `the_writer_refuses_a_secret` writes an event with a live start's secret in its words, and one with a token of a known form
- **THEN** both turns are refused, and no refusal holds the value

### Requirement: The writer refuses a repeat

The writer SHALL refuse a turn whose cause, the id of what the turn comes from, the store already holds, and SHALL answer it with the events of the first turn. A repeat SHALL start no act (`every-act-of-flume-is-safe-to-repeat`).

#### Scenario: One request asked twice
- **WHEN** the unit test `the_writer_answers_a_repeat_as_the_first` drops a place two times with one request id
- **THEN** both answers are the same, the store holds one `PlaceEnded`, and the fakes record one close

### Requirement: Outside words are cleaned before they are decided on

Flume SHALL replace each host path and each secret in words that come from a person, an agent or a tool before it decides on them for an event of version 10. Where that changed the words, or they are over 8000 characters, the event SHALL name a file of the place that holds the whole text by its fingerprint. Words so cleaned SHALL always pass the writer.

#### Scenario: Any words
- **WHEN** the property test `cleaned_words_always_pass_the_writer` draws texts that hold paths, secrets and long lines
- **THEN** the writer takes each text once cleaned

### Requirement: An event of an earlier version keeps its words

An event of an earlier version, `v4.Delivery` among them, SHALL keep its words as they were written, and the place's document SHALL keep no second copy for it.

#### Scenario: A message with a path
- **WHEN** the unit test `a_message_with_a_path_arrives_as_it_was_sent` messages a place with words that hold a path of the computer
- **THEN** its `v4.Delivery` holds the words byte for byte

### Requirement: A request with a secret is refused

Flume SHALL refuse a launch, a message, a retry and an answer whose words hold the secret of a start or a value shaped as a credential, before it writes anything. The refusal SHALL reach the asker, SHALL name the line that holds the value and the value's length, and SHALL NOT repeat the value. A whole `sha256-`, `sha384-` or `sha512-` hash, and a date and time that opens a run, SHALL NOT count as one. Flume SHALL never refuse the end of a stage for its words.

#### Scenario: Words with a token
- **WHEN** the unit test `a_request_with_a_secret_is_refused_and_nothing_is_written` asks each of these with a token of a known form in its words, and a message with a start's secret
- **THEN** each is refused, no refusal holds the value, and no store and no document changed

#### Scenario: The place of the secret in a long message
- **WHEN** the unit test `a_refused_request_says_the_line_and_the_length_of_the_secret` sends a message of three lines whose second holds a token of a known form
- **THEN** the refusal names line 2 and the token's length, and not the token

#### Scenario: A hash and a date and time
- **WHEN** the unit test `a_public_form_is_no_credential` reads a whole hash and a name that opens with a date and time, and then each with a secret after it
- **THEN** the first two pass, and the two with a secret are shaped as a credential

### Requirement: A material is written once

Flume SHALL write each text that an event names by its fingerprint as a material: a file in the place's folder, named by its SHA-256 and readable by the host's user alone, before that event. It SHALL never change such a file, SHALL read no state from it, and SHALL remove it with the place's folder.

#### Scenario: One text two times
- **WHEN** the test `a_material_is_written_once_for_its_user_alone` writes one text two times
- **THEN** one material stands under its fingerprint with mode 0600, and its content gives that fingerprint

### Requirement: Each place has one queue

`flume host` SHALL decide the messages of one place one at a time, each on the state that the message before it left. The queues of two places SHALL run side by side (`flume-host-decides-each-places-events-in-turn`).

#### Scenario: A drop and a retry at once
- **WHEN** the unit test `two_requests_at_once_are_decided_in_turn` asks for a drop and a retry of one place at one time
- **THEN** the second is decided on the state that the first left, and the place ends dropped with no agent

#### Scenario: A slow act of another place
- **WHEN** the unit test `a_slow_act_holds_no_queue` lets one place's setup wait, and asks for a change of priority of that place and of another
- **THEN** both are answered while the setup still runs

### Requirement: Each write of a place is a message of its queue

Flume SHALL make each commit of a place's events and each write of its document as a message of the place's queue, also where other code than the one function decided it. A write that such code decided SHALL name the version of the document that it read. The queue SHALL refuse it where the version has moved, and the code SHALL read and decide again. A file outside the listed ones that decides so SHALL fail the repository's checks.

#### Scenario: A write on a moved version
- **WHEN** the unit test `an_old_write_on_a_moved_version_is_decided_again` lets a drop be decided between the read and the write of a change of priority
- **THEN** the write is refused as moved, its second read finds the place's work over, and the place's priority stays as it was

#### Scenario: A new file that decides beside the function
- **WHEN** `root:fence` runs on a tree where a file that the rule does not list changes a place by a closure of its own
- **THEN** it fails and names the file and the line

### Requirement: A host acts only for the places that it registered

`flume host` SHALL run a queue, take up an unfinished act, start a stage and give room only for the places that its own store of the host registers. A launch SHALL register its place in its first turn. Of any other place in a drive's store it SHALL read the state alone: it SHALL write no event of it, start no act for it and not count its runs against the host's room.

#### Scenario: Two hosts on one drive
- **WHEN** the unit test `a_host_touches_no_place_of_another_host` runs two hosts on one drive, stops the first once an act of its place has begun and not ended, and starts the second, whose copy of the drive's store holds that place and that act
- **THEN** the second host's fakes record no call, not a look either, the drive's store holds no new event of the place, and the second host reads the place's state

#### Scenario: The first host comes back
- **WHEN** the same test then starts the first host again
- **THEN** it looks at the act and ends it once

### Requirement: Each act has an event before it and one after it

For each act that the function begins, Flume SHALL write the event that begins it before it starts the act, and SHALL write the act's end, a failure and a reached time limit among them. Each act SHALL have a time limit. An act that only reads SHALL need no event.

#### Scenario: An act that fails
- **WHEN** the unit test `each_act_that_waits_records_how_it_ended` makes each kind of act slow, failed and late in turn
- **THEN** the store holds one start and one end for each, and the end says which it was

### Requirement: Each try of an act has an id of its own

Where the function tries an act again after the act's end was recorded, it SHALL begin an act with a new id, and SHALL NOT use the id of an earlier try. The earlier end SHALL stay as it was. An act that a restart finds with no recorded end is the same act, and SHALL keep its id.

#### Scenario: A second try
- **WHEN** the unit test `a_second_try_of_an_act_has_an_id_of_its_own` lets each act that the function tries again fail once, such as `remove_place`, and lets the next try pass
- **THEN** the store holds two ids, each with its own `ActStarted` and `ActEnded`, and the first end still says that the act failed

#### Scenario: An act taken up after a restart
- **WHEN** the unit test `an_act_taken_up_after_a_restart_keeps_its_id` stops `flume host` between an act's start and its end, and starts it again
- **THEN** the store holds one id, with one `ActStarted` and one `ActEnded`

### Requirement: A restart loses no request, act or news

When `flume host` stops at any point, it SHALL lose no request that the function took and it answered, no act that the function began and no news of a place. For an act that began and has no end it SHALL first look at what the act changes, and SHALL do the act again only where it did not happen (`an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated`).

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

### Requirement: A member's move is answered after its act

Flume SHALL claim a member's move in the turn that decides it, SHALL record it as taken in the turn that first changes the place for it, and SHALL answer it once, in the turn that ends its last act. It SHALL answer done only a move that was taken, after a restart too (`flume-host-does-a-members-move-once-while-its-question-takes-it`).

#### Scenario: A close that fails
- **WHEN** the unit test `a_move_is_answered_after_its_act` makes a member's retry of a stage whose agent must first be closed, and the close fails
- **THEN** the store holds the move claimed and not taken, and answered not done with the close's words

#### Scenario: A stop after the move was taken
- **WHEN** the same test stops flume host once the move is taken and before its answer, and starts it again
- **THEN** the move is answered done once, and its act ran once

### Requirement: A place that waits on work goes on by itself

Where an answer to a place's question named work that comes first, the function SHALL keep the place waiting on that work, and SHALL go on with the answer's words once each named piece merged, or runs where the answer says. A look that finds the work not done SHALL write nothing. A place that waits so SHALL never be stalled (`a-members-move-on-a-places-question-is-an-event-in-flumes-store`, `each-wait-names-whom-or-what-it-waits-on`).

#### Scenario: Two pieces of work
- **WHEN** the unit test `a_place_goes_on_once_each_named_work_ended` gives the function a place that waits on two pieces of work, and looks that find neither done, then one merged, then both
- **THEN** the first look gives no event, the second ends one wait and starts nothing, and the third ends the other and goes on with the answer's words once

#### Scenario: A lease that was replaced
- **WHEN** the unit test `a_replaced_lease_ends_no_wait` lets the named work's place end as dropped because its lease was replaced, while its launch goes on in another place
- **THEN** the wait stays open, and it ends once the other place landed

### Requirement: A place asks again where the named work does not come

Where named work was dropped or came back, the function SHALL end that wait and ask the place's question again in one turn, with a new id and a new key. The other waits of the answer SHALL stay open until a newer answer ends them as replaced.

#### Scenario: Named work that is dropped
- **WHEN** the unit test `work_that_was_dropped_asks_the_question_again` drops one of two named pieces of work
- **THEN** the turn ends its wait as dropped and asks the question under a new id, nothing starts, and the other wait is open

### Requirement: An answer names only work that has a place

The function SHALL refuse an answer that names work with no place in the drive's store, live or ended, naming that work, and SHALL write no event for it (`each-wait-names-whom-or-what-it-waits-on`).

#### Scenario: Three names
- **WHEN** the unit test `an_answer_names_only_work_with_a_place` answers a question with a live place, then with a place that landed, then with a name that no place of the store has
- **THEN** the first two are taken, the third is refused naming it, no event is written for it, and the question stays open

### Requirement: No circle of waits stands

The function SHALL refuse an answer that names work whose own waits lead back to the place, naming the places on the way, and SHALL write no event for it. Where two computers closed a circle while out of touch, the wait that is later in the store's order SHALL end as a circle, and its place SHALL ask again.

#### Scenario: An answer that closes a circle
- **WHEN** the unit test `a_circle_of_waits_is_found` asks for a wait on a place that waits on a third, which waits on the first
- **THEN** the answer is refused naming the three, and no event is written

#### Scenario: A circle after a sync
- **WHEN** the unit test `the_later_wait_of_a_circle_ends` gives the function two places that wait on each other
- **THEN** only the later wait ends, as a circle, and its place asks its question again
