# Proposal

## Why

`flume-reads-the-copy-and-gives-its-age-in-every-read` and `change-7-keeps-its-released-prompts-and-change-8-asks-its-caller` landed on main on 2026-12-12. A review of what landed found six things left to do:

- The tools walkthrough `a_bare_change_runs_propose_apply_and_verify` expects `flume/change@8` at version 7, so it fails against the binary.
- The sluice profile reads a conflict's base with `base_held`, then reads it again with `base_at` where `base_held` gives none. Where `base_held` is refused, `base_at` reads the same ref or the same unreadable policy, so it cannot succeed. Where the policy lands no such base, sluice found no conflict on it to read. `base_at` duplicates `base_held` with an older reading of the policy.
- Status asks sluice host's overview twice for each repository: once for its submissions and once for its copies.
- The host's history drops git's words where a repository names no default branch, so a wake, a standing role's checkout and an offer say that git names none and not why.
- The count of `a-host-fetches-only-for-an-act-even-under-load` drives status, settles and wakes, and no decision of an offer. flume host decides each attached drive's open offers at each run of its lead, and each decision of an offer it cannot take yet resolves the launch, whose base it reads with `base_revision`: one fetch for each open offer at each run. Over the fakes, 100 rounds with one offer waiting for room make 100 calls to a remote where the claim asks for none.

## What Changes

- **The walkthrough expects change@8 at version 8.**
- **The conflict's base is read once.** The sluice profile reads a conflict's base with `base_held` alone, and `base_at` goes.
- **Status reads each repository's merge queue once.** The merge queue seam gains `read_repository`, a repository's submissions and copies in one read. The sluice profile answers it from one ask of sluice host's overview. Status reads each repository with it.
- **The default branch keeps its reason.** The history's `default_branch` gives git's words where the repository names none, and a wake, a standing role's checkout and an offer give them.
- **An offer's decision reads the copy.** The history gains `origin_branch_held`, the branch at `origin` as the host's copy holds it. An offer's decision reads its base with `base_held`, else `origin_branch_held`, else the host's branch, with no call to a remote. The launch from a take reads its base where the remote holds it, as every launch does.
- **The count drives every read.** The count over the fakes adds a status of a repository and a decision of an offer to each round. The count over real git adds the reads that an offer's decision makes.

## Capabilities

### New Capabilities

### Modified Capabilities

- `history-and-host`: the default branch's words where it names none, and the branch at origin as the copy holds it, which the count over real git reads.
- `seam-contracts`: the merge queue seam's `read_repository`, and the count over the fakes driving status of a repository and offers.
- `merge-queue-profile`: one ask of sluice host's overview for a repository's submissions and copies.
- `place-status`: each repository's merge queue read once for its submissions and its copies.
- `launch-offers`: an offer's decision reads its base as the host's copy holds it.

## Impact

- `crates/flume/tests/profiles/tools/walkthroughs.rs`: change@8's version.
- `crates/flume-seams/src/merge_queue.rs`: `read_repository` and `RepositoryRead`.
- `crates/flume-seams/src/history.rs`: `default_branch` gives its words, and `origin_branch_held`.
- `crates/flume/src/profiles/merge_queue/sluice/mod.rs`: `read_repository`, one overview, and the conflict's base read once.
- `crates/flume/src/host/history.rs`, `crates/flume-fakes/src/git.rs`: `default_branch` and `origin_branch_held`.
- `crates/flume-core/src/status.rs`: status reads each repository with `read_repository`.
- `crates/flume-core/src/launch.rs`, `offers.rs`: `Resolving`, and the decision's base read from the copy.
- `crates/flume-core/src/wake.rs`, `standing_role.rs`, `offers.rs`: the default branch's words.
- `crates/flume-conformance/src/engine/calls.rs`, `crates/flume/tests/profiles/calls/main.rs`: the counts.
- No event, no store schema and no field of status changes.
