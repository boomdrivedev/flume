# Design

## Context

See proposal.md for why. What the change builds on:

- **The path.** `crates/flume/src/host/clones.rs` holds the one rule of where the host's clone of a repository is: `location` gives the bare repository `<root>/<owner>/<name>/<name>.git` for an address, and `clone_of` gives its folder `<root>/<owner>/<name>` where a bare repository stands there. `RealHost::clone_of` implements the Host seam's `clone_of` over it, with the root that `[host] clones` of the managed layer names. Today flume host's decision of an offer is its only caller (`flume-host-finds-an-offers-repository-under-the-clone-root-its-configuration-names`).
- **The age.** The Fetcher seam's `copies` gives each remote's copy of a repository that the host's fetcher keeps: when its last answered fetch began and ended, and a refusal that stands, read with no call. The `sluice` profile reads them from sluice host's overview; the `git` profile from its own record in flume's state folder. Status already gives them through `Engine::fetcher_copies`, as `CopiesStatus` with each copy's age at the host's clock (`a-host-fetches-only-for-an-act-even-under-load`, `flume-reads-whether-a-host-runs-sluice-from-one-fact`).
- **The commands.** Every command but `flume host` reaches flume host on its socket before it builds the core, and answers the core's answer, printed for a person or as JSON (`each-command-of-flume-asks-flume-host`, `each-surface-answers-from-one-core-in-one-form-that-only-gains-fields`).

## Goals / Non-Goals

**Goals:**

- One command that gives another tool the folder of the host's clone of a repository and when it was last fetched, through the rule that flume already owns.
- No call to a remote, and no git process, for the read.

**Non-Goals:**

- No MCP tool and no ask on flume host's socket. The caller is a program that runs the command line.
- No fetch, no clone made and no folder made. A repository that the host keeps no clone of stays without one (`flume-hosts-clone-is-the-hosts-one-clone-of-a-repository`).
- No change to the Host seam, the Fetcher seam, their fakes, the host's configuration, the socket's schemas or the store's events.

## Decisions

### 1. The command asks the core, and the core reads the two seams

`flume clone <owner/name>` builds the core as every other command does, after it reaches flume host, and asks `Engine::clone_of(repository)`. A new module, `crates/flume-core/src/clones.rs`, holds it. It calls `self.host.clone_of(repository)`. Where that gives a folder, it reads `fetcher_copies(folder, now)` once, with the host's clock. The command computes nothing of its own.

Options considered:

1. The core reads the Host seam and the Fetcher seam (chosen). The path comes from the one `clone_of` that flume host's offers use, and the copies from the one `copies` that status uses, so the command, an offer and status read the same rule and the same record (`a-rule-two-tools-apply-has-one-owner`, `each-surface-answers-from-one-core-in-one-form-that-only-gains-fields`).
2. The binary reads `[host] clones` and calls `clones::clone_of` itself, with no core and no flume host. It would answer where flume host is down, but it would be a second path to the answer beside the core's, and a command that answers from no core (`each-command-of-flume-asks-flume-host`).
3. flume host answers a new `clone` ask on its socket. That changes the published socket schema, a change of weir's, for a read that needs no store (`reads-go-through-the-resident` asks this only of the tool's state, and the clone is the host's).

The core names no tool. The fetcher is the one that `[host] fetcher` binds, `sluice` or `git`, through the Fetcher seam (`code-outside-a-profile-names-no-tool`). On a host with sluice, the copies come from sluice host's overview, a read through sluice's resident, which starts no sluice command (`clients-never-fetch-or-start-a-tool`).

### 2. The answer `clone`

`Answer` gains a variant written as `clone` in JSON, holding `CloneStatus`:

| field | holds |
|---|---|
| `repository` | the address asked, as given |
| `folder` | the folder `Host::clone_of` gives, `null` where it gives none |
| `fetched` | the RFC 3339 `began` of the newest answered fetch among the copies, `null` where no copy has one or the copies could not be read |
| `copies` | the `CopiesStatus` that status gives, `{"read": [...]}` with each copy's age or `{"could_not_read": <words>}`, `null` where there is no folder |

