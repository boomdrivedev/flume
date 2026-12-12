# Design

## Context

See proposal.md, "Why". The design rests on these accepted claims:

- `each-machine-tells-the-cloud-its-sets-version-and-each-tools@66347c153638`: the set carries its own version and each tool's, read on the machine with no network; on each connection flume host tells the cloud the set's version and each tool's, by a message of a new version of its socket, which the cloud speaks before flume host sends it; a machine with no set tells flume's version; the cloud first, then flume host and the set, then Machines.
- `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@585de421af60` and `the-cloud-leads-each-stores-schema@a39b25c328db`: flume host's socket is a schema that boomdrive-cloud defines, and a new version is a change of boomdrive-cloud first. `flume-hosts-socket-schema-is-a-crate-of-its-own@51738a27d997`: flume holds the socket's schema in `crates/flume-host-socket/schema/`, one folder for each version, until flume pins the published copy in a change of its own.
- `each-stores-schema-is-closed-json-schema-one-folder-per-version@22141cfcf404`, `a-stores-schema-holds-one-file-for-each-event-with-its-permission@75985c6e943b`, `a-stores-schema-gives-only-limits-both-ends-check@13533e9c8771`, `each-stores-events-have-one-schema-and-one-generator@357351239810` and `a-released-schema-version-never-changes@063543dc9215`: each version is a closed folder, one file for each message with its permission, limits both ends check, the Rust that weir's generator writes, and a version's tree kept.
- `flume-hosts-socket-is-a-hosts-call-with-a-pinned-schema@89706a34d070`, `flume-host-holds-a-socket-for-each-attached-account-and-sends-each-change-of-its-capacity-once@f2b3518610fa`, `flume-host-keeps-its-socket-alive-with-websocket-pings@d9c550195b6e` and `each-host-has-one-host-object@147807a03493`: the socket, its frames, its ids, what goes first and what goes again.
- `each-tool-offers-only-schema-versions-the-cloud-speaks@eed559941302` and `flume-hosts-socket-version-4-carries-each-accounts-waiting-stages-and-the-clouds-spoken-versions@0f1153b309b4`: flume host sends a version's message only on a connection where a `v4.Spoken` named that version, since the cloud closes the socket with `1008` at a frame it does not speak, and that close stops the account's socket.
- `a-build-takes-its-version-from-its-tree@b97cf1919925` and `main-names-version-0-0-0@beed3874e15c`: flume's version is the one its build carries.
- `each-release-names-each-tools-least-version@f082b967efe4`: the set names each tool's version in it. The narrative `what-boomdrive-delivers@d2d4f4f725be`: "The family's set gives every value that the recipe knows. A host says only its own, through a tool's own settings, never by a file or script beside the set."
- `the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it@0770e491d65b` and `flumes-telemetry-goes-only-where-the-hosts-managed-layer-says@bfbb6d5fcfe3`: a table that is the managed layer's alone, refused where it does not read, and set by no local layer.
- `code-outside-a-profile-names-no-tool@689dfd51f07b`, `each-surface-answers-from-one-core-in-one-form-that-only-gains-fields@3fa3e02b37a9` and `a-residents-core-stays-synchronous-behind-a-tokio-edge@914dd32ed8dd`: the core gives what it reads from the host's configuration through the `Host` seam, and `socket.rs`, which is no seam, holds the code that reaches the cloud.
- `no-open-source-tool-needs-the-cloud@5c59091d89e0`, `each-line-of-flume-host-about-the-cloud-starts-with-its-utc-time@54096774622d` and `flumes-pages-and-help-speak-to-any-hosts-operator@5a7858589d34` bind the socket's lines and the operator's pages.

What flume has today, on this change's base:

- `crates/flume-host-socket/schema/` holds versions 1 to 4. The cloud holds the same folders as its own definitions, at `workers/control-plane/sockets/flume-host/schema/` of boomdrive-cloud.
- `crates/flume/src/host/socket.rs`: `carry` builds a core at its start and at each move of `changed`, reads `Engine::capacity()` through `Tasks::core`, and gives each reading to `Capacities`, whose channel every account's socket follows. `v1.Capacity` keeps one id across every account until what version 1 carries changes. Each connection's `Reported` keeps the versions that each `v4.Spoken` named. `LastListed` keeps an account's last `v4.Capacity` and its id across its connections.
- `crates/flume/src/host/config.rs` reads the managed and the local layer. A top-level table that it does not know passes unread, so an earlier flume reads a `[set]` as nothing. `[telemetry]` is a table of the managed layer's alone, and the `Host` seam gives it, `None` by default.
- `nix/modules/options.nix` declares each table flume reads, typed, with `telemetry` among them.

## Goals / Non-Goals

**Goals:**

