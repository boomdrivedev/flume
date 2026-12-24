# Proposal

## Why

The host's configuration gives a place its stream from three tables,
`[repos."<repository>".kinds.<kind>]`, `[repos."<repository>"]` and
`[kinds.<kind>]`, and its label from two of them, read in two orders,
and a place of an intent takes its intent's affinity's stream before
any of them. Boom now holds one table of selectors read in one order
for both (`selector@d500b7cb2020`,
`the-hosts-selectors-give-a-places-stream-and-label-in-one-order@831fbc55de7c`),
and a place's stream and label each come from one function of declared
settings
(`flume-chooses-where-and-when-an-agent-runs-from-declared-settings-alone@475dbdc77460`).
flume reads none of it yet.

## What Changes

- flume's reader of the host's configuration takes `[[selectors]]`:
  each selector a `match` on `repository`, on `kind` or on both, and a
  `stream`, a `label` or both. It refuses a `selectors` that is no list
  of tables, two selectors of one match, an empty match, a selector that
  gives neither a stream nor a label, and any key a selector does not
  read, its words naming the selector by its match.
- **BREAKING** `stream` or `label` in `[repos."<repository>"]`,
  `[repos."<repository>".kinds.<kind>]` or `[kinds.<kind>]` refuses the
  managed layer, and leaves a local layer not taken. The words name the
  key and the selector that takes it, as TOML writes it. Those tables
  keep the agents' settings alone.
- A place's stream is its launch's, else the first selector that gives
  one for its repository and kind, its kind, then its repository, else
  its attached drive's own, else `default`. A place's intent chooses no
  stream: the launch reads no affinity.
- A place's label is the first selector that gives one, in the same
  order, else its kind's own. A selector for a repository alone gives a
  label too.
- A selector's `repository` matches a repository by its address on its
  forge, exactly, else by its folder; where a selector names the
  address, none naming the folder matches it.
- The local layer may give `[[selectors]]`, read over the managed
  layer's by match, key by key; `[host] pin = ["selectors"]` passes all
  of them over.
- Status names the selector that gave each place its stream and its
  label, in the JSON form and the person's, and gives each selector's
  values with their layer.
- flume's host module declares `services.flume.settings.selectors`, and
  no `stream` or `label` in a kind's or a repository's table, so those
  pass undeclared for flume to refuse.
- The site's configuration reference and agent-settings guide give the
  one table.

Outside this change:

- Each host's `config.toml` is written from swancloud through
  `services.flume.settings`. swancloud's part, which afterthought
  changes, moves its streams and labels to `settings.selectors` in the
  revision that takes the flume version holding this change.
- The affinity record, which still keeps a stream and the accounts, goes
  with `flume-takes-each-agents-account-from-the-pools-strategy`, this
  change's sibling on its bolt
  (`flume-chooses-an-account-at-each-start-under-the-room-lock@d8b15625e135`).
- A landing fix and a notes place still take their origin's stream as
  their launch's
  (`a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time@9125ba3bc5c5`,
  `flume-keeps-each-origin-on-its-host-and-reads-the-sends-at-each-watch@86b79196c5d7`).

## Capabilities

### New Capabilities

- `host-selectors`: the host's one table of selectors, its form and its
  refusals, how a selector matches a repository, the one order in which
  the selectors give a place its stream and its label, the local layer's
  selectors, and the selector named in status.

### Modified Capabilities

- `streams`: a place's stream comes from the launch, the selectors in
  their order, the drive's own or `default`, and never from its intent.
- `stream-labels`: a place's label comes from the selectors in the same
  order, a repository's alone among them, else its kind's own.
- `host-configuration`: the local layer sets each selector's stream and
  label in place of the old tables' keys; the scenarios on a
  repository's tables and pins read through settings and selectors.
- `launching`: a place's stream and label take the selectors for its
  address.
- `host-module`: `settings` declares `selectors`, and a kind's and a
  repository's tables declare no stream or label.
- `seam-fakes`: the fake host scripts selectors and reads them in the
  host's one order.

## Impact

- `crates/flume/src/host/config.rs`: the reader of `[[selectors]]`,
  its refusals, its local layer and its values; the old tables' stream
  and label readers go.
- `crates/flume-seams/src/host.rs`: `StreamHeld` and `LabelHeld` carry
  the selector's match; `LabelFrom` gains `host-repository`. A place's
  held state keeps its stream's selector, and held state written
  before, which holds none, still reads.
- `crates/flume-core/src/launch.rs` and `room.rs`: the stream and the
  label each through the host's one order; no affinity in the stream.
- `crates/flume-fakes/src/host.rs`, `crates/flume/src/commands/print.rs`,
  the conformance engine's streams, labels and launching scenarios, and
  `crates/flume/tests/host.rs`.
- `nix/modules/options.nix` and its tests; `site/`'s two pages.
- Every host whose `config.toml` still gives the old keys has its
  configuration refused once it runs this version, so swancloud's
  change goes with it.