Each field is always written, `null` included, so a program reads `.clone.folder` with no test for a missing key. The variant is not named `Clone` in Rust, beside the derived trait of the same name: it is `Answer::CloneRead(CloneStatus)` with `#[serde(rename = "clone")]`.

`fetched` is the newest `began`, compared as times read by `rfc3339_read`, not as text. `began` is the start of the last fetch that the remote answered, and the age of a copy counts from it (`sluice-host-alone-fetches-and-only-when-an-act-asks`, point 6). A clone with several remotes was last fetched when the newest of them began.

Options considered for the time: the newest `ended` (rejected: the age that sluice host and status give counts from `began`, and two times for one fact would differ); `origin`'s copy alone (rejected: the core then names a remote to prefer, where the newest answered fetch of any remote is the clone's last fetch).

### 3. No clone is an answer, exit 0

A repository with no folder answers `clone` with `folder`, `fetched` and `copies` all `null`, exit 0. A refusal, exit 1, is kept for a command that could not ask: no flume host, or a core that could not be built. The caller then tells "no clone here" from "could not ask" by the exit alone.

An address that is not one owner and one name gets no folder from `clone_of`, which `location` decides, and so answers as no clone. The core adds no check of the address of its own, so the rule of the address stays in `clones.rs` alone.

### 4. The read makes no call

The core asks the fetcher for `copies` alone: never `head`, never `record_default_branch`. `Host::clone_of` reads the file system. The git profile's `copies` opens the repository in flume's process to find its common folder, and reads its record (`flumes-reads-start-no-git-process`). The calls count of `flume:calls`, which the gate runs, gains the read over real git, so a later change that fetches here fails the gate (`a-host-fetches-only-for-an-act-even-under-load`).

### 5. The person's form and the help

`print::person` prints `<repository>: <folder>`, then `copies_lines(copies, "  ")`, the lines status prints for copies. Where there is no folder, it prints `<repository>: no clone on this host`. The help says what the command reads and that it fetches nothing. It names no tool, and no other tool as its caller (`flumes-pages-and-help-speak-to-any-hosts-operator`). No comment in the code names the calling tool either, since the no-tool check refuses its name (`a-code-comment-says-its-point-or-names-a-claim`).

### 6. The rule for the other tools goes to Boom

The command makes a rule that guides work outside flume: a tool that needs the host's clone of a repository asks `flume clone`, and keeps no rule of the clone's path. headwater's change is its first case, and the runner and crew read the same clones. So the change proposes it to Boom as an invariant for the whole system, its sources `flume-hosts-clone-is-the-hosts-one-clone-of-a-repository` and `a-rule-two-tools-apply-has-one-owner`, its provenance this change (`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`). It stays proposed until the person accepts it. What the command answers stays in this change's specs.

### 7. The checks

- `crates/flume-conformance/src/engine/clones.rs`, a new module listed in `engine/mod.rs`, holds the engine scenarios of `host-clones` over `World`: the fake host's `set_clone`, the fake fetcher's `set_copies` and its log, and the fake host's `advance`. Each scenario cites the statement's clauses 60 and 61: one core answers every surface, in one form.
- `crates/flume/tests/commands.rs` runs the built binary against a scratch host whose `config.toml` names the root of clones, and compares its answer with `core_over`'s over the same state, as `the_list_through_the_command_line_and_the_core` does.
- `crates/flume/tests/profiles/calls/main.rs` reads `flume::host::clones::clone_of` and `GitFetcher::copies` over its counted clones.
- `print.rs`'s own tests hold the person's form. `command_line.rs`'s help table holds the help.

## Risks / Trade-offs

- [A caller on a host whose flume host is down gets a refusal, not the folder] → The service manager keeps flume host running on every host with flume, and the refusal names the socket and the service manager. A path that answers with no flume host would be a second path to the answer (decision 1).
- [On a host with sluice, `fetched` is `null` while sluice host does not answer] → `copies` then holds `could_not_read` with sluice host's words, so the caller sees why. The folder is still given.
- [The sluice profile's `copies` is keyed by the folder flume names] → The command passes the folder that `clone_of` gives, the same folder that flume launches a place of the clone in and that status reads, so sluice host's overview names the same repository.
