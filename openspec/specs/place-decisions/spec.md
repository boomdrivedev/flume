# place-decisions Specification

## Purpose
How Flume decides each change of a place: one function that answers the events or a refusal, one queue for each place, the fold of a place's events that is its state, and the acts that run beside the queue.

What becomes of each kind of words:

| whose words | where they go | what becomes of them |
|---|---|---|
| a member's, signed: an answer, in one text or by parts, and what they ask back | the agent, and the events of the answer | whole to the agent; the event's copy cleaned until the page asks about a word that looks like a password |
| the same answer, as a fresh agent's instructions | `instructions` of `RetryRequested` and `StageStarted` | cleaned, and stays so; whole in the agent's prompt |
| a member's, signed: what they had picked as they ask back | the event of the asking back | cleaned until the page asks; whole in the move |
| a member's, signed: new words with a move, a message to an elaboration, a round's notes | the agent, by a message | whole, each line quoted; the words a note selects on one line |
| a member's, signed: an amendment | the drive's store and each agent of the unit | whole in both |
| a member's, signed: the brief of an offered launch | the agent, and the launch's event | whole to the agent; the event's copy cleaned |
| a person's, typed: `flume message` | the store of the host and the agent | whole in both |
| typed to a command, by a person or an agent: `flume retry --words`, `flume launch`, and the prompts and answers of `flume answered` | the agent, and the events | whole to the agent; the event's copy cleaned |
| typed to a command: `flume amend` | the drive's store and each agent of the unit | as a signed amendment |
| typed to a command: `flume answer` | the decision, and the events | refused also where a run only looks like a secret |
| an agent's: its question, its last words | events, notices and the next prompt | cleaned and cut in an event and a notice, the whole in a file |
| an agent's: a set of questions | the question's event | never changed; refused where it holds a path or a secret |
| a tool's: an error, a reason, a path | events | cleaned and cut, the whole in a file where the form names one |
| a tool's: git's words on a branch that stays | status and the log | secrets replaced, paths kept |
| a tool's: the name of a check | events | cleaned and shortened, with a digest |
| Flume's own: notices, an answer to a move, a decline | the drive's store | cleaned and cut |
| any, as a line of a notice or a terminal's label | a notice, a terminal | the first line, cut |

## Requirements

### Requirement: One function decides each change of a place

Flume SHALL decide each change of a place in one function. It SHALL take the place's state, one typed ask and the time, and SHALL answer the change with its answer, or that nothing changes. It SHALL make no call and read nothing outside (`the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it`).

#### Scenario: Each request in each state

- **WHEN** the engine scenario `today_answers_each_request_as_the_table_says` asks a launch, a drop, a done and each other request of a place in each state
- **THEN** each answer is the one that the design's table names, and a refused request changes nothing and calls nothing outside

### Requirement: An ask holds what was read outside

Where a decision needs a fact of the outside, as a branch's head or a terminal's answer, Flume SHALL read the fact before it asks, and the ask SHALL hold it. Where the place's version moved since the read, the ask SHALL be read and decided again.

#### Scenario: A version that moved

- **WHEN** the engine scenario "held state: a write refused because the version moved is read and decided again" moves a place between a read and its write
- **THEN** the ask is decided again on the state as it now stands

### Requirement: A place's state is the fold of its events

A place's state SHALL be the fold of its events in its drive's store and in the store of the host, whole. Flume SHALL keep no document of a place. A material or a file that an event names SHALL be read by its fingerprint, and a place with one that is gone or damaged SHALL read as no place, with why (`the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it`).

#### Scenario: A place read back

- **WHEN** the unit test `a_place_reads_back_from_its_events` takes a place through its life and folds its events after each step
- **THEN** each fold gives the state that the step decided

#### Scenario: After a restart

- **WHEN** the unit test `a_place_reads_the_same_after_flume_host_starts_again` reads a place through a core built anew over the same stores
- **THEN** the place reads as before

#### Scenario: A store that cannot be read

- **WHEN** the unit test `a_store_that_cannot_be_read_gives_no_place_and_names_its_drive` reads a place while its drive's store gives no answer
- **THEN** no place is given, and the words name the drive

### Requirement: A change with no event is refused

Flume SHALL fold the events that it made for a change before it commits them. Where they do not give the state that was decided, it SHALL refuse the change, naming the fact that no event says, and SHALL write nothing.

