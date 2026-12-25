# Proposal

## Why

Two bolts on deneb read "submitted" for two days while the merge queue held nothing of them: both had failed, a later submit had set the failures aside, and nobody was told. A withdrawal and a landing were lost the same way, and `flume retry --submission` exited 0 where nothing was submitted (`trackers/flume-fixes/rca-a-submit-with-no-answer-is-counted-as-made.md`). A hold on a stage outlived the retry that ran it, so the stage's next entry waited with no end (`trackers/flume-fixes/rca-a-hold-outlives-a-retry-that-names-the-run.md`). A retry by a held stage's path dropped the words given with it, and its agents worked without them (`trackers/flume-fixes/rca-a-retry-of-a-held-stage-drops-its-words.md`). A retry of a start that never began dropped the merge queue's words of the conflict that the stage was sent back for (`trackers/flume-fixes/rca-a-retry-of-a-start-that-never-began-drops-the-merge-queues-words.md`). And a fix of main was tested behind bolts, since flume sends no priority.

The person has accepted the rules that these break:

- `flume-confirms-an-outcome-only-once-it-acted-on-it@b5037f47fcd4`
- `a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes@b5d15b53f7e0`
- `a-stage-or-submission-on-hold-runs-only-on-a-retry-that-names-it@503cd8d1e166`
- `a-submission-carries-its-places-priority@c3c044359925`
- `a-retry-runs-the-stage-it-names-afresh-with-its-words@0ecfff697343`
- `a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound@90dd5b19feda`

## What Changes

- **Each end of a submission reaches the place's recipients.** An earlier submission's landing, failure, conflict or withdrawal is told once, as an earlier submission's, whichever read finds it, and moves the place no more. flume confirms it to the merge queue only after that. A withdrawal that flume's own submit makes is told to nobody.
- **A retry of a submission answers as it went.** One that the merge queue refused, or that flume could not make, is refused with the words, and the command exits as a refusal. One whose answer has not come says that it is not known yet.
- **"Submitted" means that the merge queue has it.** A place says so only while its submit is unanswered, or while the merge queue holds a live entry or an open request of it. Otherwise it waits on its caller, says for what, and is stalled after five minutes. A live entry that appears later ends the wait.
- **A retry ends each hold that kept what it runs.** A retry of a run ends the hold on the run's name and the hold on its stage's path. The entry's other held runs stay held. A place that waits on a hold reads `held` in status and in the list.
- **Each run that a retry starts gets the retry's words**, whether the retry named the run or its stage's path. A retry whose words can reach no agent is refused and says why.
- **Work that was sent back keeps the words it was sent back with.** Each fresh agent of it gets them first, then the question that the last agent stopped with, then the retry's words. An agent that is still open gets only what is new.
- **Each submission carries its place's priority.** A submit and a take send the place's number as it is. A submit asked again at a live entry's own head names the priority that the entry has, so that the entry stays.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `settling`: what a settle and a submit do with the end of an earlier submission, a decided record, and a merge queue that holds nothing of the place.
- `end-delivery`: an earlier submission's end is an end of its own, by its number.
- `caller-acts`: how a retry of the submission answers, what a fresh agent is given of an earlier retry, and which words a retry is refused for.
- `place-submitter`: flume host's answer to a submit it did not make, and a client with no answer.
- `caller-waits`: a place whose submission the merge queue does not hold waits on its caller.
- `place-line`: when a line says `submitted`.
- `the-list`: a place on hold reads `held`.
- `telemetry`: the wait on the merge queue is recorded only while it holds the submission.
- `base-places`: a launch on the branch of a base place whose submission the merge queue does not hold, and a take of it.
- `statechart-kinds`: which holds a retry of a run ends, and the words of a retry by a stage's path.
- `stage-runs`: the words that work was sent back with, and their place in each fresh agent's prompt.
- `seam-contracts`: the priority of a submit and a take, the head and priority of an entry, and the read of a request.
- `seam-fakes`: the fakes for them.
- `merge-queue-profile`: the priority in sluice's `submit` ask, an entry's head and priority from its record, and the read of a pull request.

## Impact

- `flume-seams`: `MergeQueue::submit` and `take` gain the priority, `Submission` its head and priority; a new `read_request`; `Submitter::act` tells a refusal from no answer; `SubmissionHeld`, `EndOf::Submission` and `StageHeld` gain fields that older documents read without.
- `flume-core`: `submit.rs`, `base.rs`, `take.rs`, `held.rs`, `ends.rs`, `wait.rs`, `pending.rs`, `acts.rs`, `chart.rs`, `start.rs`, `open_sessions.rs`, `deliver.rs`, `end.rs`, `status.rs`, `line.rs`, `list.rs`, `telemetry.rs`, `worktree_claims.rs`.
- `flume-fakes`, `flume-conformance`, the sluice profile, flume host's socket and its client.
- The JSON of status and of an end gains fields and loses none. An end's key keeps its form, `submission/<n>/<outcome>`.
- `flume retry <place> --submission` exits as a refusal where it exited 0 and submitted nothing. Scripts that ignored the exit are unaffected.
- `flume retry <place> --submission --words <words>` is refused, where it dropped the words and submitted.
- The site's pages on the merge queue, callers and holds, the commands, the held state and the parts of a prompt.
- The pinned sluice, 0.129.0, takes the priority and the read of a request already. That sluice keeps the priority a pull request was sent with is sluice's own bolt, `sluice-keeps-the-priority-a-pull-request-was-sent-with`.
