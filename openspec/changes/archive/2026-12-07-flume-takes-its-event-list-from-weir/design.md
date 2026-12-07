# Design

## Context

See proposal.md, "Why". The tree as it stands:

- **The event list.** `crates/flume-events/src/event.rs` declares `Event`
  by a macro, `events!`, with a variant for each event of each version
  (`V2StageEnded` for version 2's `StageEnded`), `NAMES` in declaration
  order, `name`, `json`, `input`, `read` (which reads with serde and
  checks nothing), `PartialEq`, and the written form
  `{"name": ..., "args": ...}`. flume's own `place` and `version` sit
  beside them.
- **The files and the checker.** `crates/flume-events/src/schema.rs`
  lists each file of each version by `include_str!` (`files!`), finds an
  event's file and its version's `shared.schema.json`, and checks an
  event with `jsonschema`, formats on, its validators kept in a
  `OnceLock`. Its refusal quotes jsonschema's words, which can quote the
  value. The drive store's profile (`check` in
  `crates/flume/src/profiles/drive/livestore.rs`) and the fake drive
  store (`crates/flume-fakes/src/drive.rs`) call it before a commit.
- **The socket's checker.** `crates/flume-host-socket/src/check.rs`
  embeds three files and two shared files, checks with no format, and
  refuses with its own `Refused::{Unknown(String), Failed(Vec<Failure>)}`.
  `crates/flume/src/host/socket.rs` checks a `v2.Drives` with it, and
  `crates/flume/src/host/repositories.rs` words its failures.
- **Three more checkers in the tests**:
  `crates/flume-events/tests/examples.rs`,
  `crates/flume-host-socket/tests/examples.rs` and
  `crates/flume/tests/socket.rs` each build a `jsonschema` validator from
  the folder on disk. `crates/flume-events/tests/schema.rs`'s
  `each_file_of_the_schema_is_built_in` holds `schema::FILES` to the
  folder.
- **The builders.** `crates/flume-events/src/places.rs` makes each event
  of a place's facts through `Event::read` of a JSON value, and panics
  where the read fails.
- **weir at 5d17713.** Every weir crate in `Cargo.toml` and
  `Cargo.lock` stands there, and `nix/packages/git-crates.nix` holds each
  one's revision and hash. weir-resident's `Opening::new` takes the
  state folder, the store's name, the drive and its schema, and its
  commit checks nothing. `Backend::Cloud` holds the origin alone.

weir's main moves, by its first parent, from 5d17713 to 2e92243f (each
store's sync health) and then to e1109212 (weir's bolt
weir-checks-the-events-it-commits, which holds both weir's change
weir-generates-a-tools-event-list-and-its-checker and its change
weir-checks-each-event-before-it-commits-it). No revision of weir's main
holds the generator without the commit's check. At e1109212:

- `weir schema gen` writes, in each `v<N>.rs`, `SCHEMA`, the version's
  files as text; and in `mod.rs`, `VERSIONS`, `NAMES` (by version and
  then by name), `check(name, args)` through `weir_instance::check`, and,
  for a store's form, `Event`. `Event`'s variants are flume's own names,
  `V2StageEnded` among them. It gives `name`, `version`, `args`, `check`,
  `read` and `input`, the last two only once the check passes, with
  `weir_instance::Refused`; and `PartialEq`, `Eq`, `Serialize` and
  `Deserialize` of `{"name", "args"}`, closed, read through `read`.
- `weir-instance` holds the check. It builds the one validator it needs
  at each call, checks every format, keeps nothing, and refuses with
  `Unknown`, `Failed { name, failures: [Failure { at, keyword }] }`,
  `Unbuilt` or `Unread`, whose words hold no value.
- weir-resident's `Opening::new` and `Kit::store` take a
  `check::Spoken { versions, check, makers }`, and `OpenStore::commit`
  checks each event's size, spoken version, arguments and maker before
  LiveStore takes any, refusing with `CommitError::Unfit`.
  `Backend::Cloud` is `{ origin, host }`, the host `host.toml` attaches,
  which is the store's principal. A store with no backend checks no
  maker.