#### Scenario: A change with no reason

- **WHEN** the unit test `a_change_with_no_reason_is_refused` changes a state in a way that no act explains
- **THEN** the change is refused, and neither store holds a new event

### Requirement: An event guesses no reason

An event SHALL say who asked, why, and for which act only as the decision gives it. Where the decision gives none, Flume SHALL refuse the change. A fact that Flume does not know SHALL be null in the event, never a value made up.

#### Scenario: A launch that lacks a source

- **WHEN** a launch names recipients and not where they come from, or a base and not where it was read
- **THEN** it is refused, naming the fact, and no store holds an event of it

### Requirement: What no event says is read again

One list SHALL name each fact of a place that no event says, with where Flume reads it again: from the outside, or from the deliveries of a store. Flume SHALL hold such a fact in memory alone, and SHALL read it again after a start. No other fact SHALL differ after a start.

#### Scenario: A fact of the list

- **WHEN** the unit test `a_fact_that_no_event_says_is_told_as_lost` starts flume host again
- **THEN** each fact that memory alone held is told as lost, and every other fact reads as before

### Requirement: An event has the time of its write

Each event SHALL have the time at which Flume wrote it, which never runs behind the place's last event. What a decision read since the place's last event, and says by an event, SHALL stand at the event's time.

#### Scenario: An end read earlier in a pass

- **WHEN** a settle reads a run's end at one second and writes it at a later one
- **THEN** the run's end has the time of the write, and the place's state gives that time as the end's

### Requirement: A request that no state takes is refused

Flume SHALL refuse a request that the place's state does not take. The refusal SHALL name the place and say why, and Flume SHALL write no event and start no act for it.

#### Scenario: A done of a kind that lands

- **WHEN** the engine scenario `today_answers_each_request_as_the_table_says` declares a place done whose kind lands
- **THEN** the answer names the place and says that its kind lands, the store holds no new event, and the fakes record no call

### Requirement: An act's end is always recorded

Flume SHALL record what an act's end says happened, whatever was decided since the act began, and SHALL decide what follows on the place's state at that time (`an-act-is-done-only-after-its-event-is-committed`).

#### Scenario: A drop during an act

- **WHEN** a place is dropped while an act of it runs, and the act then ends
- **THEN** the store holds the act's end after the place's end, and the tidy removes the place only after it

### Requirement: The store's commit alone checks an event

Only the commit of the store SHALL check an event against its schema and refuse its contents. Flume SHALL hold no second check, and SHALL give the asker the commit's refusal.

#### Scenario: Each event of the definition

- **WHEN** the test `the_fields_are_read_from_the_schemas` reads which fields the commit checks
- **THEN** each comes from the schemas, and none from a list of Flume's

### Requirement: A store refuses a secret and a path

The commit SHALL refuse an event that holds the secret of a live start or a value shaped as a credential, in either store, and an event of a drive that holds a path of the computer. An amendment's words are the one exception for a path. The refusal SHALL name the event and the field and SHALL NOT repeat the value.

#### Scenario: Each store

- **WHEN** the test `each_store_refuses_a_secret_and_a_path` commits events with a secret and with a path to a store of a drive and to the store of the host
- **THEN** each secret is refused in both, each path in the drive's store, and no refusal holds the value

### Requirement: An amendment's words keep a path in a drive's store

The commit SHALL take a path of the computer in the words of an amendment and in what it says to change, in `v10.AmendmentKept`, and SHALL refuse a secret there all the same. No words that Flume writes by itself, such as an error or a command's output, SHALL have this exception.

#### Scenario: A path in an amendment's words

- **WHEN** the unit test `an_amendments_words_may_name_a_path` checks `v10.AmendmentKept` for a drive's store with a path in its words, in what to change and in a claim, and with a token and a start's secret beside the path
- **THEN** the first two are taken, each other is refused by its field, and no refusal holds the value

### Requirement: Outside words are cleaned before they are decided on

Flume SHALL replace each host path and each secret in words that come from an agent or a tool before it decides on them for an event of a drive. Where that changed the words, or they are over 8000 characters, the event SHALL name a file of the place that holds the whole text by its fingerprint. Words so cleaned SHALL always pass the commit.

