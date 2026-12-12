# Proposal

## Why

On 2026-12-12, on deneb, flume host sent GitHub a flood of git calls. It fetched one bolt's branch 31 times in about 10 seconds, one branch at a time, and it ran `git ls-remote --symref origin HEAD` of `madswan-dev/backoffice` again and again. Each read of status read each bolt's head through the sluice profile's `base_revision`, which fetches the branch (`crates/flume-core/src/status.rs`, `base.rs`, `crates/flume/src/profiles/merge_queue/sluice/mod.rs`). flume host reads status again after each settle, at each event in its state folder and at each commit that a store takes. The weir profile's `read_binding` fetched the default branch at each read, and `Git::default_branch` ran `git ls-remote` and a fetch at each read of a clone with no `origin/HEAD`. backoffice's clone holds no refs and no `origin/HEAD`, so each read ran the ls-remote again.

The person accepted `sluice-host-alone-fetches-and-only-when-an-act-asks`: sluice host alone fetches the host's clones, and only when an act needs the remote's state. Every other read uses the copy and shows its age (its point 9). `a-host-fetches-only-for-an-act-even-under-load` asks each tool's suite to count the calls to a remote under load, and each gate to run the count. This change is unit 6 of that design, `flume-reads-the-copy-and-gives-its-age-in-every-read`. Unit 7 moves the acts, a launch, a move of a checkout, a submit and a take, to sluice host's head ask. Until then, those acts read their base as they do today.

## What Changes

- **The default branch is read from the copy.** `Git::default_branch` reads `refs/remotes/origin/HEAD` and runs no `git ls-remote` and no fetch. Where the ref is unset, it gives none, with words saying that the copy names no default branch of `origin`. sluice host sets the ref at a fetch.
- **The binding is read from the copy.** The weir profile's `read_binding` reads `.config/flume.toml` at the default branch as the copy holds it, as `read_binding_held` does. A launch, a wake, a notes launch and status make no fetch to read it.
- **A base is read where it lives as the copy holds it.** The merge queue seam gains `base_held`: the base where the merge queue lands it, as the host's copy holds it, with no call to a remote. Status reads each bolt's head with it, and a settle reads the base of a conflict that its record does not name with it. `base_revision` stays the read of an act.
- **Status gives the age of the copy.** The merge queue seam gains `copies`: when the last answered fetch of each remote's copy of a repository began and ended, and the words of a refusal that stands, as the merge queue's resident keeps them. The sluice profile reads the `copies` list of sluice host's `sluice/overview@1`. Status gives them with their age beside each place's base and bolt head, each checkout and each repository's binding, as `copies`.
- **The count runs in the gate.** The conformance scenario `calls` counts the calls to a remote of 100 reads of status, settles and wakes with five live bolts over the fakes, on the fake host's clock. The test `calls` over real git gives each clone an origin that counts each `upload-pack`. Each count is 0. The tasks `conformance:calls` and `flume:calls` run them, tagged `check-static`, and `root:layers` takes a task named `calls` as a gate task.

## Capabilities

### New Capabilities

### Modified Capabilities

- `history-and-host`: the default branch read from `origin/HEAD` alone, with no call to a remote.
- `kinds-profile`: the binding read at the default branch as the copy holds it, with no fetch.
- `merge-queue-profile`: the base read where sluice lands it as the copy holds it, and the copies' age read from sluice host's overview.
- `seam-contracts`: the merge queue seam's `base_held` and `copies`.
- `place-status`: the age of the copy beside each base, each checkout and each binding, and no call to a remote from status.
- `base-places`: a bolt's head read as the copy holds it.
- `the-gate`: the count of the calls to a remote in every branch's gate.

## Impact

- `crates/flume/src/git.rs`: `default_branch`.
- `crates/flume/src/profiles/kinds/weir/mod.rs`: `read_binding`, and `default_revision` goes.
- `crates/flume-seams/src/merge_queue.rs`: `base_held`, `copies`, `CopiesRead` and `RemoteCopy`.
- `crates/flume/src/profiles/merge_queue/sluice/mod.rs` and `ask.rs`: `base_held`, `copies`, and the conflict's base read with `base_held`.
- `crates/flume-fakes/src/merge_queue.rs`: the fake's `base_held` and `copies`.
- `crates/flume-core/src/status.rs`, `base.rs`, `submit.rs`, `repository.rs`, `answer.rs`: the reads of the copy and `copies` in status.
- `crates/flume-conformance/src/engine/calls.rs`, `crates/flume-conformance/tests/calls.rs`, `crates/flume/tests/profiles/calls/main.rs`: the counts.
- `crates/flume-conformance/moon.yml`, `crates/flume/moon.yml`, `check-layers.sh`, `.config/sluice.toml`'s comment and `CLAUDE.md`'s table: the gate task `calls`.
- Status's JSON gains `copies` on a place, a checkout and a repository. No field goes, and no store schema changes.