- The other crates' API that flume calls is unchanged, and LiveStore's
  crates and `jsonschema` stand at the versions flume takes now.

The cloud's pin of flume's store
(`boomdrive-cloud workers/control-plane/stores/flume/pin.json` on its
main) marks versions 1 and 2 spoken, and its definition names `by` as
the maker of `v1.MoveMade` alone.

The claims this design relies on:

- `each-stores-events-have-one-schema-and-one-generator@6d8c3ff23647`,
  the brief's source, which this change builds for flume
- `each-stores-schema-is-closed-json-schema-one-folder-per-version@88a1a1859a0b`
- `a-stores-schema-holds-one-file-for-each-event-with-its-permission`
- `flume-hosts-socket-schema-is-a-crate-of-its-own@51738a27d997`
- `a-refused-push-waits-on-its-copy-and-is-shown@9d364b2a05c5`, whose
  "each tool checks before it commits an event what the object checks"
  the opening's `Spoken` gives
- `every-pushed-event-is-checked-against-its-schema-version@744239aea589`
- `an-event-that-names-its-maker-is-pushed-by-its-maker@2ad4f8c4d86b`
- `each-tool-offers-only-schema-versions-the-cloud-speaks@91d76824b72e`
  and `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it@37ee35a78192`
- `a-failed-command-run-ends-in-version-two-of-flumes-store@59e63f8cb605`
- `a-tool-opens-its-store-for-a-drive-through-weir-resident@fc50793fcba9`
  and `a-store-syncs-with-its-object-while-host-toml-names-its-drive`
- `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision@ac0289e9480d`
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`
- `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d` and
  `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`
- `one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify@01b284faa918`
- weir's proposed decisions, which this change takes as weir builds them:
  `a-stores-generated-event-is-checked-and-names-a-later-version-in-its-variant@87cc6f347063`,
  `weir-instance-holds-the-one-check-of-a-value-against-its-version@a811e75b8816`
  and `weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store@178337a30175`

This design proposes one decision to Boom, caused by
`a-refused-push-waits-on-its-copy-and-is-shown`:
`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`
(decision 7).

## Goals / Non-Goals

**Goals:**

- flume writes no list of its events, of its schema's files or of its
  versions, and no checker: each comes from weir's generated Rust, and
  every check of a value against its version in flume, its tests among
  them, is that one.
- No event that flume commits fails the cloud's check of its size, its
  spoken version, its arguments or its maker.

**Non-Goals:**

- flume's gate check that each version flume lists as spoken is one the
  cloud's pin on main marks spoken, byte for byte (finding 6 of the
  review, `each-tool-offers-only-schema-versions-the-cloud-speaks`). It
  reads another repository's pin, and is a change of its own.
- Showing a refused push with a store's sync health in flume host's
  status, which flume's bolt flume-host-shows-each-stores-sync-health
  builds.
- Any change to flume's schemas, to weir, or to the cloud.

## Decisions

### 1. weir's crates move together to e1109212

Every weir crate of `Cargo.toml` stands at e1109212, and `weir-instance`
joins the workspace's dependencies at the same revision. The comment
above them names e1109212 and what it brings: the generated event list
and check, `weir-instance`, the commit's check as the cloud speaks the
store, and each store's sync health. `Cargo.lock` moves the weir
packages and adds `weir-instance`.
`nix/packages/git-crates.nix` moves each weir entry to e1109212 with the
hash that its header says how to take, and gains
`"weir-instance-0.0.0"`.

Alternative: the revision ee4aaf35, where weir's change for the event
list landed on weir's bolt, before the commit's check. It is no revision
of weir's main, and flume takes weir's crates at one revision of weir's
main, as `Cargo.toml` says; weir's crates move together
(`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`).

### 2. Both crates' Rust is written again by weir at e1109212

`crates/flume-events/src/generated/` and
`crates/flume-host-socket/src/generated/` hold what
`weir schema gen <crate>/schema --rust <crate>/src/generated` writes,
run with the `weir` that
`cargo install --locked --git https://github.com/boomdrivedev/weir --rev e11092127c0bb0e299916b708240f92cf3fd63b6 weir --root <folder of the place's scratch>`
builds, as flume's earlier moves of weir did. Each crate takes
`weir-instance` beside `serde_json`, `serde` and `livestore-schema`,
which the generated Rust needs. The socket's schema is in a store's
form, so its `mod.rs` holds an `Event` of its three messages too, which
flume does not use; the generated module allows dead code.

