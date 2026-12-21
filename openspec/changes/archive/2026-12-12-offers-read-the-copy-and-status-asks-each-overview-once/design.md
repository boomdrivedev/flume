# Design

## Context

`sluice-host-alone-fetches-and-only-when-an-act-asks` says that sluice host alone fetches a host's clones, only when an act needs the remote's state, and that every other read uses the copy and shows its age. `a-host-fetches-only-for-an-act-even-under-load` asks each tool's suite to count the calls to a remote under load, with "many reads of status, settles and wakes", and breaks on "a call to a remote that no act needs". `flume-reads-the-copy-and-gives-its-age-in-every-read` moved status, settles and wakes to the copy. This change finishes what its review found.

## Decisions

1. **One read of a repository's merge queue for status.** The merge queue seam gains `read_repository(repository, branches) -> RepositoryRead { submissions, copies }`. Its default reads `read_submissions`, where a branch is asked, and `copies`, so a profile with two separate sources needs nothing new. The sluice profile asks sluice host's overview once, and reads both the bases whose records it asks and the `copies` from that one answer. With no branch asked, it asks no base's records. Status groups each repository's places as it did, and asks `read_repository` once for each group with the branches of the places whose kind lands. The other path was to keep the overview in the sluice profile between the two asks. That keeps a read across asks with no version to say when it is stale, where the records kept by version already show how the profile keeps a read.
2. **A conflict's base is read once.** The sluice profile's outcome reads a conflict's base with `base_held` alone. A refused read and a base that the policy lands not are each one error with sluice's words, and `base_at` goes.
3. **The default branch keeps its reason.** `History::default_branch` gives `Result<String, String>`. The host's history gives git's words, as `Git::default_branch` writes them: the copy's `refs/remotes/origin/HEAD` names no branch it holds, and a fetch sets it; or the repository has no remote and its `HEAD` names a branch that holds no commit. A wake, a standing role's checkout and an offer with no base put the words after their own. The fake history says that no default branch was made.
4. **An offer's decision reads the copy.** flume host decides each open offer at each run of its lead, and a decision that cannot take the offer yet is made again at the next run. The decision is no act: it writes a take or a decline, and the launch from the take is the act that reads the remote's state. So `resolve_launch` takes `Resolving`: `Asked`, a launch its caller asks for; `Taken`, a launch from the host's won take; and `Offered`, an offer's decision. `Taken` and `Offered` name no recipient, as `offered` did. `Offered` reads the base with `base_held`, else, where the merge queue lands no such base, with the history's new `origin_branch_held`, `refs/remotes/origin/<base>` as the copy holds it, else at the host's branch. `Asked` and `Taken` read it as `base_now` does. This is the agent's choice, which the claims decide. The other paths: deciding an offer with no base read, which leaves the kind unresolved at a revision and lets the host take what it cannot run; or reading only the host's own branch where the merge queue lands no base, which resolves the kind at a revision that can lag origin's copy.
5. **The count drives every read.** Over the fakes, each round adds a status of the repository and a decision of the drive's offers, with one offer of a change into a stream bound at no agent, which the host declines for room once and decides again at each round. The scenario checks that each decision read the offer's base with `base_held`, so the count is of a read that happened. Over real git, each round adds the sluice profile's `base_held` of `main` and the history's `origin_branch_held` of `main` for each clone.

## The counts

- Over the fakes, before decision 4, the count with the offer is 100 calls where 0 was due, one `base_revision` for each decision. After it, 0.
- Over real git, 0 before and after: `origin_branch_held` and `base_held` read refs alone.

## Risks

- An offer's decision resolves the kind at the copy's base, which can lag origin's. A take whose launch then finds a kind it lacks ends refused under its lease, as a launch refused after its take does today (`launch-offers`, "A launch from a won take that flume refuses ends refused").
- `read_repository` adds a third read to the seam beside `read_submissions` and `copies`. A profile that overrides one of the two and not `read_repository` keeps the default, which reads both.
