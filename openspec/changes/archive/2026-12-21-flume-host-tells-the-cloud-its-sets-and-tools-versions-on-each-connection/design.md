# Design

## Context

See proposal.md, "Why". The design rests on these accepted claims:

- `each-machine-tells-the-cloud-its-sets-version-and-each-tools@66347c153638`: the set carries its own version and each tool's, read on the machine with no network; on each connection flume host tells the cloud the set's version and each tool's, by a message of a new version of its socket, which the cloud speaks before flume host sends it; a machine with no set tells flume's version; a machine whose tools sent no version shows none.
- `flume-hosts-socket-version-5-carries-the-hosts-set-and-tool-versions@3e487b59d4fb`: `v5.Versions`, its forms, flume always among the tools, sent where a `v4.Spoken` named 5, again at each change, and whole after a reconnect, every account alike.
- `flume-reads-the-sets-versions-from-its-managed-layers-set-table@d6f5444a45e9` and `the-set-gives-flume-its-versions-in-host-set@eec81eabbc85`: the managed layer's `[set]`, its forms, its refusal, the local layer that sets none of it, and `services.flume.settings.set`, which the set's modules write.
- `a-tool-builds-each-schema-only-from-its-pinned-set@1efdfff8b3be`, `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@59acd681838a`, `each-tool-offers-only-schema-versions-the-cloud-speaks@b31e31f4711e` and `a-released-schema-version-only-grows@7420e75352dd`: version 5 is the published copy's, which flume pins and builds from, and keeps no schema of its own.
- `a-tool-reads-its-version-from-the-package-that-installed-it@cce86692bd49`: flume's version is the one that `flume.version` gives beside its executable, read at run time, and a binary with no such file gives none.
- `the-host-object-keeps-each-hosts-last-versions@b4676698834c`: the cloud keeps the last versions applied, once by their id.
- `flume-hosts-socket-version-4-carries-each-accounts-waiting-stages-and-the-clouds-spoken-versions@0f1153b309b4`, `flume-host-holds-a-socket-for-each-attached-account-and-sends-each-change-of-its-capacity-once@f2b3518610fa`, `flume-host-keeps-its-socket-alive-with-websocket-pings@d9c550195b6e` and `each-host-has-one-host-object@147807a03493`: the socket, its frames, its ids, what goes first and what goes again.
- `the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it@0770e491d65b` and `flumes-telemetry-goes-only-where-the-hosts-managed-layer-says@bfbb6d5fcfe3`: a table of the managed layer's alone, refused where it does not read, and set by no local layer.
- `code-outside-a-profile-names-no-tool@689dfd51f07b` and `a-residents-core-stays-synchronous-behind-a-tokio-edge@914dd32ed8dd`: the core gives what it reads from the host's configuration through the `Host` seam, and `socket.rs`, which is no seam, holds the code that reaches the cloud.
- `no-open-source-tool-needs-the-cloud@5c59091d89e0`, `each-line-of-flume-host-about-the-cloud-starts-with-its-utc-time@54096774622d` and `flumes-pages-and-help-speak-to-any-hosts-operator@5a7858589d34` bind the socket's lines and the operator's pages.

What flume has today, on this change's base:

- `crates/flume-host-socket` gives `v1` to `v7` from the pinned copy of the published schemas, which `FLUME_PUBLISHED_SCHEMAS` names, and holds no schema of its own. Version 5 holds `v5.Versions` alone: `set`, a version or null, and `tools`, 1 to 64 tools each with `name` and `version`. Its doc says that flume host sends no message of version 5.
- `crates/flume/src/host/socket.rs`: `carry` builds a core at its start and at each move of `changed`, reads `Engine::capacity()` through `Tasks::core`, and gives each reading to `Capacities`, whose channel every account's socket follows. `v1.Capacity` keeps one id across every account until what version 1 carries changes. Each connection's `Reported` keeps the versions that each `v4.Spoken` named. `LastListed` keeps an account's last `v4.Capacity` and its id across its connections. The module's doc still names the superseded `flume-hosts-socket-schema-is-a-crate-of-its-own`.
- `crates/flume/src/version.rs`: `own()` gives the version that `flume.version` beside the executable names, three release numbers, or none.
- `crates/flume/src/host/config.rs` reads the managed and the local layer. A top-level table that it does not know passes unread, so an earlier flume reads a `[set]` as nothing. `[telemetry]` is a table of the managed layer's alone, and the `Host` seam gives it, `None` by default.
- `nix/modules/options.nix` declares each table flume reads, typed, with `telemetry` among them.

