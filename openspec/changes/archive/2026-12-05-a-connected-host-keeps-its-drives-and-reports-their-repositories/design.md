# Design

## Context

See proposal.md for why. The design rests on two accepted claims, which bind boomdrive-cloud, the runner and flume, each to its own part:

- `flume-host-keeps-each-attachments-drives-the-same-as-its-accounts@f4216c2603cd`: while connected, flume host keeps each account's `host.toml` drives the same as the account's, writing only a `host.toml` that flume wrote.
- `a-connected-host-registers-the-repositories-its-configuration-gives-each-drive@1fb2587b3e4f`: the runner gives flume host the repositories of each drive it links, and flume host sends them to that drive when it connects and when they change, only to a drive that a `host.toml` names. The cloud registers them (`a-drives-repositories-are-the-ones-the-control-plane-registers-to-it@f7aeac400311`, boomdrive-cloud's).

What flume has today, on this change's base:

- `crates/flume/src/host/socket.rs` holds one socket for each account's `host.toml` (`flume-host-holds-a-socket-for-each-attached-account-and-sends-each-change-of-its-capacity-once@f2b3518610fa`). It sends `v1.Capacity` alone, through a `tokio::sync::watch` channel that each connection follows, and reads nothing the cloud sends but a close. A running socket is not started again when its `host.toml` is written; only a socket that a refusal stopped is.
- `crates/flume-host-socket/schema/v1/` holds `Capacity` alone. The cloud pins it and speaks version 1. A spoken version keeps its tree (`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it@37ee35a78192`). The cloud closes a socket with `1008` on a frame of a version that it does not speak (`flume-hosts-socket-is-a-hosts-call-with-a-pinned-schema@682e4c3d8d14`), and that close stops flume host's socket of the account until its `host.toml` is written again.
- weir's attachment crate owns `host.toml`'s form: `read_attachment`, `write_attachment`, which writes a file whole by a rename and keeps each tool's own key, and `can_write_attachment`, which takes only a missing file or one that begins with the attach's line.
- flume host leads each drive's store and, at each run of its lead, reads the attachments again. A drive that a `host.toml` comes to name opens and syncs, and one it stops naming loses its backend, with no restart (`a-store-syncs-with-its-object-while-host-toml-names-its-drive@2edddd294d83`, `flume-host-serves-each-drive-an-attachment-or-a-held-place-names@f7113a0e3011`).
- flume host's own socket speaks JSON lines, protocol 4 (`crates/flume/src/served.rs`). The runner asks it `status` and `subscribe` by that socket and never by a command (`residents-ask-each-other-by-socket@1c25d836b9e1`, `residents-speak-json-lines-over-a-unix-socket@e206fd1f4f9f`), and takes an answer only where it names protocol 4.

## Goals / Non-Goals

**Goals:**

- flume's half of both claims, whole and testable against a stand-in cloud and a stand-in client, with no change to a host that has no `host.toml`, no runner, or a cloud that speaks version 1 alone.
- One owner for each surface: flume owns the socket's schema and flume host's own socket, so the runner and the cloud build against this change's messages and ask.

**Non-Goals:**

- The cloud's side, `v2.Drives` sent and `v2.Repositories` registered. That is boomdrive-cloud's change `a-drive-shows-the-repositories-its-connected-hosts-report`, and the cloud's pin marking version 2 spoken.
- The runner's side, linking each configured drive and asking `repositories`. That is the runner's change `the-runner-links-drives-and-gives-flume-their-repositories`.
- Proof at a running cloud. `flume:cloud` cannot read `v2.Drives` until the cloud sends it, so it gains no step here.
- The words of the attach's line, which are weir's.
- Clones of a drive's repositories (`flume-host-keeps-only-the-repositories-its-drives-name@03217d253bf7`), unchanged.

## Decisions

### 1. The cloud sends the account's drives on the socket, as `v2.Drives`

flume host learns the account's drives from a message that the cloud sends on the account's socket. The cloud sends it first on each connection, and again at each drive made, renamed or removed. The message is the account's drives whole, by id and name, in the order the account made them, as the attach's answer gives them. So `host.toml` is written from one form, at the attach and while connected.

- Not taken: a host call that flume host polls. The cloud polls nothing, and a poll lags a drive made on the page by its interval.
- Not taken: a message for each act, such as a drive made. The whole list keeps flume host from holding the cloud's state to compare. A missed message is mended by the next connection's first `v2.Drives`.

### 2. Version 2 holds `Drives` and `Repositories`; version 1 stays as it is

Version 1 is spoken, so its tree stays. Version 2, at `crates/flume-host-socket/schema/v2/`, holds the two new messages, with a `shared.schema.json` for the drive's id and the repository's name (`a-stores-schema-holds-one-file-for-each-event-with-its-permission@75985c6e943b`, `flume-hosts-socket-schema-is-a-crate-of-its-own@51738a27d997`). flume host goes on sending `v1.Capacity`. A frame names its own version, and the cloud reads each frame by its version.

- `Drives` names `boomdrive.account.write`. That permission belongs to the Account's own principal, which no host and no member holds. So the cloud refuses a `v2.Drives` that a host sends. A drive's name is 1 to 64 characters, the cloud's own bound on a drive's name.
- `Repositories` names `boomdrive.host.report`, the permission of every report a host makes. A drive's repositories are its whole set of `<owner>/<name>`, at most 512, and may be empty. An empty set drops the host's registrations on that drive.
- Each name once is behaviour at both ends, not the schema's: flume host sends each name once, in a stable order, whatever the runner gives it, and the receiver takes the list as a set, folding a repeat and never refusing the list for it. The schema holds each name's form and the count alone, since weir's store form takes only the keywords both sides write (`KEYWORDS` in weir's `crates/weir-schema/src/check.rs`), and `uniqueItems` is not among them.
- Not taken: `uniqueItems` added to weir's set and to its generators. A change across weir's generators and flume's pin is not worth this one property.
- Not taken: `v2.Capacity`, a copy of version 1's. It would give one message two names that the cloud reads alike.

