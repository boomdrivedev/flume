# Proposal

## Why

The bolt that carries `a-launch-never-fails-only-because-the-copy-names-no-default-branch` let an offer's decision record the default branch that the host's copy lacks: one `git fetch` of `origin`, made at a run of flume host's lead. main's `git-reads` says that a read made for an offer starts no git process (`flumes-reads-start-no-git-process`), and the merge of main into the bolt left the two specs at odds.

The design answered on 2026-12-13 that neither claim gives way, since they agree and the bolt departed from both: `flumes-reads-start-no-git-process@7eeb52773ee3` and `sluice-host-alone-fetches-and-only-when-an-act-asks@8b34f363a28c`, points 1, 9 and 10, accepted together in Boom entry 4592, make an offer's decision a read that starts no git process and calls no remote, whatever the copy names. Only a launch, a person's or the one from a won take, records the default branch that the copy lacks.

## What Changes

- **An offer's decision records nothing.** Where the offer names no base and the host's copy names no default branch, the decision decides at a branch the copy names, read with no git process, the clone's own `HEAD`'s first, and reads the binding there. It is never declined for that lack alone, since on a host with no act in that repository nothing would ever set the ref.
- **The take's launch records it.** The launch from a won take reads the default branch as every launch does, recording it where the copy lacks it. A lack that the launch finds there ends the place refused under its lease, as "A launch from a won take that flume refuses ends refused" says.
- **Git's history names a branch the copy holds.** The history gains `named_branch`: the branch the repository's own `HEAD` names where it, or origin's copy of it, holds a commit, else the first of origin's branches the copy holds, else the first of its own, read in flume's own process.
- **The kinds seam reads a binding at a named branch.** The kinds seam gains `read_binding_on`, the binding at a branch as the copy holds it, which weir's profile reads in flume's own process.
- **The record is a launch's alone.** The history's record of the default branch is made by a launch alone, never an offer's decision, and a repository with no `origin` makes no call and is answered as the default branch is, in the fake history as in git's.
- **The count drives the decisions.** The count of the calls to a remote over a copy with no default branch decides an offer naming no base in each round, and counts no record for them.

## Capabilities

### Modified Capabilities

- `launch-offers`: an offer's decision records no default branch, and decides at a branch the copy names.
- `launching`: the take of an offer naming no base records the default branch at its launch, never at its decision.
- `seam-contracts`: the record of the default branch is a launch's alone; git's history names a branch the copy holds; the kinds seam reads a binding at a named branch.

## Impact

- `crates/flume-seams/src/history.rs` and `kinds.rs`: `named_branch` and `read_binding_on`.
- `crates/flume/src/git.rs`, `crates/flume/src/host/history.rs` and `crates/flume/src/profiles/kinds/weir/mod.rs`: the reads over real git.
- `crates/flume-fakes/src/git.rs` and `kinds.rs`: the fakes' answers, and a record with no `origin` answered as git's history answers it.
- `crates/flume-core/src/offers.rs` and `launch.rs`: the decision's branch and binding, and the record at a launch alone.
- `crates/flume-conformance/src/engine/default_branch.rs`, `calls.rs` and `src/seams/history.rs`: the scenarios and the count.
- No JSON form, no store schema and no command changes.