#### Scenario: Any words

- **WHEN** the property test `cleaned_words_always_pass_the_writer` draws texts that hold paths, secrets and long lines
- **THEN** each text passes once cleaned

#### Scenario: Words over the most

- **WHEN** the unit test `words_over_the_most_are_cut_and_say_so` cleans words of more than 8000 characters
- **THEN** the event holds the first of them and says that they are cut, and names the file of the whole

### Requirement: What a person gave is handed on whole

The words that a member signed, or that a person typed to Flume, SHALL reach each agent letter for letter, a path and a run that only looks like a secret among them, or SHALL be refused before they are taken. Flume SHALL change no word of them after, and SHALL refuse none that it took before, whatever a later look finds in them. The place SHALL keep their whole.

#### Scenario: Words that look like a secret, and a path

- **WHEN** the engine scenario `question sets: what a member signed is handed on whole` has a member answer with a name that only looks like a secret and a path of a computer, once by parts and once in one text
- **THEN** the agent gets both letter for letter, the place reads back with them after a restart, and the signed move in the store is as it was

#### Scenario: Words typed to a command

- **WHEN** the engine scenario `question sets: words typed to a command reach the agent whole` answers an agent's question with such words, by `flume retry --words` and by `flume message`
- **THEN** the agent gets them letter for letter, and no event of the drive's store holds the path or the name

#### Scenario: A signed answer that a fresh agent carries

- **WHEN** the engine scenario `question sets: a signed answer that a fresh agent carries is whole in its prompt` has a member answer with such words once the agent that asked was let go
- **THEN** the fresh agent's prompt has them letter for letter, and the instructions of the retry and of the start have them cleaned

### Requirement: An event's words stand as given only where a look stood before them

The event's copies of an answer, a pick and an asking back that a member signed SHALL be cleaned as an agent's words are, until the page asks the member about a word that looks like a password before they sign and the published forms say that these words stand as given. From then on they SHALL stand as given. One constant SHALL decide it, and no setting. What was typed to a command, a brief, and the `instructions` of a retry and a start SHALL stay cleaned.

#### Scenario: The fields of an event

- **WHEN** the test `what_a_person_gave_names_fields_of_its_events` reads the fields in which a path may stand
- **THEN** they are an amendment's alone until then, and each other is a field of an answer or an asking back

### Requirement: A copy that is cut says where its whole stands

The event of a signed answer or asking back SHALL name the file of the whole where its copy differs. The copy of one part names none, and its whole stands in the member's move. A copy that is cut SHALL say so, that its whole stands in the file that `full_text_file` names, and how many characters were left out.

#### Scenario: Words that are cut

- **WHEN** the test `a_persons_words_say_where_their_whole_stands` makes an event's copy of a person's words of more than 8000 characters
- **THEN** the copy says at its end that it is cut, names the file of the whole, and says how many characters were left out

#### Scenario: Once the forms say so

- **WHEN** the test `a_persons_words_stand_as_the_forms_say` makes the copies with the forms that keep them as given, and with those that do not
- **THEN** the first copy holds the path and the run as they were given, the second has both replaced, and a sure secret is in neither

### Requirement: A message keeps its words

The words of a message to an agent or a role SHALL be in the store of the host exactly as they were sent, a path among them. Only a secret SHALL refuse them (`a-message-is-a-delivery-of-flumes-store-of-the-host`).

#### Scenario: A message with a path

- **WHEN** the unit test `a_message_with_a_path_arrives_as_it_was_sent` messages a place with words that hold a path of the computer
- **THEN** its delivery holds the words byte for byte

### Requirement: A request with a secret is refused

Flume SHALL refuse a launch, a message, a retry and an answer whose words hold a sure secret, that of a start or a value of a known form, before it writes anything. It SHALL refuse none for a run that only looks like a secret, but for a decision's answer from `flume answer`, which no member signed. The refusal SHALL reach the asker, name the line and the value's length, and SHALL NOT repeat the value. Flume SHALL never refuse the end of a stage for its words.

#### Scenario: Words with a token
- **WHEN** the unit test `a_request_with_a_secret_is_refused_and_nothing_is_written` asks each of these with a token of a known form in its words, and a message with a start's secret
- **THEN** each is refused, no refusal holds the value, and no store changed

