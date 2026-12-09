# Design

## Context

See proposal.md, "Why". The accepted decision `flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work@c08c36392f8e` says what holds:

1. flume reads each send from Boom's log after its own position.
2. For each place of flume's that is the origin of a noted version, flume launches the place's kind again in a new place. One send launches one place for each such origin.
3. The new place's brief names each note, the version that it is on, and the place that made the version, with the claims that the place proposed.
4. The new place proposes versions that answer each note, and its stage waits on the person's round as each stage that proposes does (`a-stage-that-proposes-waits-on-the-persons-round-in-boom`).

What flume has today, on this change's base:

- **The claim store.** `crates/flume-seams/src/claim_store.rs` holds `ClaimStore`, which names an origin, reads one round, and gives the kinds of claims. A repository binds it by `claims = "boom"` in its `[profiles]` table. Only a stage that proposes reaches it.
- **The origin.** A launch of a kind with a stage that proposes names its origin through the claim store and keeps it in `PlaceRecord.claims_origin`. The boom profile names it `elaboration:<repository>/<place>`, with Boom's repository for the clone's folder and the place's folder name, `<kind>--<name>`.
- **A tidied place.** Its document goes, and with it the repository's folder, its recipients, its brief and its origin. flume's store keeps each place it launched, with its end (`flumes-store-keeps-each-place-after-its-document-goes`). `PlaceLaunched` holds the kind's identity, name, base, stream, priority and the repository's address, but no folder, recipient or origin. flume finds no clone by an address (launching, "flume finds no clone by its address").
- **The host's own documents.** The store seam keeps them beside the places' documents, by `HostKey`, each written by compare-and-set: an account's, an intent's and the watch. An intent's document already outlives its places.
- **A launch that flume makes itself.** A base place's fix is written onto the base place by compare-and-set, then launched in the settle that reads its cause. A settle that finds a fix written but not launched launches it. A launch refused because its place now stands takes that place (`a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time`).
- **The watch.** `Engine::settle_every` writes the watch, settles the pending places, hands on the host's reading, and ends the watch. flume host runs it at once, at each change it hears, and each minute.
- **boom.** boom 0.38.0, which the tree pins, gives `boom sends --after <entry> --json`. Its `boom-sends/1` answer gives `after`, `head` and `sends`. Each send has `entry`, `person`, `at` and `notes`. Each note has `note`, `claim`, `version`, `paragraph`, `selected` (`words`, `before`, `after`, or null), `words`, `person` and `elaboration` (`repository`, `name`, `reference`, or null). A position after `head` is refused with exit 2 and `boom-refused/1`. boom keeps no position for any reader (`boom-sends-gives-the-sends-after-a-readers-position`).

The claims this design relies on, beside the decision above:

- the decision's sources and kin: `the-person-sends-the-notes-written-outside-a-round-in-one-act`, `a-note-on-a-narrative-reopens-the-elaboration-that-made-it`, `a-note-is-on-a-paragraph-of-any-claims-version`, `an-elaboration-is-a-flume-kind-that-proposes-claims-to-boom`, `a-stage-that-proposes-waits-on-the-persons-round-in-boom`, `flume-reads-a-proposing-stages-round-at-each-settle-through-its-claims-seam`;
- the reader: `a-reader-keeps-its-own-position`, `each-tool-keeps-its-own-store-for-each-drive`, `no-drive-delays-another-drives-work`, `flume-host-serves-each-drive-an-attachment-or-a-held-place-names`, `a-places-drive-is-the-one-its-launch-names`;
- the seams: `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed`, `code-outside-a-profile-names-no-tool`, `a-profile-implements-its-seams-interface-and-nothing-of-the-core`, `a-fake-is-proved-by-its-seams-suite-alone`, `tools-at-their-pinned-versions`;
- the launch: `flume-launches-only-when-a-caller-asks-and-only-on-its-own-host`, `a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time`, `a-launch-makes-one-place-whole-or-leaves-nothing`, `flume-refuses-a-launch-that-asks-for-more-than-it-runs`, `a-launch-fixes-what-its-place-runs`, `a-kinds-name-resolves-to-exactly-one-kind-by-its-identity`, `each-stage-gets-the-brief-whole-as-its-caller-wrote-it`, `a-prompt-is-filled-whole-and-never-sent-with-a-blank`;
- the host and its store: `flume-keeps-its-held-state-on-its-host-outside-every-repository`, `flumes-store-keeps-each-place-after-its-document-goes`, `a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it`, `every-act-of-flume-is-safe-to-repeat`, `flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription`, `each-place-is-one-trace-and-no-telemetry-carries-words-or-paths`, `flumes-pages-and-help-speak-to-any-hosts-operator`.

