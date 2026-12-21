# Design

## Context

See proposal.md, Why. On this bolt `Engine::stream_of`
(`crates/flume-core/src/launch.rs`) takes the launch's stream, else
`Host::stream_for`, the host's selectors in their one order (repository
and kind, kind, repository), else the drive's own stream where
`Launch::drive` names an attached drive, else `default`. It reads no
affinity: the bolt's `flume-reads-the-hosts-selectors` dropped that arm,
and `flume-takes-each-agents-account-from-the-pools-strategy` removed
the affinity record. `Engine::label_of` (`room.rs`) reads the selectors
for the place's own repository and kind at each start, else the kind's
own.

Two launches flume makes for another place pass a stream, so
`stream_of` returns it as the launch's:

- `Engine::launch_fix` (`crates/flume-core/src/fixes.rs`) gives
  `stream: Some(place.stream.name)`, its base place's. It names no
  drive, so `drive_named` gives the fix `local` whatever its base
  place's drive.
- `Engine::launch_notes` (`crates/flume-core/src/notes.rs`) gives
  `stream: Some(kept.stream)`, which `origin_kept` copied from the
  earlier place into `OriginKept::stream`
  (`crates/flume-seams/src/store.rs`). It names its drive.

The fix `only-the-host-decides-a-places-stream`, on
`fix/main--only-the-host-decides-a-places-stream` at `104cc4c27`, was
cut from main before the bolt's selectors and pool strategy. Its parts
stand here as follows:

- The affinity's `stream` field, `StreamFrom::EarlierIntent`, and the
  affinity's pool and account with `MoveWhy::Pool`: the bolt has
  removed the affinity whole and keeps `StreamFrom::Intent` only to read
  held state written before. Nothing of these is taken.
- Each stream's status listing the starts its count holds, from the
  same read, under their labels: not on the bolt. Taken whole.
- Its engine scenarios: the analysis's 1, 2 and 3 are taken over the
  selectors, the kind's selector before the repository's; 6 and 7 are
  taken as written; 4 and 8 tested the affinity and have nothing left.

The streams and labels are flume's own, read through the `Host` seam of
`crates/flume-seams/src/host.rs`. No tool is reached, so no seam's
profile is added or chosen (`code-outside-a-profile-names-no-tool@b5d4362bd9a3`).

Claims this design relies on:

- `each-place-runs-in-one-stream-that-the-host-declares@638e4fd3bc14`:
  the order, a landing fix and a notes place taking their stream by it
  from their own repository and kind, and an edit of the selectors
  moving no standing place.
- `the-hosts-selectors-give-a-places-stream-and-label-in-one-order@831fbc55de7c`:
  the selectors' one order, the kind's before the repository's, for the
  stream and the label alike.
- `flume-chooses-where-and-when-an-agent-runs-from-declared-settings-alone@475dbdc77460`:
  a place flume launches for another place goes through the same
  function as a caller's launch, and no copy of an origin's stream.
- `a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time@9125ba3bc5c5`:
  the fix takes its stream from the selectors for its own repository and
  kind, never from the base place.
- `flume-keeps-each-origin-on-its-host-and-reads-the-sends-at-each-watch@86b79196c5d7`:
  the notes keep no stream, and the new place takes its stream from the
  selectors for its repository and kind.
- `a-launch-fixes-what-its-place-runs@a0550184dd3e`: the stream is fixed
  at the launch, and an edit of the selectors moves no standing place.
- `an-attached-drives-places-run-in-a-stream-of-the-drives-own@a90a6a265f0c`:
  the drive's step, which a fix reaches through its base place's drive.
- `how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it@19bd91aca075`
  and `status-gives-each-fact-of-each-place-with-where-it-came-from@7e50244ba64a`:
  a stream's number comes with the starts it counts.
- `a-label-is-a-share-of-its-streams-agents-and-nothing-more@41116bca447c`:
  each start under the label it started under.
- `a-start-holds-room-only-while-its-agent-lives@32dbe84fee31`,
  `an-agent-that-needs-an-answer-is-kept-open-for-a-time@83354ab4b073`
  and `a-stuck-stage-ends-short-in-flumes-words-with-one-notice@3f0738c64678`:
  what the quiet-ends guard holds.