#### Scenario: Words that only look like a secret
- **WHEN** the unit test `words_that_only_look_like_a_secret_are_refused_by_no_request` asks a message, a retry and a launch with a long name of letters of both cases and digits
- **THEN** the message is taken, and no other is refused for its words

#### Scenario: A likeness in an answer from a command line
- **WHEN** the unit test `an_answer_from_a_command_line_is_refused_for_a_likeness_too` answers a decision with such a name in its second line
- **THEN** the refusal says that line 2 holds what looks like a secret, gives its length, and does not repeat it

#### Scenario: A secret behind a likeness
- **WHEN** the unit test `a_refusal_names_the_sure_secret_and_not_what_looks_like_one` sends a message whose first line holds such a name and whose second holds a token
- **THEN** the refusal names line 2 and the token's length

#### Scenario: The place of the secret in a long message
- **WHEN** the unit test `a_refused_request_says_the_line_and_the_length_of_the_secret` sends a message of three lines whose second holds a token of a known form
- **THEN** the refusal names line 2 and the token's length, and not the token

### Requirement: A public form is no credential

A whole `sha256-`, `sha384-` or `sha512-` hash, and a date and time that opens a run, SHALL NOT count as a value shaped as a credential.

#### Scenario: A hash and a date and time
- **WHEN** the unit test `a_public_form_is_no_credential` reads a whole hash and a name that opens with a date and time, and then each with a secret after it
- **THEN** the first two pass, and the two with a secret are shaped as a credential

### Requirement: A material is written once

Flume SHALL write each text that an event names by its fingerprint as a material: a file in the place's folder, named by its SHA-256 and readable by the host's user alone, before that event. It SHALL never change such a file, SHALL read no state from it, and SHALL remove it with the place's folder.

#### Scenario: One text two times
- **WHEN** the test `a_material_is_written_once_for_its_user_alone` writes one text two times
- **THEN** one material stands under its fingerprint with mode 0600, and its content gives that fingerprint

### Requirement: Each place has one queue

`flume host` SHALL decide the asks of one place one at a time, each on the state that the ask before it left. The queues of two places SHALL run side by side, and no act SHALL hold a queue while it runs (`flume-host-decides-each-places-events-in-turn`).

#### Scenario: A slow merge queue

- **WHEN** the test `a_place_held_at_its_merge_queue_holds_no_other_place` holds one place at its merge queue and settles another
- **THEN** the other place is settled while the first is held

#### Scenario: An act beside another place's settle

- **WHEN** the test `an_act_on_a_place_settles_it_while_another_places_settle_runs` asks an act of a place while the settle of another runs
- **THEN** the act is answered before that settle ends

### Requirement: A write's events are committed together

The events of one write for the store of the host SHALL be committed first and those for the drive's store last, with the delivery of each end that the write records. The write SHALL count once the drive's store holds its events: before that no asker SHALL be answered yes and no act SHALL start.

#### Scenario: An end and its delivery

- **WHEN** the unit test `an_ends_delivery_is_committed_with_the_write_that_records_it` delivers a stage
- **THEN** one commit of the drive's store holds the run's end and then its delivery

#### Scenario: A write the store refuses

- **WHEN** the engine scenario "drive store: a settle's commit of a lost stage that the store refuses leaves nothing of it, the refusal in flume host's log, and the next settle commits it whole" refuses a commit
- **THEN** the place reads as before, no act starts, and the next settle commits the whole

### Requirement: A host acts only for the places that it registered

`flume host` SHALL run a queue, do an unfinished act, start a stage and give room only for the places that its own store of the host registers. Of any other place in a drive's store it SHALL write no event and start no act, and SHALL not count its runs against the host's room.

#### Scenario: A place this host does not hold

- **WHEN** a member's move names a place that the drive's store holds live and that this host does not register
- **THEN** flume host does nothing for the move, and commits no answer of it

### Requirement: Each act has an event before it and one after it

For each act that changes the outside, Flume SHALL commit `ExternalCallStarted` before it starts the act, and `ExternalCallFinished` with how it ended: done, failed, at its time limit, or not known. Each act SHALL have a time limit. An act that only reads SHALL have no event (`an-act-is-done-only-after-its-event-is-committed`).

#### Scenario: A start of an agent

