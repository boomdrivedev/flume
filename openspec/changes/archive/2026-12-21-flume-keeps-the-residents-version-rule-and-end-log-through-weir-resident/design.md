# Design

## Context

See proposal.md, Why.

`flume host` (`crates/flume/src/resident.rs`, `host`) takes its lock,
`host.lock` in flume's state folder, builds weir-resident's runtime, owns
weir-resident's children, serves until a SIGTERM or a SIGINT, says
`flume host: stopped` and removes its socket. It returns its words on any
failure, and `flume host` prints them as `refused: <words>` on standard
output. The service manager runs it. Boomdrive's and flume's own modules
run the installed package's `flume host`, and launchd writes its standard
output and error to `~/Library/Logs/flume-host.log`. No command of flume's
starts flume host. A command that finds none refuses before it acts
(`flumes-one-process-is-its-resident-and-no-other-command-waits-on-the-merge-queue`,
`each-command-of-flume-asks-flume-host`,
`the-service-manager-starts-each-resident`).

flume reads a version in two places today, each as three release numbers
alone. `version::beside` reads `flume.version`, and the boom profile's
`boom.version`, beside an executable. `release::of` reads every version
that flume compares: `flume mcp`'s own and flume host's
(`an-older-flume-mcp-server-refuses-each-call`), sluice host's against
the merge-queue profile's least version
(`flume-hands-no-work-to-a-merge-queue-too-old-to-merge-it-by-itself`)
and the fetcher's, and boom's against the boom profile's. Each one counts
a prerelease as no version.

weir-resident holds both rules
(`one-weir-crate-holds-the-residents-skeleton-and-its-child-ownership`).
`weir_resident::version::Version` is a SemVer version with no build
metadata, ordered by SemVer precedence, a prerelease below its release,
and `None` is older than every version. Its property tests hold that
order
(`a-tool-reads-its-version-from-the-package-that-installed-it`,
`a-rule-over-every-input-is-one-property-test`).
`weir_resident::run::Run` is a resident's run. `Run::start` refuses an
older tool against the record `resident/newest`, writes the line for a
last run that left its mark `resident/run`, raises the record and writes
the mark. `Run::end` writes `<UTC> <name>: ends: <why>` and removes the
mark (`an-older-client-never-ends-a-newer-resident`,
`a-resident-writes-why-it-ends`). Both are the same at weir v0.1.0,
`4c0aac17`, which flume takes now, and at v0.2.2, `d9d6029e`, which the
brief names.

## Goals / Non-Goals

**Goals:**

- flume host's start and end go through weir-resident's `Run`, so flume
  keeps the record, the refusal and the end line as every resident of the
  family does.
- flume reads and compares every version, its own and every tool's,
  through weir-resident's `Version` alone.
- The flake makes and builds the package at a prerelease.

**Non-Goals:**

- A take-over or an end ask on flume host's socket. No client of flume
  asks flume host to end or to start again in place. See Decision 4.
- The same `withVersion` fix in sluice's, boom's and timber's flakes.
  Each of them refuses a prerelease the same way, and each is its own
  repository's change.

## Decisions

### 1. weir's crates at v0.2.2

Every weir crate moves to `d9d6029e`, weir's version v0.2.2, together, as
`Cargo.toml` says they move. `Cargo.lock` takes the revision, and
`nix/packages/git-crates.nix` takes it with the hash of fetchgit's tree
there, which the comment of that file says how to take. `Cargo.toml`'s
comment names v0.2.2 and what flume takes from it. The new part is
weir-resident's version and run, beside the store, the runtime, the tasks
and the kit.

- Not taken: staying at v0.1.0. Its version and run are the same, but the
  brief names `d9d6029e` or later.
- Not taken: v0.3.0, `159023fb`. It adds the ledger head's change, which
  flume does not use, and is a bigger move than the brief asks for.

### 2. flume host's run is weir-resident's `Run`

In `resident::host`, once `lock` holds the lock and before anything
else, flume host starts its run:

`Run::start(&state, "flume host", version::word(), Clock::system(), Box::new(std::io::stderr()))`

Its log is flume host's standard error, where its other lines go. The
service manager's log takes it. In order:

