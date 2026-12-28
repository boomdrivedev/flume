# Spec Delta

## MODIFIED Requirements

### Requirement: flume host serves status and a subscription to it

After the hello, `flume host` SHALL answer `status` with one `document`
line, the answer of `flume --json status`, and close the connection. It
SHALL answer `subscribe` with a `document` at once and another at each
change of the answer, until the client closes the connection. Each ask
MAY name a place and ask each place's line. A line that flume host
cannot read SHALL get one `error` line, and the connection SHALL close
(flume-host-serves-status-and-its-subscription-on-its-socket).

#### Scenario: A status

- **WHEN** a client says its hello and asks `{"ask":"status","line":true}`
- **THEN** flume host answers its version, protocol and pid, then one `document` holding the answer, and closes the connection

#### Scenario: A subscription

- **WHEN** a client subscribes, the answer stays the same at one change, and then differs at five changes made together
- **THEN** the client gets the first document, nothing at the change with the same answer, and one document for the five changes

#### Scenario: Only an age grew

- **WHEN** the unit test `an_age_that_grew_sends_no_document` has a client subscribe, moves the host's clock by 30 seconds and names a place whose facts stay the same
- **THEN** the client gets no document, and a `status` asked then gives each age 30 seconds higher

#### Scenario: An ask it does not know

- **WHEN** a client asks `{"ask":"tidy"}`
- **THEN** flume host answers one `error` line naming the line, and closes the connection

### Requirement: flume host reads status again at each change

At each change, `flume host` SHALL read again the parts of its status that the change names and the host's own part, and no other place and no repository. Where the host's part shows that an agent of another place started or ended, that is a change of that place, and it SHALL be read too. The changes of two seconds SHALL make one read for a subscription (one-read-in-flight; flume-host-answers-status-from-the-status-it-keeps).

#### Scenario: Read again after a settle

- **WHEN** the resident settles a place while a client subscribes
- **THEN** that place is read again, and a document is sent where the answer changed

#### Scenario: One place of 200 changes

- **WHEN** the test `one_changed_place_of_200_is_the_one_place_read` has a client subscribe over 200 places in 30 repositories, naming the 30, and commits a change of one place
- **THEN** the client gets a document that holds the change, the facts of that one place are read once, the facts of the other 199 are not read, none of the 30 repositories is opened for its part, and the merge queue is asked about none of the other 29

#### Scenario: An exit in another place

- **WHEN** the unit test `an_exit_in_another_place_shows_in_the_same_document` changes place A after the agent of place B exited, which nothing told flume host of
- **THEN** the read after the change of place A finds the exit and reads place B too, and that same document holds the change of A and the exit of B

## ADDED Requirements

### Requirement: A subscription stays open however long nothing changes

`flume host` SHALL put no bound on how long a subscription waits for a change or for its client to close the connection. The bound on a client's hello and on its ask SHALL end with the ask (flume-host-serves-status-and-its-subscription-on-its-socket).

#### Scenario: A subscription with no change for minutes

- **WHEN** the unit test `a_quiet_subscription_stays_until_its_client_closes_it` has a client subscribe, the answer stays the same for three minutes on a paused clock, and then differs
- **THEN** the connection stays open, the client gets the new document on it, and flume host ends it once the client closes it

### Requirement: Each change names the parts of the status that it changed

A settle, a commit, a message and a file event in a place's folder SHALL name their place. A change of no place SHALL name the host's part, and one that does not say what it changed SHALL name every part (flume-host-answers-status-from-the-status-it-keeps).

#### Scenario: A change that names nothing

- **WHEN** the unit test `a_change_names_its_parts` is given a commit of a place, a commit of no place, a file event in a place's folder, one outside every place's folder, the open of a store, and a change that does not say what it changed
- **THEN** the first and the third name their place, the second and the fourth name the host's part, and the last two name every part

### Requirement: flume host keeps its status in parts