### 3. A message of version 2 goes only on a connection where the cloud sent one

flume host sends no frame of version 2 on a connection until the cloud has sent it a `v2.Drives` there. A cloud that sends one speaks version 2. So a host attached to a cloud that speaks version 1 alone, such as a stage that lags the cloud's main or a developer's own cloud, never earns a `1008` close that would stop its socket. `each-tool-offers-only-schema-versions-the-cloud-speaks@91d76824b72e` still orders the releases. This rule makes each connection safe whatever cloud it reaches.

- Not taken: a check in flume's gate that reads the cloud's pin. It binds a release to the cloud's main and not to the cloud that a host reaches, and flume's gate runs `check-static` alone.

### 4. flume host writes the drives through weir's attachment crate, and only a file that flume wrote

At each `v2.Drives` that version 2's schema takes, the socket's task does the following in one call of the core (`Tasks::core`):

1. It reads the account's `host.toml` with `read_attachment`.
2. Where the file's drives already equal the message's, in id, name and order, it writes nothing.
3. Where `can_write_attachment` refuses the file, as for a file that a person wrote, it writes nothing. It says one line for each connection naming the file.
4. Otherwise it writes the file with `write_attachment`, its drives replaced and every other key as read.

This is the only file that flume host writes for the cloud, and it is that account's file (`flume-host-attach-writes-only-host-toml@ad9812e6d985`, `a-hosts-attachment-lies-in-flumes-configuration-folder@202176447b49`). The socket's task writes the file only while its socket is open. The write moves the file's modification time, and the socket keeps the time that its write left, in a record that it shares with `carry`. `carry` starts a socket that a refusal stopped only where the file's time differs from that record: the file's time when the socket started, or the time of the socket's last write. So flume host's own write starts no socket again, and a refusal after it stops the socket until something else writes the file. `carry` reads whether a socket ended before it reads the files' times, so a time that it reads is never older than its socket's last write. The drive's store follows at the next run of flume host's lead, as for any `host.toml` written (Context).

- Not taken: write the drives into a file of flume's own beside `host.toml`. Each tool of the host reads the drives from `host.toml`, so a second file would leave sluice and the runner on the attach's drives.
- Not taken: the file's time at the refusal as the record. flume host would then take a write by the attach during the socket's run as its own. The record of its own writes takes as its own only the writes that it made.

### 5. The cloud's frames are checked against their schema before flume host reads them

A frame is read only where it is text holding one JSON object with exactly `id`, `name` and `args`, its name is `v2.Drives`, and its `args` pass `Drives.schema.json` (`each-stores-schema-is-closed-json-schema-one-folder-per-version@88a1a1859a0b`: each end checks each event against its version). Any other frame is left unread and said in one line, and the socket stays open. Today flume host leaves every text frame unread, so a newer cloud's message of a version that flume does not speak costs a line and nothing more.

`flume-host-socket` gives that check: `check(name, args)` holds `args` to the named message's JSON Schema of the version's own files, embedded in the crate. So `jsonschema` moves from the crate's dev-dependencies to its dependencies, at the workspace's version, and flume host and the tests check against the same files. weir's generated Rust holds the fields, but not the lengths or the patterns, so it cannot be the check by itself.

### 6. The runner gives the repositories by an ask on flume host's socket, whole for every drive

`{"ask":"repositories","drives":{<drive id>:[<owner>/<name>, ...]}}` gives the repositories of each drive that the runner links, by the drive's id in the cloud, and stands in place of every earlier ask. A drive that the configuration no longer gives is one that the ask leaves out, and flume host then holds none for it. flume host answers `{"taken":true}` and closes the connection, as a `settle` ask does. It checks each drive's repositories with `check("v2.Repositories", …)`, so it holds nothing that a frame could not carry. It refuses whole an ask that does not read, naming each part, and keeps what it held. It keeps each name once, sorted.