- **WHEN** the engine scenario "drive store: a start commits StageStarted of its run in the write of the start, before the terminal's open" starts a stage
- **THEN** the store holds the run's start and the act's start before the terminal is called

#### Scenario: A teardown that is refused

- **WHEN** the engine scenario "tidy: a teardown the fake place refuses keeps the place, after its one remove" refuses a remove
- **THEN** the act ends failed with the words of the refusal, and the place stands

### Requirement: An act that its asker still does has no other end

At the time limit of an open, a close or a hand of words, Flume SHALL write nothing, since whoever asked for it still makes the call. An open whose asker is done and whose end the store refused SHALL be written by the place's settle as one with no answer, and its start SHALL hold its room (`each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one`).

#### Scenario: An open past its limit

- **WHEN** the test `an_agent_that_opens_past_its_limit_is_the_stages_one_agent` has the terminal give no answer to an open for twice the open's limit, with a settle and a retry of its stage after it
- **THEN** the stage is starting, the act has no end, and no second agent is opened

#### Scenario: An open whose end the store refused

- **WHEN** the engine scenario "late opens: an_open_whose_end_the_store_refused_is_ended_by_a_settle" has the store refuse the end of an open that the terminal made, and settles once the store takes it
- **THEN** the stage is never begun, its agent holds its room, and a retry opens no second agent

### Requirement: Each try of an act has an id of its own

Where Flume tries an act again after its end was recorded, it SHALL begin an act with a new id. The earlier end SHALL stay as it was.

#### Scenario: A remove tried again

- **WHEN** the engine scenario "tidy: a place read gone is removed through the place seam all the same, kept while that remove is refused and removed by the next settle" refuses a remove once
- **THEN** the store holds two acts, each with its own start and end, the first failed and the second done

### Requirement: An act that a stop cut off is looked at first

For an act that began and has no recorded end, `flume host` SHALL first look, after a start, at what the act changes, and SHALL record the end that it reads. An act SHALL be done again only where it did not happen, by Flume or by its asker as the next requirement says (`an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated`).

#### Scenario: Each act at each stop

- **WHEN** the engine scenario "stops: each act of a place that a stop of flume host cuts off is looked at when it comes back, done once, or again where a repeat changes nothing, and leaves the place as the act with no stop does" stops flume host before the event, before the run and before the end of each kind of act
- **THEN** each act but a setup and a removal is done once, and the place ends as it does with no stop

### Requirement: A setup and a removal that a stop cut off run again whole

A setup or a removal with no recorded end SHALL run again, whole, with no look first, since a repeat of either changes nothing. A setup that a retry asked for SHALL do so before its stage starts. One recorded as done SHALL NOT run again. A setup whose failed step is recorded, or that ran past its limit, SHALL NOT run again by itself, and its stage SHALL wait on a retry unless its kind starts unready.

#### Scenario: A setup cut off before its end

- **WHEN** that scenario of the stops stops flume host before the end of a launch's setup, of a retry's setup and of a removal
- **THEN** each is done twice, and the place ends as it does with no stop

#### Scenario: A setup past its limit

- **WHEN** the test `a_setup_past_its_limit_waits_on_a_retry_after_a_stop` lets a setup run past its limit, and starts flume host again
- **THEN** no setup runs by itself, the first stage waits on readiness with the words of the limit, and a retry sets the place up and starts the stage

### Requirement: Nothing of a place starts beside its setup

While a setup of a place runs, Flume SHALL refuse another setup, a retry and the start of any stage. In a place whose setup failed and whose kind does not start unready, a retry of any stage, an agent's or a command's, SHALL set the place up first. Where the store refuses the end of a setup, its asker SHALL be told so, and the next settle SHALL run it again.

#### Scenario: A second retry during a setup

- **WHEN** the engine scenario "stops: a settle and a second retry of a place whose setup a retry runs start no agent and no second setup, the second retry refused, and the first starts one agent once the setup passed" asks both while the first retry's setup runs
- **THEN** the second retry is refused, one setup runs, and one agent starts once it passed

### Requirement: Who does a cut-off act again

Flume SHALL do again by itself the making of a launch with an id, a setup, a hibernation's close, a submission and a removal. For an agent's open, words handed over and a take of the base it SHALL wait for the asker, since Flume cannot tell that the act never ran, and the place SHALL say so.