`flume host` SHALL keep the status that it read in parts: one for each place, one for each repository that a subscription or an ask names, and one for the host. It SHALL put the document of each ask together from them. A fact of a place that comes from other places or from the deliveries of a store SHALL be worked out as the document is put together (flume-host-answers-status-from-the-status-it-keeps).

#### Scenario: A document put together

- **WHEN** the test `the_document_from_the_parts_is_the_whole_reads` changes places, launches one, tidies one and confirms an end, and asks status after each: of every place, of one place, of each line, and with repositories named
- **THEN** each document equals the answer of one whole read of the core's at the same moment

#### Scenario: A place launched on a base place's branch

- **WHEN** the unit test `a_base_place_gives_a_new_place_without_being_read` launches a fix on the branch of a base place whose part is kept
- **THEN** the base place's status gives the fix on its branch, and the facts of the base place are not read again

### Requirement: A repository is read again only where its default branch moved

Where a change is heard in a repository that a part is kept of, `flume host` SHALL read the commit at which its default branch stands, as the host's copy holds it. It SHALL read the repository's binding and kinds again only where that is another commit than the one they were read at, or where they could not be read. No other change SHALL have them read again before the next round (status-reads-a-repositorys-binding-as-it-holds-its-default-branch-and-fetches-nothing).

#### Scenario: The default branch stands and then moves

- **WHEN** the unit test `a_repository_is_read_again_only_at_another_commit` hears a change in a repository whose default branch stands, then one after it moved, then one in another repository
- **THEN** its binding and kinds are read again after the second change alone, and the status gives the new revision

### Requirement: The merge queue is asked again only about the repository that changed

Between two rounds, `flume host` SHALL ask the merge queue about the repository of a place that a change names or whose agent started or ended, about one that a change was heard in, and about one that a client names with no part kept, and about no other. Of every other it SHALL give the answer as last read, each copy with its age. The places and the part of one repository SHALL share one ask (flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription, one-read-in-flight).

#### Scenario: A change heard in one of 30 repositories

- **WHEN** the unit test `a_heard_change_asks_the_merge_queue_about_its_repository_alone` hears a change in one of 30 repositories that a subscription names, while its default branch stands
- **THEN** the merge queue is asked about that repository alone, the document gives its new copies, and its binding and kinds are not read again

### Requirement: flume host reads every part at its start and once a minute

`flume host` SHALL read every part of its status once at its start, and again with the first round of its settles that begins a minute or more after the last such read began, the span its `--every` gives in place of the minute. A place, a repository or an end that no change named SHALL show by then (residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop).

#### Scenario: A word that was missed

- **WHEN** the unit test `a_missed_word_mends_within_the_minute` changes a place's facts and a repository's default branch with no word of either, on a paused clock
- **THEN** a subscriber gets no document before the minute's round, and gets one that holds both after it

#### Scenario: Rounds closer than a minute

- **WHEN** the unit test `every_part_is_read_once_a_minute_whatever_the_rounds` has the resident settle at ten changes heard within one minute
- **THEN** every part is read once in that minute

### Requirement: An answer holds each change before its ask and waits for no round

Each answer SHALL hold every change that `flume host` made or was told of before its ask. The ask SHALL wait only for the read of the parts that such a change named, and asks at one time SHALL share that read. It SHALL NOT wait for the minute's round to end, and what the round read SHALL never replace what a later read gave (a-read-holds-each-change-before-its-ask-and-waits-for-no-pass).

#### Scenario: An ask while the round runs

- **WHEN** the unit test `an_ask_after_a_change_waits_for_no_round` holds the round's read, commits a change of one place, asks status, and then lets the round end
- **THEN** the answer holds the change and comes while the round is held, and the status still holds the change once the round ended

#### Scenario: Asks after two changes

- **WHEN** the unit test `asks_at_once_share_one_read_and_a_change_reads_it_again` makes three asks at once after changes of two places, and a fourth after no change
- **THEN** the two places are read once each for the three asks, and nothing is read for the fourth