## Goals / Non-Goals

**Goals:**

- flume's part of `each-machine-tells-the-cloud-its-sets-version-and-each-tools`: the set's versions read from flume's own settings, and `v5.Versions` sent only to a cloud that speaks version 5, testable against a stand-in cloud and over the fakes.
- One owner for each version: the set gives its own and each tool's, the running flume gives flume's.

**Non-Goals:**

- Any change to the pinned copy, to `src/generated/` or to the pin. Version 5 is the cloud's, and it stands at the pin already.
- The cloud's side and the set's side: `the-host-object-keeps-each-hosts-last-versions` and `the-set-gives-flume-its-versions-in-host-set`.
- Any change to `flume status`'s form, or to flume's store. Status gives `[set]`'s keys as it gives every value with its layer.
- Proof at a running cloud. `flume:cloud` gains no step.

## Decisions

### 1. `v5.Versions` is the pinned copy's

flume host forms `v5.Versions` through the type that `flume_host_socket::v5` gives from the pinned copy, as it forms every frame it sends, and the socket's tests hold each frame it sends to `flume_host_socket::check`. flume writes no schema file and no Rust of version 5. A new test of the crate, `version_fives_versions_and_tools_take_their_forms`, holds the pinned copy to the forms that `[set]` reads (decision 4), so that a pin whose version 5 took another form fails the crate's tests before flume host sends what the cloud refuses.

This departs from point 9 of `flume-hosts-socket-version-5-carries-the-hosts-set-and-tool-versions@3e487b59d4fb`, which puts version 5's files in `crates/flume-host-socket/schema/v5/`: the later invariant `a-tool-builds-each-schema-only-from-its-pinned-set` refuses a schema folder of flume's own. Decision 7 proposes the claim's new version.

- Not taken: a copy of the cloud's `v5/` in the crate. The gate fails it (`the_crate_holds_no_schema_of_its_own`).

### 2. flume host reads the set's versions from its managed layer's `[set]`

The set says its version and each tool's through flume's own settings: the managed layer's `[set]`, with `version` and `[set.tools]`, each tool by its name with its version, written through `services.flume.settings.set` (`flume-reads-the-sets-versions-from-its-managed-layers-set-table`, `the-set-gives-flume-its-versions-in-host-set`). flume host reads it with no network at each reading, as it reads every key of the file. flume names no tool of the set in its code: the names are values of the configuration.

The `Host` seam gives the set as the configuration stands, `None` by default, beside `telemetry`; the host profile gives its configuration's `[set]`, and the fake host gives what a test sets. `Engine` gives it to the socket, read in the same core call as the capacity, so the versions and the capacity are of one reading.

### 3. flume's own version is the one it reads beside its executable

`v5.Versions` names `flume` at the version that `version::own()` gives, the one that flume's hello gives too (`a-tool-reads-its-version-from-the-package-that-installed-it`). flume host's start gives it to `carry`, so the socket reads no file of its own and a test gives the version it holds to. A `flume` that `[set.tools]` names is passed over in every case: a host can install its own flume beside the set's (`services.flume.package`), and the running flume alone knows which it is.

Where flume reads no version, as a build in a place's worktree, `v5.Versions` names each other tool of `[set.tools]` and no `flume`. Where that leaves no tool, flume host sends no `v5.Versions`, since version 5 requires one, and the cloud shows no version for the host (`each-machine-tells-the-cloud-its-sets-version-and-each-tools`, point 5).

This departs from point 5 of `flume-hosts-socket-version-5-carries-the-hosts-set-and-tool-versions@3e487b59d4fb` and point 4 of `flume-reads-the-sets-versions-from-its-managed-layers-set-table@d6f5444a45e9`, which give flume's version as its build's: they rest on `a-build-takes-its-version-from-its-tree`, which `a-tool-reads-its-version-from-the-package-that-installed-it` superseded, and a build carries no version now. Decision 7 proposes each claim's new version.

- Not taken: the `flume` that `[set.tools]` names, where flume reads none. The set's flume has its `flume.version`, so a flume with none is not the set's.
- Not taken: flume's revision in place of its version. A revision is no version, and the cloud orders versions.
- Not taken: no `v5.Versions` at all where flume reads no version. The set's version and its other tools are still the host's, and the cloud would show none.

### 4. `[set]` is the managed layer's alone, and its forms are version 5's