## Goals / Non-Goals

**Goals:**

- A note sent from the book reaches the kind that wrote what it is on, with that work's context in the brief, though the place that wrote it is gone.
- Boom alone judges its log. flume reads one answer, `boom sends`', and keeps only its own position.
- No send is lost or acted on twice: not across a restart, not with two settles at once, and not with a command that died between its write and its launch.
- A host whose places never proposed reaches no claim store.

**Non-Goals:**

- A note whose version names no place of flume's. millpond's intake takes it as a signal (`a-note-on-a-narrative-reopens-the-elaboration-that-made-it`).
- A note sent back in a round, which resumes the stage's own session (`proposing-stages`).
- Notes sent before flume kept an origin for a tidied place. The read begins after entry 0, but only kept origins launch anything.
- A caller's act to launch a refused relaunch again, or to clear one. Status shows it, and the caller can launch the kind by hand with the notes.
- A kind's declared input. flume holds none today. The new place serves the intent its earlier place's launch named, as a fix does.
- The launch's parameters, which went with the earlier place's folder. The new place carries none, and a command stage that asks for some refuses the launch, as any launch is refused.

## Decisions

### 1. The claim store reads the sends

`ClaimStore` gains one call:

- `sends(&self, drive: &str, after: u64) -> SendsRead`: `Read { last, sends }` or `CouldNotRead { reason }`. `Sent` gives `entry`, `person`, `at` and `notes`. `SentNote` gives `name`, `claim`, `version`, `paragraph`, `words`, `person`, `selected` (the existing `SelectedWords`) and `origin`, the origin of the version it is on as the store names origins, or none.

The read waits for nothing, as `round` does. It names no tool. The core compares a note's `origin` with the origins it kept, as strings the same profile named, and never parses one (`code-outside-a-profile-names-no-tool`).

- Not taken: give the read a repository's folder, as `origin` takes one. Boom's sends are the drive's, and a send's notes may be on versions of several repositories.

### 2. The boom profile reads `boom sends`

`sends` runs `boom --drive <drive> sends --after <after> --json`, in no folder, with the profile's usual process: standard input closed, and no terminal session's or launcher's variables. Exit 0 with `boom-sends/1` gives `head` as `last`, and each send and note as boom gives them. A note's `origin` is its `elaboration`'s `reference`, or none where `elaboration` is null. Every other exit or answer, `boom-refused/1` and `boom-not-run/1` among them, could not read, with boom's words. The profile reads no `boom --version` here: a host has an origin to read only after a launch, which checked boom's version.

The fixtures under `tests/profiles/fixtures/boom/` gain `sends-two.json`, `sends-none.json` and `sends-refused.json`, and their `README.md` names boom 0.38.0's answer.

### 3. A drive's notes, a document of the host's own

`HostKey::Notes { drive }` keys one document for each drive, `HostDocument::Notes(DriveNotes)`, written by compare-and-set. The state-directory profile keeps it at `notes/<drive>.json`. It holds:

