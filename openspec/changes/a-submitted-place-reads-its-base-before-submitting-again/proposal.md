# Proposal

## Why

On deneb, 2026-12-10, flume submitted the place `fix--main--the-rename-test-reads-the-menu-it-waits-for` of boomdrive-cloud again after its submission had landed. The runner carried crew's land to flume host as a retry naming the submission, and flume submitted at 19:39:41Z. sluice opened pull request #212, and its intake took it in as #215 at 19:40:00Z. #215 landed on main as 8245c3b8 after 116 seconds of test. flume host restarted from 0.51.0 to 0.51.1 near 19:44Z. At 19:47:25Z a retry naming the submission reached it again, and flume submitted the place anew. The forge refused the pull request, since the branch held nothing left to merge: "sluice submit: POST /repos/boomdrivedev/boomdrive-cloud/pulls: 422 Validation Failed".

That submit read the branch's newest entry, #215, as the one the place never reads as its own (`before`). So no settle after it read #215, and the place waited on its caller with the refusal: "submission: read none, submits 2". This breaks `an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it`. A retry naming the submission submits with no read of the base's records. A refusal is held as the outcome, whatever those records hold.

The sluice profile already reads #215 as the place's entry: it asks sluice host for the status of the place's base and matches an entry by `from.worktree` or `from.head`. Neither the merge queue seam nor sluice changes.

## What Changes

- **A submit reads the base's records first.** Before any submit, the place's due one or a caller's retry, flume reads the newest entry of the branch on its base, the place's own as a settle reads it. Where that entry landed on the base, the place's work is over, landed, and nothing is submitted.
- **A refusal is read against the records.** Where the merge queue refuses the submit, flume reads the base's records again, the place's own as before the submit. A landing there ends the work, in the write that counts the submit. An open entry there stays the place's submission, undecided, and each settle reads it again. Otherwise the refusal is the verdict, as before.
- **A request opened again keeps its open entry.** Where the merge queue answers the submit with the request that the place's open entry was taken in from, that entry stays the place's submission.

## Capabilities

### New Capabilities

### Modified Capabilities

- `settling`: a submit reads the base's records first, and a refusal at submit is read against them.

## Impact

- `crates/flume-core/src/submit.rs`: `submit_here` reads the base's records before its claim, and reads a refusal through `refused_at_submit`.
- `crates/flume-conformance/src/engine/running_through.rs`: two scenarios, each failing before this change.
- No seam, no profile and no sluice change.
- A place whose state an earlier flume wrote in this way still holds its landed entry as `before`, and still reads it as none.
