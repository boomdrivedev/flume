# Design

## Context

See proposal.md, Why. Today `crates/flume/src/host/config.rs` reads a
stream from `stream` in three tables into `StreamsNamed` and a label
from `label` in two into `LabelsNamed`. `HostConfig::stream_for` takes
the repository and kind, then the repository, then the kind.
`label_for` takes the repository and kind, then the kind. Both find the
repository's tables by `table_for`: the address's table where `[repos]`
holds one, else the folder's. `Engine::stream_of`
(`crates/flume-core/src/launch.rs`) takes the launch's stream, else the
intent's affinity's, else `Host::stream_for`, else the drive's own, else
`default`. `Engine::label_of` (`room.rs`) takes `Host::label_for`, else
the kind's own. `LOCAL_KEYS` lets the local layer set the five old keys.
`nix/modules/options.nix` declares `stream` and `label` in a kind's and
a repository's tables, and swancloud writes each host's `config.toml`
through them.

The fake host (`crates/flume-fakes/src/host.rs`) scripts the same
tables by `name_stream` and `name_label`, in the same two orders. The
conformance engine's scenarios for streams, labels and launching rely
on it.

The reader is flume's own, behind the `Host` seam of
`crates/flume-seams/src/host.rs`. No tool is reached, so no profile is
added or chosen (`code-outside-a-profile-names-no-tool@b5d4362bd9a3`).

Claims this design relies on:

- `selector@d500b7cb2020` and `label@f191da107632`: the words, and the
  table's name and shape.
- `the-hosts-selectors-give-a-places-stream-and-label-in-one-order@831fbc55de7c`:
  the one table, the one order, the refusals, the repository's match,
  the old tables' refusal, and status naming the selector.
- `flume-chooses-where-and-when-an-agent-runs-from-declared-settings-alone@475dbdc77460`:
  one function for each choice. Here these are the stream and the label.
- `each-place-runs-in-one-stream-that-the-host-declares@638e4fd3bc14`:
  the stream's order, and no record of another place in it.
- `a-label-is-a-share-of-its-streams-agents-and-nothing-more@41116bca447c`:
  the label's order, a repository's selector among it.
- `an-attached-drives-places-run-in-a-stream-of-the-drives-own@a90a6a265f0c`:
  the drive's step after the selectors.
- `the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it@0770e491d65b`:
  the local layer sets the stream or label of a repository or kind, key
  by key.
- `status-gives-each-fact-of-each-place-with-where-it-came-from@7e50244ba64a`:
  a stream's or a label's source is the selector that gave it.
- `a-places-phase-comes-from-the-hosts-settings-alone@5544889a6774`: the
  install writes a selector for each kind's label.
- `each-tools-module-writes-its-own-file-from-one-option-per-key@16478ed54526`:
  the module's `settings` under the file's names.
- `names-use-the-domains-terms@2a24f1484f0d`: "selector" in the code,
  the words and the module, and never "route" or "rule".
- `a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over@b4d27277bb7b`:
  held state written before reads.
- `a-fake-is-proved-by-its-seams-suite-alone@14e02851c8d2`: the fake
  host's selectors are proved by its own tests.

## Goals / Non-Goals

**Goals:**

- One reader of `[[selectors]]` and one lookup that both the stream and
  the label go through, in one order.
- Held state, and status readers that read `from`, keep working on
  every standing place.
- The module and the reader agree on the one table, and the old keys
  pass the module and are refused by flume.

**Non-Goals:**

- The affinity record, with its stream and its accounts, and the held
  state an earlier release wrote with a stream from `intent`. They go
  with `flume-takes-each-agents-account-from-the-pools-strategy`, this
  change's sibling on its bolt
  (`flume-chooses-an-account-at-each-start-under-the-room-lock@d8b15625e135`,
  `affinity@e85d629a0f5b`). After this change nothing reads the
  affinity's stream, and until the sibling lands the account choice
  still writes it.
- A landing fix's and a notes place's stream. Each still passes its
  origin's stream as its launch's, which
  `a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time@9125ba3bc5c5`
  and
  `flume-keeps-each-origin-on-its-host-and-reads-the-sends-at-each-watch@86b79196c5d7`
  rule out. Dropping the copy is outside this change's brief. It also
  reaches past the reader, since a fix's launch names no drive today,
  so a fix of an attached drive's base place would lose the drive's
  stream.
- A live control's move. `streams`' requirement keeps today's answer,
  not done, which
  `a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents@bab1931c718f`
  changes. The change that builds the move amends it.
- swancloud's settings, which afterthought changes (Migration Plan).

## Decisions

### 1. One table, kept by its match

`HostConfig` holds the selectors keyed by their match, a repository's
leading `~` read as the home. Each selector keeps its match as written,
its `stream` and its `label`. Reading a selector whose match is already
held is the refusal of two selectors of one match. `StreamsNamed`,
`LabelsNamed`, `kinds_streams` and `kinds_labels` go. The match is a
seams type, `SelectorMatch`, with `repository` and `kind`, each
optional and never both none, so the held state and the status JSON
carry it.

Not taken: a list kept in file order, searched in the three orders. It
finds two selectors of one match only by a second pass, and its index,
which the file's order sets, means nothing to the order.

### 2. One lookup in one order

`HostConfig` has one lookup. It takes a repository, a kind and what is
asked, a stream or a label, and tries three matches in turn: repository
and kind, kind, then repository. It gives the first selector that gives
what is asked, with the step it matched at and its match. `stream_for`
and `label_for` each call it, so the `Host` seam keeps its two methods,
one for each choice. The fake host's `stream_for` and `label_for` keep
one order the same way, over the selectors that `name_stream` and
`name_label` script (`a-fake-is-proved-by-its-seams-suite-alone`).