- flume's part of `each-machine-tells-the-cloud-its-sets-version-and-each-tools`: version 5 of the socket's schema, the set's versions read from flume's own settings, and `v5.Versions` sent only to a cloud that speaks version 5, testable against a stand-in cloud and over the fakes.
- One owner for each version: the set gives its own and each tool's, flume's build gives flume's.

**Non-Goals:**

- The cloud's side: version 5 defined and spoken, 5 named in `v4.Spoken`, the versions kept on the Host object, Machines and the machine's own page. That is boomdrive-cloud's.
- The set's side: writing `services.flume.settings.set` from the set's version and each tool's. That is boomdrive's change `the-set-tells-flume-host-its-version-and-each-tools`.
- Pinning boomdrivedev/schemas. flume takes the published copy in a change of its own.
- Any change to `flume status`'s form, or to flume's store. Status gives `[set]`'s keys as it gives every value with its layer.
- Proof at a running cloud. `flume:cloud` gains no step until the cloud speaks version 5.

## Decisions

### 1. Version 5 holds `Versions`: the set's version and each tool's

`crates/flume-host-socket/schema/v5/` holds `Versions.schema.json` and a `shared.schema.json` of its own. `v5.Versions` names `boomdrive.host.report`, is closed, and requires:

- `set`: the set's version, or null where the host runs no set.
- `tools`: 1 to 64 tools, each a closed object requiring `name`, 1 to 64 characters, `^[a-z0-9][a-z0-9-]{0,63}$`, and `version`.

A version is `^[0-9][0-9A-Za-z.+_-]{0,63}$`: 1 to 64 characters, a digit first. It takes each SemVer, a pre-release and a build among them, and a version of a package that the set takes from outside the family, such as `0-unstable-2026-12-01`. It refuses `v0.55.4`, so the cloud shows the set as `v0.55.4` from `0.55.4` and never as `vv0.55.4`. The schema says nothing of the tools' order or of a tool named twice. Its examples give a set with five tools, and a `set` of null with `flume` alone.

- Not taken: `tools` as a map from a tool's name to its version. weir's form takes a map only as `additionalProperties` with no `propertyNames`, so the schema could bound neither the names nor how many, and both ends check only what the schema gives (`a-stores-schema-gives-only-limits-both-ends-check`).
- Not taken: flume's version as a field of its own beside `tools`. flume is one of the tools, and the machine's page lists each tool alike.
- Not taken: the versions added to `v1.Capacity` or `v4.Capacity`. A spoken version keeps its tree, and the capacity goes at each change of the host's room, where the versions change only at an install.

### 2. Version 5's files are the cloud's definition

The cloud defines each schema that it reads first (`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`). So `crates/flume-host-socket/schema/v5/` is boomdrive-cloud's `workers/control-plane/sockets/flume-host/schema/v5/`, byte for byte, as boomdrive-cloud's main holds it, and decision 1 is the shape that both define. weir's generator writes `src/generated/v5.rs` from it at the workspace's revision of weir, `47487cc3b530ca373cf59ae531976bc45a1774e3`, and the crate's tests hold the files to this change's spec. Where the cloud's main holds no version 5, or one whose message differs from this change's spec, the apply stage stops short and says what it found.

- Not taken: flume writes version 5 and the cloud copies it, as versions 2 to 4 went. The person ruled that a new version is a change of the cloud first.

### 3. flume host reads the set's versions from its managed layer's `[set]`

The set says its version and each tool's through flume's own settings: the managed layer's `[set]`, with `version` and `[set.tools]`, each tool by its name with its version. The set writes it through `services.flume.settings.set`, as it writes every other value of flume's that it knows (`what-boomdrive-delivers`; `each-release-names-each-tools-least-version`). flume host reads it with no network at each reading, as it reads every key of the file. flume names no tool of the set in its code: the names are values of the configuration.

- Not taken: a file of versions that the set installs beside flume's settings. It is a file beside the set, which the family's principles forbid, and status could not give it with its layer.
- Not taken: flume host running each tool's `--version`. It starts processes, needs each tool on the service's path, names tools in the core, and gives no version for a tool whose command does not answer as flume expects.
- Not taken: the versions in the environment of flume host's service. The service's environment is no setting of flume's, and status could not give it with its layer.

### 4. flume's own version is its build's

`v5.Versions` names `flume` at the version that flume's build carries, `flume::VERSION`, in every case: with no `[set]`, and where `[set.tools]` names `flume` at another version. A host can install its own flume beside the set's (`services.flume.package`), and the running build alone knows which it is. `[set.tools]` may name `flume`, and flume host passes that entry over.

- Not taken: `flume` in `[set.tools]` refused. The set lists each of its tools alike, and a refusal stops every reading of the configuration over a key that only says what flume knows better.
- Not taken: the table's `flume` taken. A host's own flume would be shown as the set's.

### 5. `[set]` is the managed layer's alone, and its forms are version 5's