`[set]` is read as `[telemetry]` is: the managed layer's alone, outside C.7's list, so a local layer that sets any key of it is not taken. `[set]` requires `version`. Each version and each tool's name takes version 5's form, and `[set.tools]` names at most 63 tools other than `flume`. A `[set]` that breaks any of these is refused naming its key, as any key of the managed layer that does not read is. So every configuration that flume takes gives a `v5.Versions` that version 5's schema takes: a fault is found where status names it, and never as the cloud's `1008`, which stops the account's socket.

- Not taken: the local layer sets `[set]`. The set is what the configurer installed, and a person's local word cannot change what is installed.

### 5. `v5.Versions` goes at the cloud's `v4.Spoken` naming 5, and again at each change

The versions are the host's, so they go to every account alike, as `v1.Capacity` does. `carry` forms `v5.Versions` at each reading. Where it differs from the one before, it goes into a channel of its own under a new id, a random UUID of version 4; where it is the same, it keeps its id and nothing moves; where no tool is left to name (decision 3), the channel holds none. Each connection follows the channel:

- At the first `v4.Spoken` on the connection that names 5, the connection sends the channel's `v5.Versions`, after the account's `v4.Capacity` where that `v4.Spoken` also names 4.
- From then on it sends `v5.Versions` at each move of the channel to one under an id it has not sent on the connection.
- A connection where no `v4.Spoken` named 5 sends no frame of version 5.

The channel's id is the host's across reconnects, so a connection opened again sends the versions under the id they were last sent with where they did not change, and under a new id where they did. The cloud applies a `v5.Versions` once by its id (`the-host-object-keeps-each-hosts-last-versions`).

The person's decision says that a machine whose tools change connects again. flume host is started again only where its own package changes, so a set's switch that moves only another tool rewrites the configuration and starts nothing. flume host sends the versions again at its next reading instead, which gives the decision's outcome, the cloud holds the versions that the machine runs now, with no reconnect (`flume-hosts-socket-version-5-carries-the-hosts-set-and-tool-versions`, point 8).

- Not taken: each socket closed and opened again at a change of the versions. The cloud would show the host gone for a moment, and the backoff and the socket's lines would act for no failure.
- Not taken: `v5.Versions` on every connection, with no `v4.Spoken` read. A host can reach a cloud that does not speak version 5, which closes the socket with `1008` and stops it until its `host.toml` is written again.

### 6. The flake declares `set`, and the pages say it

`services.flume.settings` declares `set` with `version` and `tools`, each version typed at evaluation to version 5's form, so the set's module fails at evaluation, naming its option, before flume would refuse the file. The names of `tools` pass untyped to flume, which refuses a name that does not read.

`site/src/content/docs/reference/configuration.md` gives `[set]`: what it holds, who writes it, that flume's own version is the one its package names, its forms, and that the local layer sets none of it. `site/src/content/docs/reference/commands.md` gives, in `flume host`'s section, `v5.Versions` among the frames flume host sends and when. Each names no cloud's product and no hosting (`flumes-pages-and-help-speak-to-any-hosts-operator`).

### 7. The claims of decisions 1 and 3 get new versions

`flume-hosts-socket-version-5-carries-the-hosts-set-and-tool-versions` is proposed again with point 5 giving flume's version as the one its package names, none named where it reads none and no message where no tool is left, and point 9 giving version 5 as the pinned copy's. `flume-reads-the-sets-versions-from-its-managed-layers-set-table` is proposed again with point 4 giving flume's own version as the one its package names. Each new version has this design as its origin, and stays proposed until the person accepts it.

## Risks / Trade-offs

- [The cloud does not name 5 in `v4.Spoken` yet] → flume host sends nothing new, as before, and sends the versions at the first `v4.Spoken` that names 5.
- [The set does not write `[set]` yet] → flume host tells flume's version alone with `set` null. The next reading after the set writes `[set]` sends the set's versions under a new id.
- [A flume with no `flume.version` and no `[set]`] → No `v5.Versions` goes, and the cloud keeps the versions it last applied for the host, or shows none.
- [A `[set]` that does not read stops each reading of the configuration, as any managed key that does not read does] → The flake's module types each version at evaluation, and status names the key.
- [An earlier flume host reads a configuration that gives `[set]`] → It passes the table unread and sends no frame of version 5.
- [A tool that the host installs outside the set] → No version of it goes. The machine's page shows the set's tools and flume.

## Migration Plan

Nothing to migrate. Either the set or flume can go first: an earlier flume reads `[set]` as nothing, and a flume of this change with no `[set]` tells its own version alone. To roll back, an earlier flume host sends no frame of version 5.
