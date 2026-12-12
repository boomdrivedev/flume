# Design

## Context

See proposal.md, Why.

A refusal at submit goes through `refused_at_submit` in `crates/flume-core/src/submit.rs`. It reads the base's records once. A landed entry of the branch ends the work. An open entry stays the place's submission. Otherwise `refuse` writes the refusal as the verdict and the merge queue's words as the place's `waiting`, and the place waits on its caller.

After that, two things keep the place from being read:

- `pending` in `crates/flume-core/src/pending.rs` holds a place's submission in flight only while `submission_open` holds, a submit counted with no verdict. A refused place has a verdict. So a watch's settle, and the settle an acting command runs first, read nothing of it. Only a full settle, `flume settle` naming no place, reads it.
- `moved_by_its_merge_queue` holds on the same test. So flume host follows no repository for a refused place, and nothing it hears settles the place.

A full settle steps the place through `Engine::submission`. That step reads the branch's newest entry on the base through the merge-queue seam. A landed entry already ends the work there. An open entry of a refused place is neither the place's own (`is_ours` reads its `id` and `request`, which the refusal left empty) nor taken in from its request, so the settle only steps the base.

The sluice profile answers a submit whose answer it could not read as `Submitted::Refused`, its words "sluice submit: reading its answer from sluice host: ...". sluice host may still be taking that submit, so the records may hold its entry only later.

The claims this design rests on:

- `an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it@a66b0255766e`: a place that waits on its caller after a refusal reads the base's records at each settle. A landing ends the work, and an open entry becomes the place's submission. A lost answer is such a refusal.
- `a-settle-reads-only-the-places-where-something-is-pending@d78c0665c40e`: something is pending while "its submission is in flight". A refusal that the records may still decide leaves the submission in flight. So the place does not wait only on its caller's word, and reading it departs from nothing in that claim.
- `flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription@9ddf12b60005`: the resident follows the repositories that its merge queue can move.
- `a-landed-submission-makes-the-work-over-and-flume-tidies-the-place-itself@21532e35cd63` and `a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done@ca4c0f61dab0`: a landing read after a refusal is the place's own branch landed.
- `a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands@c9dfd9022873`: a held entry read after a refusal has the place wait on its caller with the forge's words.
- `flume-confirms-an-outcome-only-once-it-acted-on-it@ce65a6e8bbf7` and `every-act-of-flume-is-safe-to-repeat@ce357261788a`: an entry made the place's submission is decided once, by the inbox or the record, whichever gives it first.
- `the-merge-queue-seam-submits-and-reads-and-holds-no-wait@cf3e1932944c`: the read is the seam's `read_submission`, which the sluice profile answers from sluice host's status of the base. That status is kept while the base's version stands, and the read fetches nothing (`sluice-host-alone-fetches-and-only-when-an-act-asks@34b95f7bcec1`, `one-forge-read-per-repository-per-interval@738e331214af`).
- `code-outside-a-profile-names-no-tool`: the fake's lost answer names no tool.

## Goals / Non-Goals

**Goals:**

- A refused place that waits on its caller is read at each settle, a watch's among them, until the records decide it or its caller acts.

**Non-Goals:**

- The sluice profile's read of a submit's answer, and how long it waits for one, do not change. A lost answer stays a refusal, and the records decide it.
- A failed, conflicting or withdrawn entry read after a refusal does not change the verdict. The claim names a landed and an open entry alone, and its caller's retry submits anew (`an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it`: "a submit after the place's entry failed, conflicted, was withdrawn or was held" does not break it).
- A refused place drives no round of its base. sluice moves its queues by itself (`flume-hands-no-work-to-a-merge-queue-too-old-to-merge-it-by-itself`), and a request flume does not know cannot be named.

## Decisions

### 1. What "waits on its caller after a refusal" reads

One test, beside `submission_open` in `crates/flume-core/src/base.rs`, reads the place's held state alone. It holds where the place is live, its submission's verdict is `Refused`, its submission's `waiting` stands, nothing is due and no start is live.

A caller's retry of a stage clears `waiting` and leaves the verdict. The test then fails, so an entry that is open while the stages run again is never made the place's submission. Otherwise the open entry would hold back the submit of the new work (the claim: "a submit of new work after a caller's retry of a stage, while the earlier entry is open" does not break it). A retry that names the submission reads the records first, as it does now.

The path not taken: read every place with a `Refused` verdict. That would also read a place whose stages run again after its caller's retry.

### 2. The refused place is pending, and followed

`pending` gives `Pending::Submission` where `submission_open` or the test of 1 holds. `moved_by_its_merge_queue` holds on the same two tests. One helper, a submission in flight, can hold both, so the two never differ.

The path not taken: a new reason in `Pending`. The reason is the one that the claim names, a submission in flight, and the step that acts on it is the same `Engine::submission`.

### 3. A settle reads the records for the refused place

`Engine::submission` already reads the branch's newest entry on the base for every live place of a landing kind. It does not collect the inbox of a refused place, because `submission_open` fails. That stays: an outcome that the inbox holds is of a submission whose verdict flume holds, or of none of the place's. `collect_before` collects it as the place is submitted anew (`settling`: "No inbox for a place with no submission open").

- A landed entry on the base ends the work through `Engine::over`, as now.
- An entry that is waiting, under test or held, while the test of 1 holds, is made the place's submission. One write, by compare-and-set and only while the test of 1 still holds, sets the submission's `id` to the entry's and its `request` to the entry's request. It clears the verdict and `waiting`. It keeps `submits` and `before`. The step answers that it changed something, so the settle reads the place again. A held entry is then the place's own, and its next read has the place wait on its caller with the forge's words (`a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands`). An entry that is waiting or under test is then open, and each settle collects its inbox and reads its record.
- Any other read leaves the refusal as the verdict. A read that could not be made decides nothing, as now.

`own_read` passes over the entry that the place holds as `before`, so an entry from before the refused submit is never made the place's submission.

The path not taken: read the records again inside the submit, for some seconds after a lost answer. That waits on the merge queue inside a submit (`the-merge-queue-seam-submits-and-reads-and-holds-no-wait`), and a landing after those seconds still goes unread.

### 4. The fake merge queue loses an answer

`crates/flume-fakes/src/merge_queue.rs` gets a plan whose submit is made as its inner plan makes it, its request opened or its entry recorded, and answered `Submitted::Refused` with words that say the answer could not be read. The words name no tool. This is a scripted answer of the fake, as `seam-fakes` requires of each fake, and it needs no seam scenario of its own (`a-fake-is-proved-by-its-seams-suite-alone`: the seam's suite proves the fake's answers, and a refusal is one of them already).

### 5. The scenarios

The engine scenarios run over the fakes with a watch kept, as `a_landing_read_before_a_submit_anew` in `crates/flume-conformance/src/engine/running_through.rs` does. Each runs the watch's settle, `settle_pending`, so that it fails while the refused place is not pending. The follow scenario goes beside `followed_while_in_flight` in `crates/flume-conformance/src/engine/settling.rs`.

## Risks / Trade-offs

- [A refused place stays pending until its caller acts, and each watch's settle reads its base's records.] → The sluice profile answers the read from the status it keeps while the base's version stands, and it fetches nothing. A watch already makes the same read for each submission in flight.
- [A merge queue that refuses a submit for a reason of its own, while an earlier entry of the branch stands open, has that entry made the place's submission.] → `before` holds the entry from before the submit, so only an entry the refused submit could have made is read. That is the claim's rule.
- [A place that an earlier flume wrote refused, while its entry has since landed, is read at the first watch after this release.] → That ends its work, landed, which the claim requires.
