# standing-follows Specification

## Purpose
How flume host turns each drive's standing follows, which the cloud tells it of as `v7.DriveFollows`, into the sources of the drive's settings on the host that runs the drive's sources, through the host's inbox (`a-drive-follows-releases-by-one-choice-and-one-yes`).

## Requirements

### Requirement: A drive's follows go to the inbox only on the host that runs its sources

At each `v7.DriveFollows` on an account's socket, `flume host` SHALL hand the drive's follows to the host's inbox only where the account's `host.toml` names the drive and `[host] sources` names it, as the configuration stands. It SHALL hand nothing for a drive that `sources` does not name, and say nothing of it. It SHALL write no file of its own for the frame.

#### Scenario: A drive the host runs the sources of

- **WHEN** the test `a_drives_follows_go_to_the_inbox_of_the_host_that_runs_its_sources` in `crates/flume/tests/end_to_end/socket.rs` has a stand-in cloud send `v7.DriveFollows` naming `atlas` with one follow reading `madswan/web`, to an account whose `host.toml` names `atlas`, on a host whose `[host] sources` names `atlas`, over the fake inbox
- **THEN** the fake inbox logs one ask naming `atlas` with that follow, its id, its channel, `madswan/web` and its package, and no file under the scratch host's folders is written

#### Scenario: A drive whose sources another host runs

- **WHEN** the same test's stand-in sends `v7.DriveFollows` naming `boreas`, which the account's `host.toml` names and `[host] sources` does not
- **THEN** the fake inbox logs no ask naming `boreas`, and no line names `boreas`

### Requirement: Follows of a drive that host.toml does not name are kept nowhere

A `v7.DriveFollows` naming a drive that the account's `host.toml` does not name SHALL be handed nowhere. `flume host` SHALL say one line naming the account and the drive, and the socket SHALL stay open.

#### Scenario: A drive the file does not name

- **WHEN** the test `the_follows_of_a_drive_host_toml_does_not_name_are_kept_nowhere` has a stand-in cloud send `v7.DriveFollows` naming `drv-x` to an account whose `host.toml` names `atlas` alone, on a host whose `[host] sources` names `drv-x`
- **THEN** the fake inbox logs no ask, one line names the account and `drv-x`, and the socket stays open

### Requirement: The socket never waits on the inbox

`flume host` SHALL keep each drive's follows on a task of its own, so that a connection reads its next frame and sends its capacity while a recording runs.

#### Scenario: A recording that holds

- **WHEN** the test `the_socket_reads_on_while_the_inbox_records` has the fake inbox hold its ask for `atlas` until the test lets it go, and the stand-in cloud then sends `v3.DriveRepositories` naming `atlas` with `madswan/tools`
- **THEN** the account's `host.toml` gives `atlas` `madswan/tools` while the ask is held, and the ask then ends `Recorded`

### Requirement: The newest set of each drive is recorded, one drive at a time

`flume host` SHALL record one drive's follows at a time. A set that comes for a drive while its recording runs SHALL replace any set of the drive that waits, and SHALL be recorded after it. A set alike to the one last recorded for the drive SHALL still be handed to the inbox, which answers `Alike`.

#### Scenario: Three sets while one records

- **WHEN** the test `the_newest_set_of_a_drive_is_recorded_after_the_one_that_runs` has the fake inbox hold its first ask for `atlas`, and the stand-in cloud sends two more `v7.DriveFollows` naming `atlas`, the second with one more follow, before the test lets the first go
- **THEN** the fake inbox logs two asks naming `atlas`, the first set and then the third, and never the second

### Requirement: Each recording and each failure is said in one line

`flume host` SHALL say one line at each recording that the inbox answers `Recorded`, naming the drive and the count of its follows, and none at `Alike`. It SHALL say one line at a failure, naming the drive and the inbox's words, and none at a failure of the drive whose words are its last failure's. Each line SHALL start with its UTC time (`each-line-of-flume-host-about-the-cloud-starts-with-its-utc-time`).

#### Scenario: A recording, then alike

- **WHEN** the test `each_recording_and_each_failure_is_said_once` has the fake inbox answer `Recorded` to a set naming one follow of `atlas`, and `Alike` to the same set again
- **THEN** one line, starting with its time, names `atlas` and one follow, and no line follows for the second

#### Scenario: The same failure twice

- **WHEN** the same test scripts the fake inbox to refuse `atlas` with `millpond is not on PATH` twice, and then to answer `Recorded`
- **THEN** one line names `atlas` and `millpond is not on PATH`, and one line then names the recording

### Requirement: A failed recording is tried again while its set is the newest

A recording that fails SHALL be tried again while its set is the drive's newest, 1 minute after the failure, the pause doubling at each failure in a row up to 1 hour. A newer set SHALL take its place, and SHALL be recorded once the recording that runs ends.

#### Scenario: Tried again after its pause

- **WHEN** the test `a_failed_recording_is_tried_again_after_its_pause` scripts the fake inbox to refuse `atlas` once, on tokio's paused clock, and then lets 59 seconds and then 2 more seconds pass
- **THEN** the fake inbox has logged one ask after 59 seconds and two after 61 seconds, each of the same set

### Requirement: The inbox and the drives are read as the configuration stands

At each recording, `flume host` SHALL read `[host] inbox` and `[host] sources` as the host's configuration stands. A drive that `sources` no longer names SHALL be passed over, and its waiting set dropped.

#### Scenario: A drive taken out of sources

- **WHEN** the test `a_drive_taken_out_of_sources_is_passed_over`, on a host whose `[host] sources` names `atlas` and `boreas`, has the fake inbox hold an ask for `atlas`, a set of `boreas` waits, and the managed layer is written again with `[host] sources` naming `atlas` alone, before the test lets the ask go
- **THEN** the fake inbox logs no ask naming `boreas`