- `origins`, by origin: an `OriginKept` with the claims profile, the repository's folder, the place's id, the kind by `<source>/<name>`, the declaration file its launch carried or none, the place's name and stem, its base, stream, priority, recipients, the intent its launch named or none, and when it was launched;
- `reads`, by claims profile: the `position`, none before the first read; the words of the last read that could not run, until a read runs; and when it last read;
- `launches`: each `NotesLaunch` owed or refused, with the send's entry, person and time, the earlier origin, the new place's name, the notes, and the refusal's words once refused.

The document is the host's, not the drive store's. A place runs on one host, and only that host keeps its origin. So of two hosts that serve one drive and both read its sends, only the host that ran the earlier place launches it again (`flume-launches-only-when-a-caller-asks-and-only-on-its-own-host`).

- Not taken: find the earlier place in flume's store. Its rows outlive the place, but they hold no folder, recipient or origin, and an event that held a folder would carry a path of one host into a store the cloud syncs.
- Not taken: find the clone by the repository's address, or by the repositories registered to the drive. flume finds no clone by an address.
- Not taken: one document for each origin. The store seam lists no host's documents, so the watch could not find them. One document for each drive is found from the drives the host serves.

### 4. Each origin is kept at its launch

`Engine::make_place`, once the place is made and its first document written, keeps the place's `claims_origin` in its drive's notes, replacing an entry of the same origin. A kind with no stage that proposes writes nothing there. A write moved by another writer reads the document again and tries again, as the watch's document does.

Before it reads the sends, each watch's settle keeps the origin of each held place that names one and has none in its drive's notes. That covers places launched before this change, and a launch whose command died between the make and the keep.

### 5. The read at each watch

`Engine::settle_every`, after it settles the pending places and before it hands on the host's reading, calls `read_sends` in the new `crates/flume-core/src/notes.rs`. For each drive the host serves whose notes keep an origin:

1. It makes each launch already owed (decision 6).
2. For each claims profile that the origins name, it resolves the profile as a launch does, through `Resolver::claims`. It reads `sends(drive, position or 0)` once.
3. **Could not read:** it records the words for that profile, and nothing else of the drive changes. The next drive is read as before (`no-drive-delays-another-drives-work`).
4. **Read:** for each send, oldest first, it groups the notes by `origin`, keeping the order written. Each group whose origin is in `origins` and names this profile becomes one owed `NotesLaunch`. Each other note launches nothing. One compare-and-set write sets the position to `last`, clears the words, and adds the owed launches. A write that finds the document moved reads it again. Where the position has moved past this read's, another settle took the same sends, and this one adds nothing.
5. It makes the launches it added (decision 6).

The watch alone reads the sends. A settle of one place or a caller's act does not, so a person's send waits at most a minute for flume host's next watch.

This departs from `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed@5c00dee9bd46`, whose words say only a stage that proposes reaches the claim store. The read reaches it only through a profile that a place's binding named, for the notes on what that place proposed, so it guesses no profile. The claim's new version below says so.

- Not taken: a long `boom sends` per drive, held by flume host. A read at each watch costs one short process for each drive that keeps an origin, and holds no process for a send that may never come.
- Not taken: read the sends at every settle. A watch runs within a minute, and a settle of one place has no reason to read every drive.

### 6. Each owed launch is made once

`launch_notes(drive, entry, origin)` builds the launch of decision 7 and calls `make_place`, giving the new place `notes_of`. Then:

- **Made:** one write takes the launch out of `launches`.
- **Refused because the place stands,** or the drive's store already holds a place of that id launched: the launch was made by an earlier settle, and one write takes it out.
- **Brief not filled** (decision 9): the launch stays owed, and a later watch makes it.
- **Refused otherwise:** one write keeps it with `refused` and the words (decision 10).

Two settles that both make one owed launch make one place, since the second's launch finds the place standing or held in the drive's store (`every-act-of-flume-is-safe-to-repeat`, `a-launch-makes-one-place-whole-or-leaves-nothing`).

