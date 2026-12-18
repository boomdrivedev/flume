# Proposal

## Why

Another tool of the family needs the folder of the host's clone of a repository, and the age of that clone. headwater's change `headwater-reads-each-follow-its-source-names` reads each repository it follows from that clone. flume owns the rule of where the clone is: the Host seam's `clone_of` gives the folder `<clones>/<owner>/<name>` under the root that `[host] clones` names (`flume-host-finds-an-offers-repository-under-the-clone-root-its-configuration-names`). Today only flume host's decision of an offer reads it, and no command gives it. A second tool would have to copy the rule, and two copies of one rule drift (`a-rule-two-tools-apply-has-one-owner`). So flume gives the clone through a command, and the other tool calls it.

## What Changes

- **`flume clone <owner/name>`.** A new command. It asks the core for the host's clone of the repository at that address. With `--json` it answers in the JSON form `clone`: the address, the clone's `folder` as `clone_of` gives it, `fetched`, and `copies`.
- **When the clone was last fetched.** `fetched` is the time that the newest answered fetch of the clone began, from the copies that the host's fetcher keeps. `copies` gives each remote's copy as status gives it, with its age, or why the fetcher could not read them. The time and the copies come from `fetcher.copies`, so each fetcher profile gives them in the same form.
- **No clone.** For a repository that the host keeps no clone of, the folder, `fetched` and `copies` are none, and the command exits 0. An address that is not one owner and one name is a repository that the host keeps no clone of, as `clone_of` gives it.
- **No fetch.** The command reads the clone and the fetcher's record only. It calls no remote, asks the fetcher for no head and no record, and starts no git process (`sluice-host-alone-fetches-and-only-when-an-act-asks`, `a-host-fetches-only-for-an-act-even-under-load`).
- **One owner of the path.** The command reads the folder through `clone_of` alone. Neither flume nor the other tool keeps a second copy of the rule. The rule that a tool finds the host's clone through `flume clone` is proposed to Boom, since it guides the work of other tools.
- The person's form prints the address and the folder, or that the host keeps no clone, and then each copy's line as status prints it. The commands page of the site documents the command.

## Capabilities

### New Capabilities

- `host-clones`: the host's one clone of a repository as flume's core reads it for a caller. The folder that the Host seam gives, the copies that the host's fetcher keeps, and when the clone was last fetched, read with no call to a remote.

### Modified Capabilities

- `command-line`: the binary gains `flume clone <owner/name>`, its JSON form `clone`, its person's form and its help.

## Impact

- `crates/flume-core/src/answer.rs`: a new answer `clone`, `CloneStatus`.
- `crates/flume-core/src/clones.rs` (new) and `lib.rs`: the core's read of a repository's clone, `Engine::clone_of`, over `Host::clone_of` and `Fetcher::copies`.
- `crates/flume/src/commands/mod.rs`: the subcommand `clone`, with its help. `crates/flume/src/commands/print.rs`: the person's form.
- `crates/flume-conformance/src/engine/` (a new `clones.rs`, listed in `mod.rs`): the engine scenarios of `host-clones`.
- `crates/flume/tests/commands.rs`: the command through the built binary. `crates/flume/tests/command_line.rs`: the help. `crates/flume/tests/profiles/calls/main.rs`: the read of the clone counted over real git.
- `site/src/content/docs/reference/commands.md`: the command's row and its section.
- No seam change, no change to the socket's schemas, no change to the store's events, and no change to the host's configuration.