### 3. flume-events gives the generated items, and keeps what an event means

`crates/flume-events/src/lib.rs` gives
`pub use generated::{check, v1, v2, Event, NAMES, VERSIONS}` and
`weir_instance::{Failure, Refused}`, so flume's crates name weir's
refusal through flume-events. `event.rs` loses `events!` and every item
that the generated `Event` gives, and keeps flume's own `impl Event`:

- `place(&self) -> Option<&str>`, as today;
- `fits(&self) -> Result<(), String>`: the generated `check`, its
  refusal in weir's words, which name the event and each place and
  keyword, followed by the event's place where it names one. It holds no
  value of the event's. The drive store's profile and the fake drive
  store refuse a commit with these words, so the two refuse alike.

`src/schema.rs` and the module `flume_events::schema` go: the files are
in each `v<N>.rs`'s `SCHEMA`, and `check` is the generated one. Callers
change with the API: `json()` is `args()`; `read` and `input` give
`Result<_, Refused>`, which a caller that words a `String` turns with
`to_string()`; `NAMES` is by version and then by name, and no caller
reads its order.

Alternative: keep `json()` beside `args()` in flume's own `impl`. It
keeps two names for one thing.

### 4. A place's events are made as their types, unchecked

`places.rs` makes each event from a place's facts by reading the JSON
into the version's type, `serde_json::from_value::<v1::QuestionAsked>`
and the like, and `Event::from` it, through one helper that panics only
where the facts do not read into the type, which is a fault of flume's.
It does not make them through `Event::read`, which now checks: the
check refuses words of more than 8000 characters, so an agent's long
question would panic where flume host makes it. The event is made, and
the commit refuses it with its words, as the drive store scenario
`an event its schema refuses` proves.

Alternative: the builders give `Result`. Each caller would turn a
refusal into the commit's refusal, which the commit already gives.

### 5. The profile checks, then gives the checked input to weir-resident

The drive store's profile holds each event through `Event::fits` before
its guard of a repeated commit, as it holds each event through
`schema::check` today, so a commit past a schema is refused before any
read of the store and with the same words in the fake. It then makes
each taken event's input with `Event::input`, refusing in its words, and
commits them through weir-resident, whose `CommitError::Unfit` it gives
as its text. One event is checked three times, by `fits`, `input` and
weir-resident's commit. Each check builds one small validator, which
costs little at the rates flume commits (weir's design of
`weir-instance`, decision 2).

Alternative: drop `fits` and rely on `input` and weir-resident's check.
The guard would read the store before a schema's refusal, and the fake
would refuse with other words than the profile.

### 6. flume-host-socket gives the generated check and weir's refusal

`crates/flume-host-socket/src/lib.rs` gives
`pub use generated::{check, v1, v2, NAMES, VERSIONS}` and
`pub use weir_instance::{Failure, Refused}`, and `src/check.rs` goes.
`socket.rs` refuses a `v2.Drives` with the refusal's words.
`repositories.rs` words each `Failed` failure by its `at` as today,
`Unknown { name }` as today, and `Unbuilt` and `Unread` as a fault of the
socket's schema, naming the message. The socket's check now checks
formats; its schema gives none, so it refuses nothing it took.

