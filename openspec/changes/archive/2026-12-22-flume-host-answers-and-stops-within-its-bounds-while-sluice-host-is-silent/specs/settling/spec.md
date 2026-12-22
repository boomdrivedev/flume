# Spec Delta

## ADDED Requirements

### Requirement: A stop of flume host ends each wait on the merge queue

At a stop, flume host SHALL end each wait on an answer of the merge queue's resident: each settle's, status read's, claim's, submitter's act's and fetcher's, and its subscription's. The call that waited SHALL end there, recording no refusal, and no call SHALL ask the merge queue after. flume host SHALL then write why it ends (`no-wait-on-another-tool-holds-a-resident-past-its-bounds`, `a-resident-writes-why-it-ends`).

#### Scenario: A submit waiting at a stop

- **WHEN** the unit test `a_stop_ends_a_settle_that_waits_on_its_merge_queue` has a watch's settle submit a fix whose submit waits at the fake merge queue, and stops the resident's tasks
- **THEN** the tasks end within 2 seconds, and the fix's held state reads submitting, with no submit counted, no verdict and no end to its recipients

#### Scenario: flume host stopped while sluice host is silent

- **WHEN** the end-to-end test `flume_host_stops_while_its_merge_queue_is_silent` serves flume host beside a stand-in sluice host that answers each hello and no ask, asks the status of a repository that binds sluice, and sends flume host a SIGTERM while the stand-in holds the ask
- **THEN** flume host exits within 10 seconds, under launchd's 20, and its log's last line ends with `flume host: ends: signal SIGTERM`

### Requirement: A stop of flume host waits for no idle client

At a stop, flume host SHALL end each connection that waits for its client's hello or ask, and SHALL give a client 2 seconds at most to take the line that flume host is writing to it (`no-wait-on-another-tool-holds-a-resident-past-its-bounds`).

#### Scenario: A client that says nothing

- **WHEN** the unit test `a_stop_waits_for_no_idle_client` has one client connect and say nothing, a second say its hello and ask nothing, and a third read none of a status larger than the socket's buffers, and stops the server
- **THEN** the server ends within 3 seconds

### Requirement: flume host marks at its start what its last run left unanswered

When flume host starts, before it answers its socket, it SHALL mark each submit and each take that a place's held state says is being asked as cut off, since flume host alone asks them and its last run ended before their answer. It SHALL ask the merge queue nothing to do so. A place whose submit is marked cut off SHALL be pending, whatever holds its submission (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`, `a-settle-reads-only-the-places-where-something-is-pending`).

#### Scenario: A submit left at a stop

- **WHEN** the unit test `the_start_marks_each_ask_its_last_run_left` holds a fix marked submitting, a base place marked asking a take and a fix with neither, and runs the mark
- **THEN** the first two are marked cut off and pending, the third is unchanged, and the fake merge queue was asked nothing

### Requirement: A submit cut off goes on from the merge queue's records

The next settle of a place whose submit was cut off SHALL read the merge queue's records of its branch first. An entry there that was not there before that submit SHALL become the place's submission, counted once, with no submit more. Where there is none, flume SHALL submit the place again. Where the records cannot be read, it SHALL do neither, and the settle after SHALL read them again (`an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it`).

#### Scenario: The merge queue made the entry

- **WHEN** the engine scenario `submit: a submit a stop cut off is taken from the merge queue's records, or asked again where they hold none` stops a fix's submit at the fake merge queue, which makes its entry all the same, starts the host again, and settles twice while the records cannot be read and once they can
- **THEN** the first of those settles changes nothing, the next makes the entry the fix's submission, counted once, the fake merge queue was given one submit, and the entry's landing ends the fix's work

#### Scenario: The merge queue never got it

- **WHEN** the same scenario stops the submit of another fix before the fake merge queue makes anything of it, starts the host again and settles
- **THEN** the fix is submitted, counted once, with no verdict and no wait on its caller

### Requirement: An entry the merge queue gives back stays the place's own

Where the merge queue answers a submit with the entry that was the branch's newest before it, as it does for a submit asked again at the same head, that entry SHALL be the place's submission, and flume SHALL never hold it as an earlier submission of the branch, which the place does not read as its own (`an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it`).

#### Scenario: A submit asked again at one head

- **WHEN** the engine scenario `submit: an entry the merge queue gives back stays the place's submission` retries the submission of a fix whose entry waits, the fake merge queue giving the same entry back, and the entry then lands with no outcome in the fix's inbox
- **THEN** status gives that entry as the fix's submission after the retry, and the next settle ends the fix's work, landed

## MODIFIED Requirements

### Requirement: flume host settles the place a hook asks for

After the hello, `flume host` SHALL answer `settle` with one `taken`
line and close the connection. The ask names a place by its location.
Then flume host SHALL settle that place itself. A settle that started
SHALL end before flume host ends, at its last step or where the stop
ends its wait on the merge queue (121, one-resident-per-tool,
nothing-detached, workers-end-with-their-owner,
a-session-in-a-herdr-pane-is-herdrs-child-and-flume-owns-its-place).

#### Scenario: A settle with no wait

- **WHEN** a client asks `{"ask":"settle","place":"/p"}`
- **THEN** flume host answers `taken`, closes the connection, and settles `/p` one time without a read of its agent