`[set]` is read as `[telemetry]` is: the managed layer's alone, outside the local layer's list, so a local layer that sets any key of it is not taken. `[set]` requires `version`. Each version takes decision 1's form, each tool's name takes decision 1's form, and `[set.tools]` names at most 63 tools other than `flume`. A `[set]` that breaks any of these is refused naming its key, as any key of the managed layer that does not read is. So every configuration that flume takes gives a `v5.Versions` that version 5's schema takes: a fault is found where status names it, and never as the cloud's `1008`, which stops the account's socket.

The `Host` seam gives the set as the configuration stands, `None` by default; the host profile gives its configuration's `[set]`, and the fakes give what a test sets. `Engine` gives it to the socket, read in the same core call as the capacity.

- Not taken: the local layer sets `[set]`. The set is what the configurer installed, and a person's local word cannot change what is installed.

### 6. `v5.Versions` goes at the cloud's `v4.Spoken` naming 5, and again at each change

The versions are the host's, so they go to every account alike, as `v1.Capacity` does. `carry` reads them with the capacity at each reading and forms `v5.Versions`. Where it differs from the one before, it goes into a channel of its own under a new id, a random UUID of version 4; where it is the same, it keeps its id and nothing moves. Each connection follows the channel:

- At the first `v4.Spoken` on the connection that names 5, the connection sends the channel's `v5.Versions`, after the account's `v4.Capacity` where that `v4.Spoken` also names 4.
- From then on it sends `v5.Versions` at each move of the channel.
- A connection where no `v4.Spoken` named 5 sends no frame of version 5.

The channel keeps the last `v5.Versions` and its id across reconnects, so a connection opened again sends it under the id it was last sent with where it did not change, and under a new id where it did.

The decision says that a machine whose tools change connects again. flume host is started again only where its own package changes, so a set's switch that moves only another tool rewrites the configuration and starts nothing. flume host sends the versions again at its next reading instead, which gives the decision's outcome, the cloud holds the versions that the machine runs now, with no reconnect.

- Not taken: each socket closed and opened again at a change of the versions. The cloud would show the host gone for a moment, and the backoff and the socket's lines would act for no failure.
- Not taken: `v5.Versions` on every connection, with no `v4.Spoken` read. A host can reach a cloud that does not speak version 5, which closes the socket with `1008` and stops it until its `host.toml` is written again.
- Not taken: one id for each account. The versions are the same on every account's socket, so one id lets the cloud see one change once.

### 7. The flake declares `set`

`services.flume.settings` declares `set` with `version` and `tools`, each version typed at evaluation to decision 1's form, so the set's module fails at evaluation, naming its option, before flume would refuse the file. The names of `tools` pass untyped to flume, which refuses a name that does not read.

### 8. The operator's pages

`site/src/content/docs/reference/configuration.md` gives `[set]`: what it holds, who writes it, that flume's own version is its build's, its forms, and that the local layer sets none of it. `site/src/content/docs/reference/commands.md` gives, in `flume host`'s section, `v5.Versions` among the frames flume host sends and when. Each names no cloud's product and no hosting (`flumes-pages-and-help-speak-to-any-hosts-operator`).

### 9. The decisions are proposed to Boom

Decisions 1, 2 and 6 bind what the cloud defines and reads, so they are proposed to Boom as one decision that binds boomdrive-cloud and flume, `flume-hosts-socket-version-5-carries-the-hosts-set-and-tool-versions`. Decisions 3, 4 and 5 bind what the set writes and what flume reads, so they are proposed as one decision that binds boomdrive and flume, `flume-reads-the-sets-versions-from-its-managed-layers-set-table`. Each has this design as its origin.

## Risks / Trade-offs

- [boomdrive-cloud's main holds no version 5 when the apply stage begins] → The apply stage stops short with what it found, and its caller orders it after the cloud's change, as the decision orders them.
- [The cloud defines version 5 other than decision 1] → The tests of the crate hold the cloud's files to this change's spec, so a difference stops the apply stage short; the claim of decision 9 is the one shape that both build from.
- [The set does not write `[set]` yet] → flume host tells flume's version alone with `set` null, and the cloud shows flume's. The next reading after the set writes `[set]` sends the set's versions under a new id.
- [A `[set]` that does not read stops each reading of the configuration, as any managed key that does not read does] → The flake's module types each version at evaluation, and status names the key.
- [An earlier flume host reads a configuration that gives `[set]`] → It passes the table unread and sends no frame of version 5.
- [A tool that the host installs outside the set] → No version of it goes. The machine's page shows the set's tools and flume.

## Migration Plan

Nothing to migrate. Either the set or flume can go first: an earlier flume reads `[set]` as nothing, and a flume of this change with no `[set]` tells its own version alone. To roll back, an earlier flume host sends no frame of version 5.