### 7. flume-events lists the versions the cloud speaks, and the profile opens each store with them

flume-events gives `SPOKEN: &[u32] = &[1, 2]`, the versions of flume's
store that the cloud's pin on main marks spoken, and
`MAKERS: &[(&str, &str)] = &[("v1.MoveMade", "by")]`, the cloud's
`authors` of flume's store. The drive store's profile writes
`SPOKEN: weir_resident::check::Spoken` from them and the generated
`check`, beside its `schema()`, and `profiles::drive_store` gives it to
`Opening::new`. So weir-resident's commit refuses an event of a version
the cloud does not speak, one past a sync message's size, and a
`v1.MoveMade` whose `by` is not the host that `host.toml` attaches. A
unit test holds each spoken version to `VERSIONS`, and each maker to an
event of `NAMES` whose schema requires the field.

Alternatives:

- The spoken versions are the generated `VERSIONS`. `VERSIONS` lists
  each version the tree holds, and a version reaches flume's main before
  the cloud's pin marks it spoken
  (`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`).
  flume would then commit events of a version the cloud refuses, which
  wait on the copy, where the decision asks the host to refuse them at
  the commit.
- `Spoken` as a `const` of flume-events, beside the generated module, as
  weir's design puts it. flume-events would take weir-resident, and with
  it tokio and LiveStore's client, while flume-seams and the fakes take
  flume-events for its types alone.

### 8. The tests hold every value through their crate's check

Each test that held a value to a schema with a validator of its own
holds it through its crate's generated `check`:
`crates/flume-events/tests/examples.rs`,
`crates/flume-host-socket/tests/examples.rs` and
`crates/flume/tests/socket.rs`. A test that compared jsonschema's words
compares the failures' places and keywords. Format checks are on in the
socket's tests too. `crates/flume-events/tests/schema.rs`'s
`each_file_of_the_schema_is_built_in` goes, since
`events:schema-generated` holds each file's text in `v<N>.rs` byte for
byte; `the_schemas_versions_and_names_are_weirs` holds `VERSIONS` and
`NAMES` to the folder. `crates/flume/tests/profiles/drive_livestore.rs`
reads an event's examples from its file on disk. `jsonschema` leaves
`[workspace.dependencies]` and the manifests of flume-events,
flume-host-socket and flume.

### 9. The callers of weir-resident's changed types

`profiles::drive_store` gives `Opening::new` the profile's `SPOKEN`.
The tests that build or compare `Backend::Cloud`
(`a_drives_sync_follows_its_host_toml_with_no_restart` in
`crates/flume/src/resident.rs`, and
`an_attached_drives_store_syncs_at_its_files_origin` in
`crates/flume/tests/profiles/drive_livestore.rs`) name the host as
well, the `host_id` of their `host.toml`.

## Risks / Trade-offs

- [flume's bolt flume-host-shows-each-stores-sync-health moves weir to
  2e92243f in the same lines of `Cargo.toml`, `Cargo.lock` and
  `git-crates.nix`] → e1109212 holds 2e92243f, so the branch that lands
  second keeps e1109212 in its merge, with its hashes.
- [A served commit's events are read on flume host through the
  generated `Deserialize`, which checks them] → An event past its schema
  is refused where flume host reads the client's ask, in weir's words,
  which name the event and where it fails, as the commit's refusal does.
- [A value past its schema that a test makes by hand now fails at its
  read in place of its commit] → The tests that commit such an event on
  purpose make it through `places.rs`'s builders or a version's type
  (decision 4).
- [`SPOKEN` drifts from the cloud's pin] → A version the cloud stops
  speaking is never dropped from its pin; a version flume adds is listed
  once the pin marks it. The gate's check against the pin is apart
  (Non-Goals).
- [`MAKERS` drifts from the cloud's `authors`] → A field the cloud adds
  and flume leaves out is refused by the object, and waits on the copy.