The protocol stays 4. One more ask is a gain that no older client reads, and the runner takes only answers that name protocol 4 (`each-surface-answers-from-one-core-in-one-form-that-only-gains-fields@3fa3e02b37a9`).

- Not taken: one ask for each drive. The runner would then have to keep what it gave in order to drop a drive.
- Not taken: a command, such as `flume host repositories`. Residents ask each other by socket.
- Not taken: flume host reads the runner's configuration. The link from a configured drive to a drive in the cloud, by `cloud_id` or by a name kept by id, is the runner's to make (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names@6a5a95484541`). flume would also read a file of another tool's.

### 7. flume host keeps the repositories in its state folder

flume host keeps what the runner gave in `repositories.json` in flume's state folder, beside `watch.json`. The file is one JSON object of each drive's sorted repositories. flume host writes it whole, through a temporary file and a rename, only where an ask changes what it holds, and reads it at its start (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages@7d6e16c9ba06`). The runner does not learn of a flume host restart, so after one, flume host sends what it held before. A file that does not read is said in one line, and flume host then holds nothing until the next ask, which writes the file again. "Nothing given" differs from "given and empty". With no file, flume host sends no `v2.Repositories`, so a host with no runner registers nothing.

A write into the state folder is a file event, so status and the capacity are read once more, as for any other event there.

- Not taken: memory alone. A restart would lose what the runner gave, and nothing tells the runner to give it again.
- Not taken: flume's store of a drive. The store holds a drive's places and syncs them to the cloud. The repositories are the host's report, and the socket carries them.

### 8. Each connection sends what differs from what it last sent

The repositories that flume host holds go through a `tokio::sync::watch` channel that each connection follows, as the capacity does. `crates/flume/src/host/repositories.rs` holds the channel, the file and the check. `resident.rs` builds them once and hands them to `served.rs`, which changes them at an ask, and to `carry`. Each connection keeps:

- whether the cloud has sent a `v2.Drives`;
- the drive ids of the account's `host.toml`, read after each `v2.Drives`;
- for each drive, the repositories last sent on this connection.

At a `v2.Drives`, and at each change of the channel once the cloud has sent one, the connection sends one `v2.Repositories` for each drive of the file whose repositories differ from those last sent. A drive with none given gets none, once there is a file. Each frame has its own id, a UUID of version 4. Only drives that this account's file names are sent, so a drive goes only to the cloud whose account holds it. A new connection starts empty, so it sends every drive of its file again, as the capacity goes whole after a reconnect. Comparing only flume host's own sends keeps it from holding the cloud's registrations to compare.

### 9. The lines

Each line about a frame left unread, a `host.toml` that a person wrote, or a `repositories.json` that does not read goes through the socket's `Say`. It starts with its UTC time, as each line of flume host about the cloud does (`each-line-of-flume-host-about-the-cloud-starts-with-its-utc-time`). No line holds a frame's text beyond its message's name.

### Claims that bind the files

- `crates/flume/src/host/socket.rs`: the claims above, and `no-open-source-tool-needs-the-cloud@5c59091d89e0`. Nothing runs without a `host.toml`.
- `crates/flume/src/served.rs`: `flume-host-serves-status-and-its-subscription-on-its-socket@38e4a20dcec5`, `residents-speak-json-lines-over-a-unix-socket@e206fd1f4f9f`.
- No tool is named outside a profile (`code-outside-a-profile-names-no-tool@689dfd51f07b`). The runner and the cloud are clients of flume host's sockets, and they are no seams, so no profile changes.

## Risks / Trade-offs

- [An attach writes `host.toml` at the instant that flume host writes its drives, and the later rename wins] → Both write the cloud's drives from the same account, so the file names the account's drives either way. The next `v2.Drives` mends a difference, and every write is whole, so no reader finds half a file.
- [The cloud sends no `v2.Drives` until boomdrive-cloud's change lands] → flume host then sends `v1.Capacity` alone, as today (Decision 3). The behaviour is proven over the stand-in cloud, and the cloud's proof follows its own change.
- [The runner gives repositories before an account's `host.toml` names their drive] → flume host holds them and sends them once a `v2.Drives` makes the file name the drive (Decision 8).
- [A host keeps sending the repositories it was last given after its configuration stops naming any drive] → An ask that gives no drive, `{"ask":"repositories","drives":{}}`, makes flume host hold none for every drive, and each connection then sends each drive of its file none, which drops the host's registrations.
- [The attach's line says to attach again to change the file] → It is weir's text, and flume host's writes keep it. Rewording it is weir's change and changes no behaviour here.

## Migration Plan

Nothing to migrate. A `host.toml` that an attach wrote is written by flume host at the first `v2.Drives` whose drives differ. `repositories.json` is made at the first `repositories` ask. To roll back, an earlier flume leaves the file in place and reads none of it, and the cloud keeps the registrations it took.