Not taken: one seam method that returns both. The stream is chosen once
at the launch and the label at each start, so they are asked at
different times.

### 3. The address's selectors over the folder's

A place's repository is named in the selectors by its address where any
selector's `repository` is that address, exactly, and otherwise by its
folder. This holds the rule that `table_for` holds for `[repos]`, so one
repository has one name in both tables.

Not taken: matching either name at each step. A folder's selector for
the repository and kind would then win over an address's selector for
the repository alone. One place would take its selectors from two
names, and an edit by address would not reach a file written by folder.

### 4. Where it came from: the words kept, the match added

`StreamHeld` and `LabelHeld` each gain `selector`, a `SelectorMatch`
where a selector gave the value. It is left out of the JSON where none
did, and read as none where an earlier release wrote none. The `from`
words stay: `host-repository-kind`, `host-kind` and `host-repository`
name the step of the order. `LabelFrom` gains `host-repository`.
`StreamFrom` keeps `intent`, which no launch of this change chooses.
Status prints the match as TOML writes an inline table:
`(from the selector { kind = "fix" })`. The stream keeps its launch's selector in the held state. The label
gives the selector of its reading now, as the label itself is read at
each start.

Not taken: new `from` words such as `selector-kind`. Every standing
place's held state holds the old words, readers of status JSON read
them, and the step they name is still right. The match says which
selector it was.

### 5. The stream reads no affinity

`stream_of` drops its affinity arm and takes no intent. Its order is
the launch, `Host::stream_for`, the drive's own, then `default`. A
stream that the host does not declare is refused as now, and the words
name the selector that gave it.

The sibling change drops the same arm with the affinity record, and
both edit `streams`' requirement "A place's stream is chosen once, at
its launch, and kept". Each drops the intent's step, so whichever lands
second keeps both edits: this change's selectors and order, and the
sibling's record gone. This change drops the arm too because its own
requirement holds no intent's step, and that requirement has to hold
when this change lands, whichever of the two lands first.

### 6. The old keys refused, with the selector to write

`from_table` refuses `stream` and `label` in `[kinds.<kind>]`,
`[repos."<repository>"]` and `[repos."<repository>".kinds.<kind>]`. The
words name the dotted key and the selector that takes it, for example
`kinds.fix.label: a place's label is given by the host's selectors, as
[[selectors]] match = { kind = "fix" } label = "operation"`. `LOCAL_KEYS`
drops the five old keys, so a local layer that gives one is not taken,
like any key it may not set. Its fault carries the same words, so
status shows the selector to write.

Not taken: reading the old keys as selectors for a while. The decision
refuses them, and two forms would mean two orders again.

### 7. The local layer's selectors, merged by match

`layers_in` takes `selectors` out of the local table before the walk of
`LOCAL_KEYS`, and reads it with the managed layer's reader and its
refusals. A refusal leaves the local layer not taken, with its fault.
Each local selector's `stream` and `label` replace those of the managed
selector of the same match, and a new match is added. `pins_of` takes
the pin `selectors`, which passes over every local selector. Each one
passed over is named by its match. `values_of` gives each selector's
`stream` and `label` keyed by its match, as
`selectors[{ kind = "fix" }].stream`, with its layer.

Not taken: the local `selectors` replacing the managed list whole, as
one unit. An operator who moves one kind's stream would copy every
selector swancloud writes, and the layers are read key by key. Not
taken either: merging by index, since an index moves whenever the
managed layer adds a selector.

### 8. The module

`settings.selectors` is `listOf` a table declaring `match`, a table of
`repository` and `kind`, and `stream` and `label`, each a string, and
free-form beyond them as every table of the module is. `listOf`
concatenates across modules. Order means nothing to flume, and a match
two modules both give is refused by flume. The `kind` and `repos`
options drop `stream` and `label`, so a host's settings that still give
them render as written and flume refuses them, as the module does for
every word written before. The renderer writes each selector as a
`[[selectors]]` section with its `match` as a `[selectors.match]`
section, which flume reads as it reads the inline table.

## Risks / Trade-offs

- [A host whose `config.toml` still gives an old key refuses its whole
  configuration, and every command fails until it is rewritten] → The
  words name each key and the selector to write. swancloud's move goes
  in the same revision that takes this flume (Migration Plan).
- [A flume from before this change reads a `config.toml` of selectors
  alone, ignores the unknown table and loses every stream and label] →
  swancloud writes the selectors only in the revision that takes this
  flume, never before.
- [A pin names all the local selectors or none] → The local layer's
  selectors are an operator's hour-to-hour settings, and nothing pins
  one now. A pin of one selector needs a key form that TOML's dotted
  keys lack.
- [The affinity's stream is still written and no longer read until the
  sibling change removes the record] → It decides nothing, and status
  never shows it.

## Migration Plan

1. This change lands on its bolt, and with it in a flume version.
2. swancloud's part, which afterthought changes, moves each `stream`
   and `label` of `services.flume.settings.kinds` and `.repos` into
   `services.flume.settings.selectors`, one selector for each table
   that held one. A table's repository key becomes the selector's
   `repository`, and its kind its `kind`. This goes in the revision that
   takes the flume version, and each host is deployed from it. On
   deneb's file, the `[kinds.fix] label` and each `[repos."<r>"]` and
   `[repos."<r>".kinds.<k>]` stream become selectors of the same match.
   Since deneb gives no kind a stream alone, the kind's selector coming
   before the repository's moves no place.
3. A local layer that gives an old key is not taken until it is
   rewritten as selectors. deneb's holds none.

Rollback: the earlier flume with the earlier swancloud revision. Places
launched under this version keep their stream, and an earlier release
reads its held state with the `selector` field ignored.
