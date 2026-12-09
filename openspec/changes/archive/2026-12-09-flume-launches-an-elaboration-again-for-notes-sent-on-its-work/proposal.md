# Proposal

## Why

The person reads the book, writes notes on what is accepted, and sends them in one act (`the-person-sends-the-notes-written-outside-a-round-in-one-act@f92003b6f51e`). Nothing reads that send today, so a note on an accepted narrative or claim reaches no work. The accepted decision `flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work@c08c36392f8e` says what holds: flume reads each send after its own position, and for each of its places that made a noted version, it launches that place's kind again in a new place. The new place's brief names each note, the version it is on, and the place that made the version, with the claims that place proposed. That is how a note sent from the book reopens the elaboration that wrote the paragraph (`a-note-on-a-narrative-reopens-the-elaboration-that-made-it@d4a41b852ef9`).

Both halves now exist: boom 0.38.0, which the tree pins, gives `boom sends --after <entry>` with each note's elaboration (`boom-sends-gives-the-sends-after-a-readers-position`), and flume names each proposing place's origin and keeps it in the place's record. The noted place has usually been tidied by the time the person reads the book, and flume keeps no record of a tidied place that a launch can start from.

## What Changes

- **Each origin is kept on the host.** A launch that names a claims origin writes it into the drive's notes, a document of the host's own. The entry holds what launching the kind again needs: the claims profile, the repository's folder, the place, its kind with the declaration its launch carried if any, its name, base, stream, priority, recipients and intent. It stays after the place is tidied. Each watch's settle writes the entry for each held place that names an origin and has none, so places launched before this change are kept too.
- **The claim store reads the sends.** The claim store seam gains one read: each send after a position on a drive, with each note and the origin of the version it is on, and the store's last entry. The `boom` profile reads it with `boom --drive <drive> sends --after <n> --json`, and reads any other exit or answer as a read that could not run.
- **The watch reads the sends.** Each watch's settle reads the sends of each drive that the host serves and whose notes hold an origin, through the claims profile that each origin's place bound, once for each profile. A drive whose read fails holds back no other drive.
- **One launch for each noted origin of each send.** flume groups each send's notes by the origin of the version they are on. A note whose origin is not in the drive's notes is not flume's, and flume does nothing with it. In one compare-and-set write, flume records the store's last entry as its position and adds one owed launch for each origin it knows. It then makes each owed launch. A launch counts as made once the drive's store holds its place, so a repeated or interrupted settle makes no second place.
- **The new place is launched as the earlier place's.** The new place has the earlier place's kind, by its source and name, at its base's current revision. It is in the same repository and drive, on the same base, in the same stream, at the same priority, with the same recipients and intent, and with no settings, holds or mark of its own. Its name is the earlier place's stem joined to `notes-<entry>`, where the stem is the earlier place's name less any `-notes-<entry>` of its own. The new place keeps what it answers: the earlier place, its origin, the send's entry, and the stem.
- **The brief.** One line asks for new versions that answer each note, under the new place's own origin. Then each note, with its claim, version, paragraph, words, selected words and person. Then the earlier place with its origin, and what it proposed, as the claim store's last round on that origin gives it. A round that cannot be read leaves the launch owed until the next settle, so no brief is sent with a blank.
- **A refused launch is held.** A launch that is refused stays in the drive's notes, refused, with the refusal's words. Status gives it, and flume's log names the new place and the entry, without the words. It is not launched again.
- **Status** gives each drive's notes: its position for each profile, the words of a read that could not run, and each owed or refused launch. It gives a place launched for notes with what it answers.

## Capabilities

### New Capabilities

- `sent-notes`: how flume launches a kind again for the notes the person sent on its work. It covers the origins kept on the host, the read of the sends at each watch, the owed launches and their position, the new place's name, base, recipients and brief, refusals, repeats, and status.

### Modified Capabilities

- `claims-profile`: the sends read with `boom sends`, and the tools layer's sends scenario against the pinned boom.
- `seam-contracts`: the claim store's read of the sends after a position, its types, and its scenarios.
- `seam-fakes`: the fake claim store scripts the sends of each drive.

## Impact

- `crates/flume-seams`: `claim_store.rs`, the read of the sends and its types; `store.rs`, `HostKey::Notes` and `HostDocument::Notes`; `held.rs`, `PlaceRecord.notes_of`.
- `crates/flume-core`: a new `notes.rs`, with the origins kept, the read, the owed launches and the brief; `launch.rs` (`make_place` writes the origin, and takes a place's `notes_of`); `settle.rs` (`settle_every` reads the sends); `answer.rs` and `status.rs` (status); `line.rs`.
- `crates/flume`: `profiles/claims/boom/` (`sends`) and its fixtures; `profiles/store/state_dir/` (the file of a drive's notes); `commands/print.rs` (status's words).
- `crates/flume-fakes`: `claim_store.rs`.
- `crates/flume-conformance`: `seams/claim_store.rs`, the fake's harness, and a new engine module `sent_notes.rs`.
- `site/`: the notes sent from the book.
- Other tools: none changes. boom 0.38.0 already gives `boom sends`. A note whose version names no place of flume's is millpond's to take as a signal (`a-note-on-a-narrative-reopens-the-elaboration-that-made-it`).
