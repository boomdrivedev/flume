# Proposal

## Why

Whoever follows Flume's status, as the runner does, pays for every place and every repository at each change of one place. After every change flume host makes the whole status anew, reads each place, opens each repository that the follower names and asks sluice host about each. boomdrive-ops found on 26 December 2026 that this was half of the load of one computer. With 125 places, 30 repositories of 700 branches and one follower, it cost sluice host 14 seconds of a processor in each minute, beside 6 in flume host.

## What Changes

- **flume host keeps the status in parts.** There is one part for each place, one for each repository that a follower names, and one for the host.
- **A change names its place, and only that place is read again.** A settle, a commit, a message and a file written in a place's folder each name the place that they changed. A change of no place has the host's part alone read again.
- **A repository is read again only when its default branch moved.** After a change heard in a repository, flume host compares the commit at which the default branch stands with the one that the part was read at.
- **sluice host is asked again only about the repository that changed.** A change of a place asks about that place's repository, a change heard in a repository asks about that one, and a follower that names a repository for the first time has it asked about. No other repository is asked about before the minute's round.
- **The document is put together from the parts.** It has the form that it has today, field for field. It goes to a follower only where it differs from the last one sent, and an age that only grew is no difference.
- **An answer still holds every change made before its ask.** An ask waits for the parts that such a change named, and for no round.
- **A follower of a quiet host stays connected.** flume host keeps a subscription until its client closes it, however long nothing changes.
- **Everything is read once at the start and once a minute.** The minute's read goes with the host's own round, so a word that was missed mends itself.
- **An agent that goes quiet, or a commit in git that no settle read, can show later.** It shows at the next settle of its own place, or within the minute. Today any change of any place brings it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `settling`: flume host keeps its status in parts, reads again only the parts that a change named, reads everything at its start and once a minute, and sends a subscriber a document only where it differs, its ages apart.
- `place-status`: a status that flume host answers is put together from the parts it keeps, in the same form, where each read of the core's still reads every fact where it lives.

## Impact

- `crates/flume-core`: a status is read as parts and put together from them (`status.rs`, `repository.rs`, `room.rs`, `clues.rs`, `line.rs`); the memory of the places tells which place changed (`joined.rs`).
- `crates/flume`: the kept status (`served.rs` and a new module `kept_status.rs`), the words of each change (`resident.rs`, `profiles/drive/queues.rs`) and the look for messages (`messages.rs`).
- The socket's asks, the answers' JSON and the socket's protocol number stay as they are, so no client changes.
- `site/src/content/docs/reference/commands.md` says when status is read again.
- Boom: a new version of `flume-host-answers-status-from-the-status-it-keeps` is proposed with this change.