#### Scenario: An open that may have run

- **WHEN** flume host stops after the event of an agent's open and before its end, and the terminal holds no agent when it starts again
- **THEN** no agent is opened by itself, the place waits on its caller, and a retry opens one

### Requirement: An event of the cloud's between a decision and its sync changes no act

An act SHALL wait for its event to be written on the host, and SHALL NOT wait for the cloud. Where the cloud orders another event before it, the place's state after the sync SHALL be what the events in that order give, and no act SHALL be done twice.

#### Scenario: A move answered while a drop syncs

- **WHEN** the engine scenario `an_event_of_the_clouds_before_a_sync_repeats_no_act` puts a member's move in the store's order before a drop's own events
- **THEN** the place reads dropped, the move is answered not done, and the agent is closed once

### Requirement: What a hook leaves in the place's folder is taken once

`flume host` SHALL take in each message that a hook or a run's wrapper left in a place's `messages/` folder, and SHALL commit what it says once, under the message's id. At its start it SHALL take in those left while it was stopped, and once a settle reads a place's agent exited it SHALL take in those of that place before it judges the start. It SHALL remove a message once its events are written or it is refused.

#### Scenario: Messages left while flume host was stopped

- **WHEN** the test `a_message_left_while_flume_host_was_stopped_is_committed_at_its_start` leaves each kind of message with no flume host, and starts it
- **THEN** each message's change is in the store once, and no message stands

#### Scenario: A message taken in again

- **WHEN** the test `a_message_taken_in_again_after_a_stop_changes_nothing` puts a message back that was taken in
- **THEN** nothing changes

### Requirement: What a hook says of a start that is over goes to that start's record

A hook never holds its agent up, so what it says can come once its start is over (`each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`). `flume host` SHALL write it to that start's own record, and SHALL NOT refuse it for that.

#### Scenario: A hook's word of a start that a retry replaced

- **WHEN** the test `a_limit_told_after_a_retry_marks_the_account_alone` has the hooks of a replaced start leave their words
- **THEN** `flume host` takes them in, and the limit they tell of reaches the start's account

### Requirement: A message that does not read is named

A message in a place's folder that does not read, or that waits since its events could not be written, SHALL stay as it is, and status SHALL name it in the place's `cannot_read` with its path and why, read again at each look.

#### Scenario: A file that is no message

- **WHEN** a file that is no message stands in a place's `messages/` folder, and status is asked
- **THEN** the file stands byte for byte, and the place's `cannot_read` names its path and why

### Requirement: One table says where each fact of a place lives

Flume SHALL hold one table, to read by, that names for each fact of a place's state the event and the field, the material or the value worked out at a read that it comes from.

#### Scenario: Every fact has a home

- **WHEN** the test `each_fact_of_a_place_has_one_home` compares the table with every field of a place's state
- **THEN** each field has one row and each row names a field, those of an amendment and of its receipts among them, and the 8 rows for facts that events alone say are apart

### Requirement: A place of an older Flume keeps each of its waits

A place that is written whole from an older Flume's record SHALL keep each wait of the record by the event that says when such a wait began, at the time that the record gives. What waits for the caller's word in the record SHALL wait on the place's caller, with its own words (`each-wait-names-whom-or-what-it-waits-on`).

#### Scenario: A submission that waited for its caller

- **WHEN** the test `a_taken_submission_that_waits_for_its_caller_keeps_its_words_and_since_when` writes a place whose submission waited long before
- **THEN** the place reads the same words and the same time, also once `flume host` started again

#### Scenario: A stage that waited for its caller

- **WHEN** the test `a_stage_that_waited_for_its_caller_under_an_older_flume_keeps_its_words` writes a place from a record with a stage that waited so
- **THEN** the stage waits on the place's caller, with the same words and since the same time

### Requirement: A record that cannot be written whole is refused with what to do

A record of an older Flume with a wait for the caller at what the place has not come to, or that has a fact that no event gives by itself, SHALL be refused by a sentence that says what to do first, with nothing written.

#### Scenario: A wait at a later stage

- **WHEN** the test `a_wait_at_what_a_place_has_not_come_to_is_refused_with_what_to_do` reads a record with a wait at a stage or a submission that the place has not come to
- **THEN** the record is refused, and the refusal says when the place can be taken