- `a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over@b4d27277bb7b`:
  a drive's notes written before, with a stream, still read.
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`: the
  module comments of `fixes.rs` and `notes.rs` say the new order.

## Goals / Non-Goals

**Goals:**

- One path for every place's stream: `stream_of`, from the launch the
  caller or flume made, with no stream copied into a launch.
- Status shows which starts make each stream's number.

**Non-Goals:**

- A live control's move. `live-controls` keeps its answer, not done,
  which `a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents@bab1931c718f`
  changes. The change that builds the move amends `live-controls` and
  `streams`' scenario of it. This change's `streams` requirement says
  that no edit of the selectors changes a place's stream, and no longer
  that a move does not.
- A stream resolved again at each start, the analysis's further step.
  `a-launch-fixes-what-its-place-runs@a0550184dd3e` fixes the stream at
  the launch.
- A role's run, whose launch names the stream its address names. The
  address is a declared setting, so it stands.

## Decisions

### 1. The fix's launch names no stream and names its drive

`launch_fix` drops `stream` and gives `drive: Some(place.drive)`, the
base place's drive. `stream_of` then takes the selectors for the fix's
repository, its base place's, and its kind, the fix kind's name, and
else the drive's own stream where an attachment names the drive. The
fix's label is read at each start from the same selectors, as before.
A selector's stream the host does not declare, or one that drains for
the drive, refuses the fix's launch as any launch's. The refusal is held
on the fix and counts toward the bound, as today. The module comment
drops "in its stream".

Not taken: dropping the stream alone. The fix would run in `local`'s
order, so a fix of an attached drive's base place would lose the
drive's stream and write to another drive's store than its base place.

### 2. The notes keep no stream

`OriginKept` loses `stream`, and `origin_kept` writes none. serde reads
a document an earlier release wrote, which holds `stream`, and ignores
the field, so the next write of the notes holds none. `launch_notes`
drops `stream`. The launch already names the drive, so the order is
the same as any launch of that drive.

Not taken: keeping the field and not reading it. A field that nothing
reads would still be a record of another place's stream, and the claim
says the notes keep none.

### 3. The stream's number is the length of its list

As the fix built it: `StreamRoom` gains `starts`, each a `StreamStart`
(`crates/flume-core/src/answer.rs`) with its place, stage, start number
and label, pushed from the same `live_starts()` read that the count
takes. `running` is the list's length. `StreamStatus` gains `starts`,
read as empty where an earlier status holds none. In the person's form,
`label_lines` in `crates/flume/src/commands/print.rs` names each start
as `<place> <stage>:<n>` under its label's line, then each label a
start ran under that the stream gives no share, `label <name>, which
the stream gives no share: <n> agents running`, then `no label: <n>
agents running` with the rest.

Not taken: a count and a list from two reads. They could disagree,
which is how the 2026-12-19 count was misread.

### 4. The analysis's tests over the selectors

The engine scenarios `a_talk_of_a_base_intent_a_fix_started`,
`a_talk_after_one_launched_into_build` and
`a_talk_within_the_hour_after_a_tidy` give the host the selectors
`{ kind = "research" }` to `talks` and `{ repository = "/r" }` to
`build`. A fix runs in `build` by the repository's selector and a talk
in `talks` by the kind's, so the kind's coming first is what sends the
talk away from the repository's stream. The fix's version named
`build` and `talks` by a repository's kinds, which the selectors' order
does not exercise. The second takes the place of the fix's
`a_fix_after_a_move_in_talks`, whose account move no longer exists; it
holds that an earlier place's launch stream reaches no later place of
its intent.

## Risks / Trade-offs

- [A fix or a notes place now runs where the host's selectors send its
  kind, which can be another stream than its origin's, with another
  pool] → That is the claims' intent. Status names the selector that
  gave each.
- [A fix of an attached drive's base place now writes to that drive's
  store, where it wrote to `local`'s] → Its base place's events and its
  recipients are that drive's, so the fix's go with them.
- [A drive's notes written before hold a stream that is no longer read]
  → It decides nothing, and the next write of the notes drops it.
- [The fix's quiet-ends guard reads behaviour the other bolt,
  `flume-follows-each-agent-by-one-observation`, rebuilds] → The guard
  holds what both bolts' claims say: an agent that ended holds no start.
  Whichever lands second keeps it passing.

## Migration Plan

A place standing at the upgrade keeps the stream its launch fixed. A
fix or a notes place launched after takes its stream from the host's
selectors. Nothing is written by hand. Rollback is the earlier flume,
whose `OriginKept` requires `stream`: it cannot read a drive's notes
that this version wrote, names the document and launches nothing from
it, and never writes over it
(`a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over`).
The notes read again once the host runs this version.

## Open Questions

None.
