# Design

## Context

See proposal.md for why. flume host opens each drive's store through
the drive store seam, whose one profile is LiveStore's
(`profiles/drive/livestore.rs`), over weir-resident's open store. flume
host keeps each open store in its slots (`resident::Opened`) as the
seam's `Arc<dyn DriveStore>`. Its lead answers a `read` ask with the
stores' document: each open store's id, drive and places, and each store
that is not open with why. `flume store` prints that document
(`reads-go-through-the-resident`, `each-command-of-flume-asks-flume-host`).

weir at 2e92243f gives `OpenStore::health`, read with no call to the
network: `NoBackend`, or `Cloud` with `connected`, `waiting`,
`last_error` (its words and its time on the store's clock) and
`token_refusal` (weir's spec `store-sync-health`). The health is plain
data, so a tool's test builds one with no store. weir between 5d17713
and 2e92243f changes weir-resident alone: the health, and a watch on
LiveStore's backend, which takes `livestore-core` at fc59ceea and
`futures`. weir-schema does not change, so flume's generated Rust stays
as it is.

The change stands on main's move of weir's crates to 5d17713 (the
archived change `the-weir-crates-move-to-5d17713`, landed in main at
4d54d0fdd), which gives each integer of flume's schemas its maximum.
weir's check at 2e92243f refuses flume's schemas without it. So the base
of this place holds main at 4d54d0fdd or later before the change is
built.

The claims this design relies on:

- `a-refused-push-waits-on-its-copy-and-is-shown`: the copy keeps a
  refused push and shows the refusal and its reason with the store's
  sync, on a host in the tool's own report.
- `a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend`
  (proposed): weir-resident answers the health.
- `a-stores-sync-keeps-the-clouds-refusal-of-its-token-for-an-hour`
  (proposed): the token refusal, and when weir drops it.
- `a-store-syncs-with-its-object-while-host-toml-names-its-drive`: a
  store has the cloud as its backend while `host.toml` names its drive,
  and none otherwise.
- `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`:
  LiveStore's crates stay at weir's fc59ceea.
- `code-outside-a-profile-names-no-tool` and
  `a-profile-implements-its-seams-interface-and-nothing-of-the-core`:
  the seam's types name no tool, and the profile alone reads weir's
  health.
- `one-conformance-suite-holds-every-profile-to-flumes-contracts` and
  `a-fake-is-proved-by-its-seams-suite-alone`: the seam's new operation
  has its scenario, which the fake and the profile pass.
- `reads-go-through-the-resident` and
  `each-surface-answers-from-one-core-in-one-form-that-only-gains-fields`:
  `flume store` asks flume host, and the document gains one field.
- `flume-host-answers-status-from-the-status-it-keeps`: why the sync is
  in the stores' document and not in status.
- `flume-tells-no-person-anything-by-itself`: flume host shows the sync
  when asked, and says nothing of it by itself.
- `no-record-of-weirs-holds-a-secret`: no part of a token is in the
  health, so none is in the document.
- `a-residents-core-stays-synchronous-behind-a-tokio-edge`: the seam's
  read is synchronous, as weir's health is.

## Goals / Non-Goals

**Goals:**

- Each open store in flume host's stores' document gives its sync, read
  at the ask.
- The drive store seam gives a store's sync in flume's own types, so
  the fake and the profile give it alike.

**Non-Goals:**

- The refused event and the cloud's reason as a part of their own. weir
  reports them with a store's health in its change
  `a-refused-push-is-shown-with-the-stores-sync-health`, which is not on
  weir's main. Until flume takes a weir that gives them, a refused push
  shows as the sync's last error, in the cloud's words. When it does,
  the store's `sync` gains a field.
- A store's sync in `flume status`, the herdr plugin's lines or the
  Claude Code plugin's status line.
- A line that flume host says by itself when a store's sync fails.
- The stores of other tools. sluice and Boom open their own stores
  through weir-resident, and show their health in their own reports.

## Decisions

- **The sync is in the stores' document, read at each ask.** flume host
  answers a `read` ask anew at each ask, and reads each open store's sync
  there. `flume store` prints the document, so it shows each store's
  sync with no change of its own. This is flume's report of its stores
  on the host, the one that
  `a-refused-push-waits-on-its-copy-and-is-shown` calls the tool's own.
  The new claim `flume-store-gives-each-open-stores-sync-read-at-the-ask`
  (proposed) records the choice.
  - Not in `flume status`'s host: flume host keeps status between
    changes and reads it again only after a change that it learns of
    (`flume-host-answers-status-from-the-status-it-keeps`). weir answers
    the health only when asked, and gives no notice when it changes. So
    a sync in the kept status would be stale, or flume host would read
    each store's health on a clock to learn of a change. Status gains
    the sync when weir gives such a notice.
- **The seam gives the sync in flume's own types.** `DriveStore` gains
  `sync`, which answers a store's sync or why it cannot give one.
  flume-seams holds the types: a sync with no backend, or the cloud's
  with `connected`, `waiting`, `last_error` (its `words` and `at`) and
  `token_refusal`. The names are weir's, so a reader of weir's spec reads
  flume's form. The types name no tool, and their serde form is the
  document's: `{"backend": "none"}`, or `{"backend": "cloud",
  "connected": <bool>, "waiting": <count>, "last_error": {"words",
  "at"} | null, "token_refusal": <words> | null}`. `last_error` and
  `token_refusal` are written as null where none, so each part is in
  every cloud sync.
  - Not the lead reading weir's health from its own `OpenDrive`: the
    lead keeps each store as the seam, and a test of the document over
    the fakes needs the fake to give a sync.
  - Not a default method on the trait: a wrapper that forgot to forward
    the sync would hide it. Each implementation answers on its own.
- **Each implementation's answer.** The LiveStore profile gives weir's
  health part by part, at any time, the shut's health among them, since
  weir answers it then. `at` is RFC 3339 text in UTC. The fake drive
  store gives the sync that a test sets, none until it sets one, as it
  gives each other scripted answer. The slot that forwards each commit
  (`resident::Moving`) forwards the sync. A store that is not open
  (`resident::Shut`, the fakes' `Unopened`) answers why, as its other
  reads do. The client's store over flume host's socket
  (`served::SocketDrive`) answers that a store's sync is read through
  flume host's `read` ask: no command builds its core to read a sync.
  The tests' own stores answer as their other calls do: `Panics`
  panics, and `Strays` forwards to the store it wraps.
- **One builder of the stores' document.** The lead's `document` and the
  test `Drives` of `served.rs` both build the document through one
  function of `resident.rs`, over the open stores and the stores that are
  not open. So the unit test of the socket's `read` ask holds the form
  that flume host answers. A store whose places or sync cannot be read
  refuses the document, as its places do now.
- **weir's crates move to 2e92243f, LiveStore's stay.** `Cargo.toml`,
  `Cargo.lock` and `nix/packages/git-crates.nix` move each weir crate
  from 5d17713 to 2e92243f. `livestore-core` is already in the lock and
  in git-crates.nix at fc59ceea. 2e92243f is the landing of the sync
  health on weir's main; a later weir moves the event check on commit
  in, which is not this change's.
- **The protocol stays 4.** The document gains a field and no ask
  changes, so an older client reads it as before.

## Risks / Trade-offs

- [The place's base lacks main's move to 5d17713, and weir at 2e92243f
  refuses flume's schemas] → The base takes in main at 4d54d0fdd or
  later, and this place takes in its base, before the first task. Its
  check fails on a tree without the maximums, and the task does not
  give them again.
- [weir keeps the last error while the store is open, after the sync
  gets past it] → The document gives `connected`, `waiting` and the
  error's `at` beside it, so an error older than a sync that connects
  and holds nothing back reads as past.
- [A test that waits for a store's last error waits on weir's sync]
  → It reads the sync until it holds a last error, under the kit's
  paused clock, which LiveStore's backoff advances, within a bound that
  fails with the sync last seen.
- [The fake gives a scripted sync, and the profile gives weir's] →
  The suite's scenario holds both to a store with no backend, and the
  profile's tests hold its reading of weir's health part by part.
