# Spec Delta

## ADDED Requirements

### Requirement: flume host keeps each amendment that the cloud sends

`flume host` SHALL take each `v10.Amendment` for a place that it holds, by its id in the store of the drive that the message names, where the account's attachment names that drive, and SHALL keep it as `flume amend` does, whole. It SHALL take the amendments of one connection in the order that they came.

#### Scenario: Two amendments from the cloud

- **WHEN** the test `amendments_from_the_cloud_are_kept_in_order` has a stand-in cloud send two amendments of a place that waits for room
- **THEN** the place holds both in that order, each equal to what was sent, and each is answered `kept`

#### Scenario: A drive of another account

- **WHEN** the test `an_amendment_of_a_drive_not_attached_is_left` has the cloud of one account send an amendment that names a drive of another account
- **THEN** nothing is kept, one line names the account and the place, and no answer is sent

### Requirement: flume host answers each amendment by its id

`flume host` SHALL answer an amendment by its id with `v10.AmendmentAnswered`, on the connection that it came by, as `flume amend` answers it. It SHALL send `kept` only once the store holds the amendment, and SHALL answer one sent again in the same way. The amendments after one that is not kept SHALL be taken. For a place that it holds no more it SHALL answer what the drive's store says of the place, and SHALL say `landed` or `ended` only where the store shows that end.

#### Scenario: Each answer

- **WHEN** the test `each_answer_to_an_amendment_goes_to_the_cloud` sends an amendment of a running place, of a submitted place, of a landed place and of a dropped place
- **THEN** the answers are `kept` not queued, `kept` queued, `refused` `landed` and `refused` `ended`, each with the amendment's id

#### Scenario: Sent again on the next connection

- **WHEN** the test `an_amendment_sent_again_is_answered_again` drops the connection before the answer is read, and the cloud sends the amendment again on the next one, and once more after the place landed and the host let go of it
- **THEN** each is answered `kept`, and the place holds it once

#### Scenario: One that is not kept, and the next

- **WHEN** the test `an_amendment_not_kept_is_answered_and_the_next_is_kept` has the cloud send an amendment with a token in its words, one that follows it, and one that follows none
- **THEN** the answers are `not_kept` for `secret_in_words`, `not_kept` for `follows`, and `kept`, and no frame and no line holds the token

### Requirement: A fault of the computer gets no answer

Where a fault of the computer keeps flume host from taking an amendment, it SHALL send no answer and SHALL say one line with the place, the id and why, and no words of the amendment. Such a fault is a store that refuses the commit, a place that this host does not hold and whose work goes on, one that its copy of the store does not know, since the copy can be behind, or a cloud that did not name version 10 in `v4.Spoken`. The socket SHALL stay open, and one sent again later SHALL be taken anew.

#### Scenario: A store that refuses the commit

- **WHEN** the test `an_amendment_the_store_refuses_gets_no_answer` has the drive's store refuse the commit, and later take it when the amendment is sent again
- **THEN** no answer is sent the first time and one line names the place and the id, and the second time the answer is `kept`

#### Scenario: A place on another computer

- **WHEN** the test `an_amendment_of_a_place_elsewhere_gets_no_answer` has the cloud send an amendment of a place that the drive's store holds, whose work goes on and which another host made
- **THEN** no answer is sent, and one line names the place and says that this computer does not hold it

#### Scenario: A place that the store does not know

- **WHEN** the test `an_amendment_of_a_place_the_store_does_not_know_gets_no_answer` has the cloud send an amendment of a place that this computer's copy of the drive's store does not know, and send it again once the copy shows that the place was dropped
- **THEN** no answer is sent the first time and one line names the place and the id and says that the copy does not know the place, and the second time the answer is `refused` `ended`

### Requirement: The host says that it takes amendments

`flume host` SHALL send `v10.Amendments` with `takes` true once on each connection, under a new id, at the first `v4.Spoken` there that names 10, after the `v10.Terminals` due there and before it answers any amendment. To a cloud that does not name 10 it SHALL send none (`each-tool-offers-only-schema-versions-the-cloud-speaks`).

#### Scenario: An amendment right after the spoken versions

- **WHEN** the test `a_host_that_answers_an_amendment_has_said_that_it_takes_them` has a stand-in cloud send `v4.Spoken` naming 1 to 10 two times and, with no wait, a `v10.Amendment`
- **THEN** it reads one `v10.Amendments`, whose `takes` is true, before it reads `v10.AmendmentAnswered`, and reads one more under another id on the next connection

#### Scenario: A cloud that does not name version 10

- **WHEN** the same test's cloud sends `v4.Spoken` naming 1 to 9
- **THEN** it reads no `v10.Amendments`

### Requirement: A cloud that does not know the message closes the socket until a restart

Where a cloud names version 10 and closes the socket with `1008` at `v10.Amendments`, `flume host` SHALL do as at each such close: say one line with the account and why, and open no socket for the account until its `host.toml` is written again or `flume host` starts again. The places on the computer SHALL go on.

#### Scenario: An older cloud, then a newer one

- **WHEN** the test `an_older_cloud_closes_at_the_message_and_a_restart_mends_it` has a stand-in cloud close with `1008` at `v10.Amendments`, and later has flume host start again with a cloud that reads it
- **THEN** one line names the account and the close, no connection comes until the restart, and after it the socket stays open

