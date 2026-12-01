# Design

## Context

See proposal.md for why. flume holds one public schema today, its store's, in `crates/flume-events/schema/`: closed JSON Schema of draft 2020-12, one folder `v<N>` for each version, one file `<Name>.schema.json` for each event with its permission in `x-permission`, and one `shared.schema.json` for the definitions that a version's events share. `crates/flume-events/src/generated/` holds the Rust that weir's generator writes from it, and `tests/generated.rs` holds the two alike through `weir_schema::check`, so the gate needs no `weir` binary. weir's crates are taken at one revision, `def4ff558d4193eea85baed6f56e7c475cbc2d3f`, `weir-schema` among them.

weir reads one folder as one schema: `weir schema gen <schema>` and `weir schema check <schema>` take each `v<N>` under the folder as a version of that schema and refuse any other entry. Its store form takes `x-permission` at an event's root and gives each event LiveStore's `Event` derive with its name `v<N>.<Name>`. Its calls form refuses `x-permission`. An event's file holds no definitions of its own and refers only to its version's `shared.schema.json`. weir writes an integer as `i64`, and a shared definition of an integer as a newtype.

In flume, room is how many more agents may run (`how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it`). Status gives the host's and each stream's room as its bound less its agents running, 0 at the least, and none where there is no bound. A bound is a whole number from 1 (the `streams` spec). A priority is an `i64`.

A change runs beside this one, `each-place-is-a-state-machine-built-from-its-events`. It rewrites version 1 of the store's schema, the events and the tests of `crates/flume-events`, and the `drive-store-schema` spec.

This design relies on these claims:

- `each-stores-events-have-one-schema-and-one-generator`: the messages of flume host's socket take a store's form, and weir's generator writes their Rust.
- `each-stores-schema-is-closed-json-schema-one-folder-per-version` and `a-stores-schema-holds-one-file-for-each-event-with-its-permission`: the folder's layout and each file's form (decisions 1 and 2).
- `flume-hosts-socket-is-a-hosts-call-with-a-pinned-schema` (proposed): the socket's messages are a schema in flume's repository that a cloud pins, and version 1 holds `v1.Capacity` alone (decision 3).
- `flumes-events-name-the-permissions-a-host-a-planner-and-an-operator-hold` (proposed): a host's report needs `fw.host.report` (decision 3).
- `the-cloud-leads-each-stores-schema`, `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it` (proposed) and `each-tool-offers-only-schema-versions-the-cloud-speaks`: a version is written here, pinned and spoken there, and only then offered by a release of flume (non-goals, risks).
- `how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it`: what a bound and a room are (decision 3).
- `each-part-is-a-moon-project`: the new crate is a moon project of its own (decision 5).
- `code-outside-a-profile-names-no-tool`: the crate names no tool.

## Goals / Non-Goals

**Goals:**

- Version 1 of the schema of flume host's socket is in flume's main, in one folder that a pin can name, held to weir's form by weir's own reader.
- The Rust of each message is weir's, held byte for byte by a test.
- The change merges apart from `each-place-is-a-state-machine-built-from-its-events`.

**Non-Goals:**

- Opening the socket, the frame around a message, or sending `v1.Capacity`. A later step of flume host does that, and takes this crate.
- The TypeScript of the messages. Whoever pins the schema writes its own with weir's generator.
- A check in flume's gate that a release offers only a version that the cloud speaks (`each-tool-offers-only-schema-versions-the-cloud-speaks`). This change offers no version, since nothing sends one. The step that sends adds it.
- A bound on the streams a host's configuration declares, or on their names.

## Decisions

### 1. The socket's schema is a crate of its own, `crates/flume-host-socket`, its folder `schema/`

A new crate `flume-host-socket` holds the schema at `crates/flume-host-socket/schema/`, its Rust at `src/generated/`, and its tests. That folder is the one a pin names. It holds the socket's versions alone, so weir reads it as one schema, and a version of the socket moves apart from a version of the store.

The crate is the socket's, as `flume-events` is the store's. The later step's flume host takes it as a dependency. It names no tool and no cloud. This change proposes the decision to Boom as `flume-hosts-socket-schema-is-a-crate-of-its-own`.

Alternatives:

- A second folder in `flume-events`, such as `crates/flume-events/socket/`. The crate would hold two schemas with two readers, its name and description would say the store, and its `lib.rs`, `Cargo.toml` and tests are the files the change beside this one rewrites.
- A folder in the binary's crate, `crates/flume/`. The schema's checks would run in the slowest project of the workspace, and only the binary could take the Rust.
- `crates/flume-events/schema/` itself, as a second message beside the store's events. weir would read the socket's message as a store's event, and a store's version would carry it.

### 2. The schema takes a store's form

