# Proposal

## Why

Two versions of one tool can arrive close together. The older one's work then ends with nothing left to do, since the newer one landed first. flume keeps its branch all the same, because the branch holds a commit that the base lacks. With a bump at each version, such branches pile up, though each one adds up to no change. `a-branch-goes-only-when-its-base-holds-each-change-of-it` now says that such a branch goes with its place.

## What Changes

- **The branch goes with the place that ended with nothing left to do**, whatever commits it holds, where its head is still the commit that flume compared.
- **The end's words name the branch's last commit**, in full, so a person can make the branch again while git holds that commit.
- **A branch that moved after the end is judged as any other**, by its commits. So a commit made after the end is never lost.
- **An end that an older flume recorded names no commit.** Its branch is judged as any other.
- Every other place keeps its branch as today: a dropped one, and one whose files differ from the base's, which does not end so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `tidying`: which branches go with their places, and the branch of a place that ended with nothing left to do.
- `settling`: the branch of a landing place that ends in place of its submission.
- `end-delivery`: the words of the end `over/nothing` name the branch's last commit.
- `seam-contracts`: the end's type holds the compared commit, and the place seam's remove-branch takes the commit that the work ended at.
- `place-profile`: the profile removes a branch at that commit without judging its commits.

## Impact

- `crates/flume-seams`: `held.rs` and `place.rs`.
- `crates/flume-core`: `submit.rs`, `tidy.rs` and `settle.rs`.
- `crates/flume`: the place profile, `profiles/place/git_worktree/mod.rs`, and `profiles.rs`.
- `crates/flume-fakes` and `crates/flume-conformance`: the fake place and the scenarios.
- The README and eight pages of the site.
- `flume status --json` gives the commit as `head` on the end `over/nothing`.
- No event of flume's store changes, `v1.PlaceEnded` among them. The commit stays in the host's held state and in the end's words.