### 7. The new place is launched as the earlier place's

From the `OriginKept` of the earlier origin:

- `repository`: the kept folder; `drive`: the notes' drive;
- `kind`: `<source>/<name>` with no version, so it resolves at the base's current revision (`a-kinds-name-resolves-to-exactly-one-kind-by-its-identity`), and the kept declaration file where the earlier launch carried one, which refuses the launch where it can no longer be read;
- `base`, `stream`, `priority`, `recipients`: the kept ones; `intent`: the kept name or none;
- no settings, holds, hold words, mark, stall bound or parameters of its own;
- `brief`: decision 9.

`PlaceRecord` gains `notes_of: Option<NotesOf>`: the earlier place's id and origin, the send's entry, the number of notes and the stem. `make_place` takes it beside `fix_of`, and a place that holds it is launched as any other place is, its kind's stage that proposes naming its own origin, which decision 4 keeps.

This departs from `flume-launches-only-when-a-caller-asks-and-only-on-its-own-host`, whose rule is broken by "flume launches a place because a stage ended or a check failed, with no caller's ask". The person's send is the ask, and the accepted decision rules that flume launches the kind for it. The claim's new version below says so.

- Not taken: the repository's default branch as the base. The earlier place's base is where its work stood, and a base that no longer stands is refused and shown, not moved without a word.
- Not taken: the kind at the earlier place's version. A note is answered by the kind as it stands.

### 8. The new place's name

`<stem>-notes-<entry>`, where the stem is the earlier place's own `notes_of.stem`, or its name where it holds none. So `study--cache` noted in entry 3712 gives `study--cache-notes-3712`, and that place noted in entry 3800 gives `study--cache-notes-3800`, not a name that grows with each send. The entry makes the name the same for each settle that makes the launch, so a repeat finds its place standing. It is unique, since one send launches one place for each origin, and the origin's place name is unique.

- Not taken: the earlier name joined to a count, as a fix's is. A count needs a second write to keep it, and two hosts could count alike.

### 9. The brief

The brief is flume's words around the person's, each line written whole:

1. One line: the person sent notes on what `<earlier place>` proposed under `<earlier origin>`; propose new versions of the claims that answer each note, under this place's own origin.
2. A blank line, then each note, in the order sent: its claim and version, its paragraph, the person, its words, and where it selected words, those words between the words before and after them.
3. A blank line, then the earlier place and its origin, and what it proposed: each version of the claim store's last round on the earlier origin with the act that closed it and who made it, or each version that waits.

`launch_notes` reads that round once through the claim store, with the earlier origin and the drive. Where the read could not run, or gives no version, the brief cannot be filled: the launch stays owed, and nothing is launched (`a-prompt-is-filled-whole-and-never-sent-with-a-blank`). The brief carries the person's notes as written, as a fix's brief carries the merge queue's words (`each-stage-gets-the-brief-whole-as-its-caller-wrote-it`).

- Not taken: a new read of every version of an origin. Boom gives a round on an origin, and nothing that lists an origin's versions. The last round is what the earlier place last proposed, and the brief names the origin, so the agent can read the rest from the claim store.

### 10. A refused launch

A refused launch is kept with its words in `launches`, and is not launched again. flume's log gets one line naming the new place's name and the entry, and no words, since a refusal may hold a path (`each-place-is-one-trace-and-no-telemetry-carries-words-or-paths`). Status gives the words.

- Not taken: launch it again at each watch. A refusal that holds, a base gone or a kind removed, would then cost a fetch at each minute, as a refused fix is not launched again either.

### 11. Status

`HostStatus` gains `notes`: for each drive whose notes keep an origin, each profile's position and the words of the last read that could not run, and each owed or refused launch with its earlier place, entry, new name and words. A place's status gains `notes_of`, and its line in `line.rs` says it was launched for the notes sent in its entry on what its earlier place proposed. `flume status`'s words in `crates/flume/src/commands/print.rs` give both. The JSON form only gains fields.