Each message is one file, `<Name>.schema.json`, named `v<N>.<Name>`, closed, with its permission in `x-permission` at its root and at least one example in `examples`. weir checks it in its store form, the form that takes a permission. The generated Rust gives each message LiveStore's `Event` derive with its name, `v1.Capacity`, which the later step's frame names. So the crate takes `livestore-schema` for that derive, as `flume-events` does. Nothing commits a message to a store.

Alternative: weir's calls form. It refuses `x-permission`, and the socket's messages each need one.

### 3. Version 1 holds `Capacity` alone

`v1.Capacity` names `fw.host.report`. Its fields are the host's `running`, `bound` and `room`, and `streams`, as the `host-socket-schema` spec gives them, with these ranges:

| field | of the host and of each stream |
|---|---|
| `running` | an integer of 0 or more |
| `bound` | an integer of 1 or more, or null for unbounded |
| `room` | an integer of 0 or more, or null for unbounded |
| `priority` | an integer, a stream's alone |
| `name` | 1 to 64 characters, a stream's alone |

`streams` holds at most 16 streams. `shared.schema.json` defines `stream`, the object that `streams` repeats, so that weir names its type `Stream`. Each integer is written in its property, so that each is an `i64` in Rust and no newtype. The file gives two examples: a host bounded at 4 with 3 running and its streams `default`, unbounded, and `work`, full at a bound of 2; and an unbounded host with `default` alone.

A room may be 0. A host or a stream whose agents running reach its bound has no room left, and status gives it as 0. flume host sends its capacity on each change of its room (`flume-host-keeps-its-socket-alive-with-websocket-pings`), so the capacity of a full host is one it sends. A room of 1 or more, or null, as the brief words it, would refuse that message. A version that a cloud speaks cannot change (`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`). A bound stays 1 or more, as flume's configuration takes it.

### 4. Tests hold the schema, its Rust and its examples, as `flume-events`' do

- `tests/generated.rs`: `the_generated_rust_is_what_weir_writes` runs `weir_schema::check` on the schema in the store form with the Rust output alone, and holds that a copy of the folder with one byte of `v1.rs` changed is named `v1.rs`.
- `tests/schema.rs`: `version_one_holds_the_capacity_alone` reads the schema through `weir_schema::read_schema` and `check_schema`, and holds version 1 to its one message, its permission and its required fields.
- `tests/examples.rs`: `each_example_reads_through_its_type_and_its_schema` holds each example to its JSON Schema with `jsonschema`, retrieving `shared.schema.json` from the version's folder, and reads it through `v1::Capacity` back as the same JSON. `the_schema_takes_each_range_and_refuses_beyond_it` and `the_capacity_is_closed` hold the spec's other scenarios.

The Rust is written once with the `weir` binary at the workspace's revision of weir, built into the place's scratch, and never by hand. `lib.rs` takes it as `flume-events` does, `#[rustfmt::skip] #[path = "generated/mod.rs"] mod generated;`, and gives `v1`. `treefmt.nix` excludes `crates/flume-host-socket/src/generated/*` by name, with its reason. `jsonschema` and `weir-schema` are the crate's dev-dependencies, since only its tests read the schema.

### 5. The crate is the moon project `host-socket`

`.moon/workspace.yml` lists `host-socket: 'crates/flume-host-socket'`. Its `moon.yml` has `format`, `lint` and `test`, each tagged `check-fast`, with the inputs that `crates/flume-events/moon.yml` names for its own folder. No other project's inputs name the new crate, since no crate takes it yet. The lists of crates and projects in `README.md`, `CLAUDE.md` and the site's `architecture/overview.md` gain it.

### 6. The change merges apart from the change beside it

No file under `crates/flume-events/` changes, and no spec that the change beside it changes. The two changes share only `Cargo.toml`'s `members`, `Cargo.lock`, `.moon/workspace.yml`, `treefmt.nix`'s excludes and the three lists of crates. This change adds one line or one row to each.

## Risks / Trade-offs

- [A host's configuration may declare more than 16 streams, or a stream whose name is longer than 64 characters, and version 1 refuses its capacity] → flume's configuration bounds neither today. The step that sends the capacity decides what flume host does with a host that version 1 cannot carry.
- [Version 1 changes after a cloud pinned it] → Until a cloud's pin on its main marks version 1 spoken, version 1 can change, and the pin moves to take it. Once it is spoken, a change is a new version (`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`).
- [weir's revision moves] → The chore that moves weir's crates writes the Rust of both schemas again. Each crate's `the_generated_rust_is_what_weir_writes` fails until it does.
- [A spec of the socket elsewhere words a room as 1 or more] → What decodes a message is the pinned schema, so its reader takes a room of 0 as this file gives it. The difference in words goes to whoever owns that spec.