- **A refused start**, `StartError::Refused`: weir has written the line
  `starts no resident: …` to the log, naming the newer version and the
  record's file. flume host binds no socket and exits 1. Its outcome
  carries no text, so the log says why once. A `StartError::Io` or
  `StartError::Log` is refused in its words, as today.
- **A failure after the start**: the state folder's folders, the socket's
  path, the accounts, the runtime, the children or `serves`. Each ends the
  run with `Why::Error(words)`, and flume host is refused with the same
  words.
- **A signal**: `Why::Signal(15)` on a SIGTERM and `Why::Signal(2)` on a
  SIGINT. The `select!` names which one came. The `stopped` line goes,
  since the end line says it.

flume host stops its tasks and removes its socket before `Run::end`, so
the end line is the run's last. Where `Run::end` fails, flume host is
refused in its words. Its mark stays, and the next start says the run
ended with no line.

`serves` takes no `Run`. The in-process tests serve through it in their
kit, so no record and no mark is written in a test's state folder unless
the binary runs.

- Not taken: the run in `serves`. Every in-process test would then need a
  version, or would write records for a run that is no resident.
- Not taken: flume's own record and line. weir-resident holds them for
  every resident, so a second copy is what
  `a-rule-two-tools-apply-has-one-owner` forbids.

### 3. One reading of a version, weir-resident's

`version::beside` reads the one line of `<tool>.version`, a trailing
newline allowed, and gives the version as `Version` prints it, where
`Version::parse` takes the line. `version::own`, `word` and `hello` are
as they are.

`crates/flume/src/release.rs` goes, and so does its `mod` line in
`lib.rs`. Each comparison takes `Version`:

- `flume mcp`'s gate refuses where
  `Version::parse(own) < Version::parse(host)` in `Option`'s order, which
  is weir-resident's order. A host of no version is older than nothing,
  so it gates nothing, as today.
- The merge-queue profile's least version (0.114.0), the fetcher's
  (0.129.0) and the boom profile's (0.38.0) become `Version`s. A hello or
  a file that names a version before the least is refused as too old. One
  that names none is refused as naming none. The boom profile's
  `boom --version` line is `boom` and one word that `Version::parse`
  takes.

`0.0.0` becomes a version older than every other one. A least-version
check refuses it as too old, where it said "names no release" before. The
outcome is the same. A flume host that names `0.0.0` gates a server of no
version, and no installer writes `0.0.0`.

- Not taken: `release::of` taking a prerelease. That is a second
  implementation of weir's rule, which `a-rule-two-tools-apply-has-one-owner`
  forbids.
- Not taken: the profiles left on `release::of`. A beta of sluice installed
  at a prerelease past 0.114.0 would then be refused every submit, against
  `a-tool-reads-its-version-from-the-package-that-installed-it`, which
  binds the whole system.

### 4. No client ends flume host

flume host's socket takes no ask that ends it or has it start again in
place, so `Run::answer` goes uncalled. An older flume, a hook of an
older binary or an older `flume mcp`, can therefore never end a newer
flume host: it uses it as it is, and `flume mcp` refuses its calls
(`an-older-client-never-ends-a-newer-resident`,
`an-older-flume-mcp-server-refuses-each-call`). A newer flume host comes
after an install, when the service manager starts the installed package's
`flume host`, and its start raises the record.

This departs from one half of `an-older-client-never-ends-a-newer-resident`:
"a client of a newer version has an older resident start again in place
as the newer one, or end". A newer flume client uses an older flume host
as it is. The brief scopes this change to the other half and to the end
line. flume host is the service manager's to start
(`the-service-manager-starts-each-resident`), and a take-over ask that
starts flume host again in place is a change of its own.

### 5. withVersion takes SemVer, and the package builds at a prerelease

`withVersion` matches the version against SemVer's grammar with no build
metadata, by `builtins.match`:

`(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-(0|[1-9][0-9]*|[0-9]*[a-zA-Z-][0-9a-zA-Z-]*)(\.(0|[1-9][0-9]*|[0-9]*[a-zA-Z-][0-9a-zA-Z-]*))*)?`