### 12. The fakes, the scenarios and the tests

- **The fake claim store**, `crates/flume-fakes/src/claim_store.rs`: sends a test gives for each drive with a last entry, answered after the position asked; could not read while told for a drive; each read logged with its drive and position.
- **The seam's scenarios**, `crates/flume-conformance/src/seams/claim_store.rs`: `the sends after a position`, `no send after the last entry` and `a read of the sends that cannot run`. `ClaimStoreHarness` gains a way to make a send of notes on a version proposed under an origin. Each cites 105 and 106, as the claim store's scenarios do.
- **The boom profile's tests:** `the_boom_profile_reads_boom_sends_answer` over the stand-in boom and the new fixtures; and the tools layer's harness, which already proposes, notes and accepts over a scratch store, sends with `boom send --person ada`, which needs no key.
- **The engine's scenarios**, `crates/flume-conformance/src/engine/sent_notes.rs`, run alone by `a_send_of_notes_launches_the_kind_again` in `tests/engine.rs`, as `a_stage_that_proposes_waits_on_the_persons_round` runs its own. The clause list holds no clause for this decision, so each scenario cites its kin's clauses: 203 for a launch flume makes, 17 and 75 for a repeat and two settles, 2 and 4 for a launch and its refusal, 225 for the watch, and 56 for status.
- **The round trips** in `crates/flume-seams/src/round_trip.rs`: a drive's notes, and a place's `notes_of`, each read as none where a document lacks it.

### 13. The site

`site/` says what a note sent from the book does: the place launched for each noted origin, its name, its brief, and where status shows a refusal. It names no cloud's product (`flumes-pages-and-help-speak-to-any-hosts-operator`).

### 14. The claims proposed to Boom

Each is caused by `flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work@c08c36392f8e`, so the person takes them in one batch with `boom accept --cause flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work`.

| Claim | Version | What it is |
|---|---|---|
| `flume-launches-only-when-a-caller-asks-and-only-on-its-own-host` | `ebe21f8c84a1` | New version of `caddd5789743`: a watch that launches a place's kind again for the notes the person sent on what the place proposed does not break the rule. The send is the ask, on the host that ran the place. |
| `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed` | `8f0310e47e14` | New version of the draft `5c00dee9bd46`, which it replaces in that draft's batch: the read of the notes sent on what a stage proposed reaches the claim store too, through the profile that stage's repository bound. |
| `flume-keeps-each-origin-on-its-host-and-reads-the-sends-at-each-watch` | `776c25abb03f` | New decision: decisions 3 to 10, the drive's notes, the read at each watch, the owed launches, the new place's name, base, recipients and brief, and a refusal held. |

## Risks / Trade-offs

- [A drive's notes grow by one origin for each place that proposed, and by each refused launch] → Each entry is a few hundred bytes, and one document is read for each drive at each watch. A later change can let a caller clear refused launches.
- [The earlier place's base is gone] → The launch is refused naming the base, and status shows it with the notes. The person's notes stay in Boom, and the caller can launch the kind by hand.
- [A person's clock and the host's disagree] → Nothing here compares times: the position is Boom's entry number, and the name is the send's entry.
- [A store the drive's notes were read against is made again, so the position is past its log] → boom refuses the read, and status gives boom's words at each watch. A position is never moved backwards by flume, so a person who recreates a store clears the drive's notes.
- [The brief holds the last round only] → It names the earlier origin, from which the agent reads every version.
- [A note sent while the earlier place still runs] → A new place is launched as for a tidied one, as the decision says for any send.

## Migration Plan

A held document written before holds no `notes_of`, and reads as before. The first watch after the upgrade keeps the origin of each held place that names one, and reads each drive's sends from entry 0. Only notes on kept origins launch anything, so a send on a place tidied before the upgrade launches nothing. A host whose places never proposed writes no drive's notes, and reaches no claim store.
