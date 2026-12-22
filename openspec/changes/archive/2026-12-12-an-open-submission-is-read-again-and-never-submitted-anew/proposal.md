# Proposal

## Why

On a client's machine, flume held a chore's submission refused: "reading its answer from sluice host: ... os error 11". sluice had taken the submit, and its entry #64 landed on the bolt as 449918e. The place waited on its caller for about 12 hours. On deneb, a fix's status showed "submission: found ... landed" beside "waits on its caller to retry".

A refusal at submit is read against the base's records once, at the submit. sluice was still taking the submit, so its records held no entry yet, and the refusal became the verdict. A refused place is not pending: a watch's settle reads nothing of it, and flume host follows no repository for it. So the later landing was never read. `an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it@a66b0255766e` says that such a place reads the base's records at each settle.

## What Changes

- **A refused place stays pending.** A live place that waits on its caller after the merge queue refused its submission is pending, as a submission in flight is. Each watch's settle reads it, and flume host follows its repository.
- **A refused place reads the base's records at each settle.** Where the records hold the place's branch landed on its base, the place's work is over, landed. Where they hold an open entry of its branch, that entry becomes the place's submission, and the wait on the caller ends. Where they hold neither, the refusal stays the verdict, and the place waits on its caller as before.
- **A lost answer is such a refusal.** A submit whose answer flume could not read from the merge queue is already a refusal with the profile's words. The records decide it at the submit and at each settle after it. No profile changes.
- **The fake merge queue can lose a submit's answer.** A plan makes the submit as its inner plan makes it, and answers it refused, as an unread answer reads.
- **The site's merge-queue guide** says that a refusal is read against sluice's records until the caller acts.

## Capabilities

### New Capabilities

### Modified Capabilities

- `settling`: a place that waits on its caller after a refusal is pending, flume host follows its repository, and each settle reads the base's records for it.

## Impact

- `crates/flume-core/src/pending.rs`: `pending` and `moved_by_its_merge_queue` hold for a place that waits on its caller after a refusal.
- `crates/flume-core/src/submit.rs`: `submission` makes an open entry, read after a refusal, the place's submission, and ends the wait.
- `crates/flume-fakes/src/merge_queue.rs`: a plan whose submit answer is lost.
- `crates/flume-conformance/src/engine/`: scenarios for the landing, the open entry, the refusal that stands and the followed repository, each failing before this change.
- `site/src/content/docs/guides/merge-queue.md`: the refused outcome.
- No seam and no profile changes. sluice does not change.
- Each watch's settle makes one more read of the base's records for each refused place, as it makes for each place whose submission is in flight.