This is the set of text that `semver` parses with no build metadata, so
the flake writes only what flume reads as a version. It throws naming any
other text. The build command writes the version as it does now. A
prerelease's characters, `[0-9A-Za-z.-]`, need no quoting in its
`printf`.

The package gains `passthru.tests.prerelease`: a `stdenvNoCC` derivation
whose build command reads `withVersion "0.45.3-pre.2"`. It fails unless
its `bin/flume.version` is the one line `0.45.3-pre.2` and its
`bin/flume` is the package's bytes (`cmp`), and it writes an empty `$out`.
`nix:build` runs `nix build --no-link .#default .#flume.tests.prerelease`.
Nix resolves the second under `packages.<system>`. `nix:test` holds the
prerelease, the refusals and the check's inputs by evaluation, for each
system.

- Not taken: a flake `checks` output. The flake's outputs are `packages`
  and the two module sets alone (`nix/tests/outputs.nix`, the flake spec),
  and `nix:build` would have to name the host's system.
- Not taken: an evaluated case alone. `nix:test` evaluates against no
  store and builds nothing, and the brief asks for a check that builds.

### 6. The checks

| What | Where | Run |
|---|---|---|
| `flume.version` read by weir's parse | `version::tests::a_version_is_read_beside_an_executable` | unit |
| A prerelease served by `flume mcp` | `a_flume_reads_its_version_beside_its_executable`, `crates/flume/tests/commands.rs` | end to end |
| The record, the refusal, an unread record | `an_older_flume_starts_no_flume_host`, `crates/flume/tests/commands.rs` | end to end, copies of the built binary beside `flume.version` files, each served through `common::flume_host::FlumeHost` or run to its exit |
| The end lines and the last run's line | `flume_host_writes_why_it_ends`, `crates/flume/tests/commands.rs` | end to end, the kit's SIGTERM, a SIGKILL of the group, a data folder that is a file |
| `flume mcp`'s gate | `an_older_server_refuses_each_call`, `a_server_of_no_version_refuses_each_call_while_the_host_names_a_release`, `a_server_not_older_goes_on_to_the_tool`, `crates/flume/src/commands/mcp.rs` | unit |
| The least versions | the sluice profile's, the fetcher's and the boom profile's unit tests named in their deltas | unit |
| `withVersion` and the build | `nix/tests/packages.nix`, `nix:build` | `nix:test`, `nix:build` |

The end-to-end tests run the binary in a scratch host's environment, as
`Host` in `commands.rs` gives it. Each serve goes through the kit, so a
flume host that does not refuse ends with the test
(`a-leaked-child-fails-its-test`). A run expected to refuse is awaited
within the kit's limit.

## Risks / Trade-offs

- [weir v0.2.2 changes an API that flume calls: `health::CloudSync` gains
  `caught_up` and `heads`, a struct literal of which is in
  `profiles/drive/livestore.rs`'s tests, and `DriveId` moves to
  weir-drive-id, re-exported] → The move's task builds every crate and
  names each such fix. `events:schema-generated` and
  `host-socket:schema-generated` hold the generated Rust to weir's
  generator at the new revision, and the task writes it again where it
  differs.
- [A host whose record names a newer version than its service manager's
  flume host, after a rollback, has flume host refuse each start, and the
  service manager starts it again on its throttle] → That is the rule:
  each refusal's line names the newer version and the record to remove to
  run the older one on purpose.
- [A build in a place, run by hand as `flume host` on the host's own state,
  now starts no resident where a versioned flume host has run] → That is
  the rule too (`a-tool-reads-its-version-from-the-package-that-installed-it`).
  The tests run in scratch state folders, where no record is.
- [flume host's lines are `flume host: <words>`, and weir's start and end
  lines lead with their time in UTC] → Kept. The end line is weir's, alike
  for every resident.
- [The start writes `resident/` in flume's state folder, which flume host
  watches] → One status read at the start. No code of flume's lists that
  folder.

## Migration Plan

The first start of a flume host of this change writes `resident/newest`
with its version. An older flume with no such code ignores the record. A
later flume of this code that is older than the record refuses, and the
person removes the record to run it. Nothing else moves.