## MODIFIED Requirements

### Requirement: A frame of the cloud's that flume host does not take is left unread

`flume host` SHALL leave unread a frame of the cloud's that is not text holding one JSON object with exactly `id`, `name` and `args`, whose `args` its schema refuses, or that names a message other than `v2.Drives`, `v3.DriveRepositories`, `v4.Spoken`, `v7.DriveFollows`, `v8.Drives`, `v10.RelayAsked`, `v10.RelayKeys`, `v10.RelayLeft` and `v10.Amendment`. It SHALL say one line naming the account and the check, once on a connection for each name it does not take. The socket SHALL stay open.

#### Scenario: Frames left unread, then one read

- **WHEN** an account's socket reads a binary frame, a frame naming `v3.Drives`, a `v2.Drives` whose drive has an empty id, and then a `v2.Drives` naming `atlas`
- **THEN** three lines name the account and the check of each, the socket stays open, and the account's `host.toml` names `atlas` alone

#### Scenario: A drive's repositories that do not read

- **WHEN** an account's `host.toml` names `atlas`, and its socket reads `v3.DriveRepositories` naming `atlas` with `flume`, and then `v3.DriveRepositories` naming `atlas` with `madswan/tools`
- **THEN** one line names the account and the check of the first, the socket stays open, and the file gives `atlas` `madswan/tools` alone

#### Scenario: Spoken versions that do not read

- **WHEN** an account's socket reads `v4.Spoken` naming a version of 0, and then `v4.Spoken` naming 1, 2, 3 and 4
- **THEN** one line names the account and the check of the first, the socket stays open, and after the second the connection sends `v4.Capacity`

#### Scenario: Follows that do not read, and follows of version 6

- **WHEN** the test `follows_that_do_not_read_are_left_unread` has an account's socket, on a host whose `[host] sources` names `atlas`, read `v7.DriveFollows` naming `atlas` with a follow whose id is `FOLLOW-1`, then `v6.DriveFollows` naming `atlas`, then `v7.DriveFollows` naming `atlas` with one follow that reads
- **THEN** two lines name the account and the check of the first two frames, the socket stays open, and the fake inbox logs one ask, naming the third frame's follow

#### Scenario: Drives with stores that do not read, and a drive's phases

- **WHEN** an account's `host.toml` gives `atlas` stores, and its socket reads `v8.Drives` naming `atlas` with a store `No Store`, then `v8.DrivePhases` naming `atlas` three times, then `v8.Drives` naming `atlas` with `flume` and `timber`
- **THEN** one line names the account and the check of the first frame, one line those of the three `v8.DrivePhases`, the socket stays open, and the file gives `atlas` `flume` and `timber`

### Requirement: Each frame is one message of a version flume host speaks

Each frame that `flume host` sends SHALL be text holding one JSON object with exactly `id`, a string of 1 to 128 characters, `name`, the full name of a message that the schema has the host send, and `args`, which that message's JSON Schema takes. The messages of version 10 that it sends SHALL be `Terminals`, `RelayOffered`, `RelayRefused`, `RelayScreen`, `RelayEnded`, `Amendments` and `AmendmentAnswered`. `flume host` SHALL send no other frame but pings, pongs and a close.

#### Scenario: A frame read by its schema

- **WHEN** a stand-in cloud reads the first frame of a socket
- **THEN** it is text, its object holds `id`, `name` and `args` alone, `name` is `v1.Capacity`, and `args` passes version 1's `Capacity.schema.json`

#### Scenario: A frame of version 2 read by its schema

- **WHEN** a stand-in cloud that sent `v2.Drives` reads a `v2.Repositories` frame of the socket
- **THEN** it is text, its object holds `id`, `name` and `args` alone, and `args` passes version 2's `Repositories.schema.json`

#### Scenario: A frame of version 4 read by its schema

- **WHEN** a stand-in cloud that sent `v4.Spoken` naming 4 reads a `v4.Capacity` frame of the socket
- **THEN** it is text, its object holds `id`, `name` and `args` alone, and `args` passes version 4's `Capacity.schema.json`

#### Scenario: A frame of version 5 read by its schema

- **WHEN** a stand-in cloud that sent `v4.Spoken` naming 5 reads a `v5.Versions` frame of the socket
- **THEN** it is text, its object holds `id`, `name` and `args` alone, and `args` passes version 5's `Versions.schema.json`

#### Scenario: A frame of version 9 read by its schema

- **WHEN** a stand-in cloud that sent `v4.Spoken` naming 9 reads a `v9.Kinds` frame of the socket
- **THEN** it is text, its object holds `id`, `name` and `args` alone, and `args` passes version 9's `Kinds.schema.json`

#### Scenario: An answer to an amendment read by its schema

- **WHEN** the test `each_answer_to_an_amendment_goes_to_the_cloud` has a stand-in cloud that sent `v4.Spoken` naming 10 send a `v10.Amendment` and read the answer
- **THEN** it is text, its object holds `id`, `name` and `args` alone, and `args` passes version 10's `AmendmentAnswered.schema.json`
