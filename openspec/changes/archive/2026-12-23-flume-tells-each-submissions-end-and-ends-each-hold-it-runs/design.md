# Design

## Context

The motivation is in proposal.md. File names are those of the place's tree, which holds flume's main.

What stands today, in `crates/flume-core/src/`:

- `submit.rs`, `submit_here`, reads the branch's newest entry before its claim and looks only for a landing. The claim then makes that entry `before`, which `own_read` hides from every later settle. So a failure, a conflict or a withdrawal that no settle had read is dropped.
- `submit.rs`, `submission`, gives a newest entry that is not the place's, and one that is decided and matches no arm, to `due`, which does nothing for a place with nothing due. So the place reads submitted with no end.
- `held.rs`, `record_ends`, makes a submission's end of the current verdict and the current count alone.
- `line.rs` says `submitted`, and `telemetry.rs` records the wait on the merge queue, each by a predicate of its own that asks only whether a submit was made.
- `acts.rs`, `retry_answering`, drops what its submit did. For a stage it ends the hold on the name it resolved, a run's, and leaves the hold on the stage's path.
- `status.rs`, `chart_waiting_on`, has no arm for a statechart place's submission that is due and on hold.
- The merge queue seam's `submit` and `take` are given no priority.
- `acts.rs`, `retry_answering`, hands a stage's path to `chart.rs`, `retry_chart_stage`, with no words, and that starts each held session with none. It ignores what each start came to, and answers done where the hold kept no session at all.
- A send-back's words go into the one start that follows it, `submit.rs`, `fix_round`, and `chart.rs`, `tick_chart`. Nothing else holds them. A start that never began, a wait for room that a retry ends, a session made on hold and a stage retried after a stop-short each lose them.
- `acts.rs`, `retry_answering`, takes `--words` with the submission and drops them.

The change `flume-host-answers-and-stops-within-its-bounds-while-sluice-host-is-silent`, on main, covers a submit that a stop cut off (`mark_cut_off`, `made_before_the_end`), an entry given back at one head (`stays_open`), and a client that waits while flume host works. This change adds to those paths and changes none of their outcomes.

Seams reached: the merge queue seam, `crates/flume-seams/src/merge_queue.rs`, by its sluice profile, `crates/flume/src/profiles/merge_queue/sluice/`; and the submitter seam, `crates/flume-seams/src/submitter.rs`, by flume host's socket client, `crates/flume/src/served.rs`. The core names no tool.

## Goals / Non-Goals

**Goals:**

- One place in the core decides what a read of the merge queue means for a place, for its newest submission and for its earlier ones.
- One predicate says that the merge queue has a submission, and the line, the list and the telemetry read it.
- The words of a send-back and of a retry are held on the stage until they are out of date, and one place composes a fresh agent's words from them.
- A held document of any earlier flume reads as it did, and a place left wrong by one is put right at its next settle.

**Non-Goals:**

- sluice's own part: it keeps the priority that a pull request was sent with in its bolt `sluice-keeps-the-priority-a-pull-request-was-sent-with`.
- The hold on the submission of a place with stages, which `a-stage-or-submission-on-hold-runs-only-on-a-retry-that-names-it@503cd8d1e166` names as a break. This change makes such a hold read `held` and leaves whether it can be put as it is.
- A kind whose fix stage has a prompt with no `{{words}}`. Its agent reads no send-back's words, and the kind's own text is what puts that right.
- A place whose submission the merge queue withdrew follows no entry that a hand sends later. It waits on its caller, as now.

## Decisions

### 1. The held submission keeps the earlier ones whose end is not known

`SubmissionHeld` gains `earlier`, a list of `EarlierSubmission { submit, id, replaced, verdict }`, empty by default and left out of the JSON where empty. `submit` is the number the submission was counted as. `replaced` says that flume's own later submit took its place. `verdict` is its end once read.

`submit_here` reads the newest entry before its claim, as now. The claim's write then does one of these for a prior submission of the place's own with no verdict:

| What the read gave of it | What the claim writes |
|---|---|
| landed on the base | nothing: the place's work is over, as now |
| failed, in conflict or withdrawn | an `earlier` item with that verdict |
| waiting, under test or held | an `earlier` item with no verdict |
| none, though it has an id | an `earlier` item with no verdict, read by its id later |
| a request with no entry yet | nothing: no entry was made of it |

Where the newest entry is not the place's own and the place knows its own id, the same read asks `read_entry` for that id.

The write that records the submit's answer sets `replaced` on the undecided item where the merge queue made an entry or answered with a request. `made_before_the_end`, which takes the entry of a submit that a stop cut off, sets it in the same way. The answer's write drops the item where the merge queue gave the same entry back or the entry stays open, and changes nothing at a refusal.

At each settle, `submission` reads each item with no verdict by `MergeQueue::read_entry`, the seam's read of one entry by its id, on the place's base:

| `read_entry` | Then |
|---|---|
| landed, failed or in conflict | its verdict is written, so it is told |
| withdrawn, `replaced` | the item goes, and nobody is told |
| withdrawn, not `replaced` | its verdict is written, so it is told |
| waiting, under test, held or could not read | the item stays |
| none | the item goes |

`record_ends` makes an `EndOf::Submission` of each item that has a verdict and drops the item in the same write. The delivery is committed with that write, as every end's is, so an end is never lost between the two. A place with an item keeps a submission in flight for `pending`, whatever it waits on, so that a watch's settle reads it. The items go with the place once its work is over.

An earlier item starts no stage, launches no fix, counts no going-back and gives a statechart no evidence (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

A held landing, one that the forge refused, is live and decides nothing, for an earlier submission as for the last. flume makes no end of it today and makes none here. The stall tells of the last one's.

Not taken: act on the unread failure at a caller's retry in place of submitting. The caller asked for a submit and its head may hold the correction.

### 2. The end of an earlier submission is marked, and its key keeps its form

`EndOf::Submission` gains `earlier: bool`, false by default and left out where false. The key stays `submission/<n>/<outcome>`, so that a caller's `flume confirm` and the store's events read it as before. `ends.rs` words it "earlier submission 2 failed, submission 3 made since". `flume wait --submission` waits on the last submission's number, as now.

### 3. An inbox's outcome is told before it is confirmed

`collect` finds the submission that an outcome names:

1. The place's own, undecided: acted on, then confirmed, as now.
2. An `earlier` item: its verdict is written, which records the end, and then confirmed. Where the write is refused it is not confirmed.
3. The place's own with a verdict already held, or any other: confirmed with no act.

The third covers an outcome that flume told already and one of a submission that the place never made. It is told to nobody (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

### 4. flume submits nothing while it cannot read the last submission's end

Where the place has a submission with no verdict and the read before a submit gives no answer, `submit_here` makes no claim. A due submit stays due. A retry is refused with the read's words. To submit there would set aside an end that nobody has read. A place with no submission, or with its verdict held, submits as now.

A place whose branch holds nothing against its base ends as done with nothing submitted only past that same read, so an earlier submission whose end is not known is never set aside by it.

### 5. A decided record of the place's own is acted on

`submission` acts on a failed or conflicting record of the place's own submission where that settle's inbox was read, passed over no branch of the place's and gave nothing of it. Today it does so only for a base place and for an entry taken in from a request. The place's state holds the verdict, so a later inbox's outcome falls under decision 3's third case.

An entry that the records hold decided after a refusal, newer than `before`, is one that the refused submit made: its answer was lost. It becomes the place's submission as an open one does today, and its end is acted on in the same settle.

An entry of the place's request is its submission, except the entry that stood before the submit. A forge gives the same request to a branch submitted again, so the earlier entry carries the same request and has its own end.

### 6. A place that the merge queue holds nothing of waits on its caller

At a settle, for a place that waits on its submission alone (`waits_on_its_submission`), whose reads were all answered:

| What the reads gave | Then |
|---|---|
| a live entry of the place's | open, as now |
| a request with no entry, read held or not read yet | open |
| an outcome | acted on, as now |
| none of these | `waiting` is set, with words of what the records hold |

The words are, for example: "the merge queue holds nothing of its submission; the newest entry of its branch, #888, failed". The verdict stays none, so `submission_in_flight` keeps the place read by each settle, and `refresh_waiting` gives the wait its since and its stall.

A live entry of the branch on the base, read during this wait, becomes the place's submission by `read_after_refusal`, which takes this wait as well as a refusal's. So does a live entry read while the place's own is read decided: the own one goes to `earlier` with its verdict. The adopted entry counts as one submission more only where the number before it has an end, since an end's key is its number and outcome. So `submits` counts the submissions that the place followed, one that a hand sent among them.

Where the newest entry is `before`, landed on the base, with `Submission.head` the place's own head and `submits` above zero, the work is over, landed. It is an entry that the merge queue itself landed, of the very work that the place holds. An older flume set it aside unread. An entry of another head can be of an earlier place on the same branch name, and is left.

The words of this wait are written once and stand until it ends. Those of a request that is not held are written at each read of it (decision 8), since the reason sluice gives can change.

`Waits::Submission` is the wait's reason, whose meaning widens from "withdrew or refused" to "does not hold". No new reason is added: an older flume or a plugin that reads the document or the JSON would not know it, and the move is the same, a retry of the submission. Its words say why.

### 7. One predicate says that the merge queue has the submission

`SubmissionHeld::in_merge_queue` is true while `submitting` or `cut_off` stands, or while a submission is made with nothing due, no verdict and no wait. `line.rs`, `list.rs`, `telemetry.rs`, a launch on a base place's branch and a forecast in `base.rs`, and a take's refusal in `take.rs` read it in place of their own. A base place whose first submit is being asked waits on no move of its caller by the same reading. `forecasts` in `pending.rs`, by which a pass tells that a base place's forecast would be asked, reads as `forecast_base` does. A take keeps its refusal while the submit is being asked or was cut off, which the predicate holds. A landing that the forge refused is held by the merge queue while the place waits on its caller, so a launch on the branch, a forecast and a take refuse for it as for an open submission, and the line and the list give its own words. `submission_in_flight` stays as it is, since a settle still reads a place that waits. A statechart's evidence `place.submission` is unchanged.

### 8. A request with no entry is read once in five minutes, by a settle alone

`MergeQueue::read_request(place, request)` answers `Held`, `NotHeld { words }` or `CouldNotRead { reason }`, the last by default. `SubmissionHeld` gains `request_read`, the time of the submit's answer or the last read of the request. A settle reads it again only once five minutes have passed, by the host's clock, and only while no entry of the request is known. Status never reads it.

The sluice profile asks sluice host's `submit` with `status` and `json`, which submits nothing, and reads `state`, `draft` and the error's `kind`. No other read of sluice gives a request that it has not taken in. A draft is not held: sluice takes no draft in, and it makes a request a draft when its submission left the queue without landing. The submit itself marks the request ready, and the five minutes let that show.

sluice gives that status of a worktree's request alone, and refuses it of a branch named. So a base place's request, submitted by name, could not be read, and the place stays submitted while sluice holds the request or not. A base place's branch lands on a branch that takes pull requests seldom, and its caller sees the request on the forge.

That ask can have sluice host read the forge. It is for an act, the submit whose request is still out, and sluice host makes the call under its own budget (`a-host-fetches-only-for-an-act-even-under-load@63287dfe65c7`, `one-github-client-per-host@786dccccffe1`). flume's own count of calls stays zero.

Not taken: treat a request with no entry as not held after a time. A request can wait for its conditions for days, and sluice holds it all that time.

### 9. A retry of the submission answers by what became of it

`submit_here` returns whether it submitted, had nothing to submit, or could not, with words. `Submitter::act` answers `Err(NotMade::Refused(words))` or `Err(NotMade::Unanswered(words))`. The socket's `{"error":…}` line is the first, and so is an ask that was never sent, as where no flume host answers its hello. An ask that was sent and got no answer is the second.

`retry_answering` submits, settles the place as now and then answers:

| The submit | The place after the settle | The answer |
|---|---|---|
| made | no refusal held | done |
| made, refused by the merge queue | the refusal still held | refused, with its words |
| not made | the submissions rose and no refusal is held, since the settle made it | done |
| not made | any other | refused, with the words |
| unanswered | the submissions rose and no refusal is held | done |
| unanswered | any other | refused: not known yet, read `flume status <place>` |

flume host's socket answers a retried submit that the merge queue refused with an `error` line, by the same reading. A settle's own submit, which nobody waits on, answers as now. `worktree_claims.rs` logs an unanswered act as not known yet.

### 10. A retry ends the holds that kept the run

In `retry_answering`, where the stage at `index` is `OnHold`, the write that starts it removes the hold on its name and the hold on its session's path. For each other session of that entry that is `OnHold` with no hold of its own, the same write puts `HoldOn::Stage` of its name with the path hold's words, since and maker. Otherwise that session would be on hold with nothing that a retry could end. Where the stage is not `OnHold`, a hold on the path kept something later, and it stands. A retry by the path ends the path's hold and starts each session that it alone kept, with the words of decision 14.

`chart_waiting_on` gives a due submission on hold the wait that a simple kind's has.

The report that a place on such a hold read `delivered` in the list was not reproduced from the code: a run made on hold reads `held` in the write that makes it. The one gap found is the due submission above. The scenario "A stage's next entry put on hold again" replays the reported sequence and asserts what status and the list say, and the task that writes it corrects whatever it shows.

### 11. The priority goes as it is

`MergeQueue::submit` and `take` gain `priority: i64`, given `HeldState.priority` as the claim's write reads it. The sluice profile puts it in the ask's `priority`, always. sluice reads that field at every version that flume submits to, 0.114.0 and later.

`Submission` gains `head` and `priority`, both optional, from the record. Where the read before a submit gave a live entry of the place's own at the head that the submit sends, the submit names that entry's priority: sluice gives an entry back only at the same priority, and otherwise makes a new one behind those already queued (`a-submission-carries-its-places-priority`, `a-submit-at-its-live-entrys-head-gives-that-entry-back`). A record with no priority leaves the place's own.

### 12. A stage keeps the words that it was sent back with

`StageHeld` gains `sent_back`, the words that the stage was sent back with, none by default and left out of the JSON where none. It is written in the write that sends the work back, before any start:

| The send-back | The write | The stage that gets it |
|---|---|---|
| a failed or conflicting submission, or found work, of a simple kind | `fix_round` | the stage it goes back to; every later stage's is cleared |
| the same past the kind's bound, where nothing starts | `fix_round` | the same stage, so that a caller's retry of it has the newest words |
| any of a statechart kind | `tick_chart`, which takes `ChartHeld.words` | each session of the first entry that runs agents |
| a stage of a statechart kind entered again with no new words, its last entry not passed | `tick_chart` | each session of the new entry, from the last entry's |

Where a hold names the stage that a simple kind's work goes back to, the same write leaves the stage on hold with its words, and nothing starts: only a retry that names the stage runs it (`a-stage-or-submission-on-hold-runs-only-on-a-retry-that-names-it`). `flume hold` refuses the current stage once it started, so the case is a change's code held while its submission is open, never a one-stage fix's.

It stands until a later send-back replaces it, or until a retry of an earlier stage has the stage run again from nothing, which clears it. So each repetition of a repeating stage gets it, and a retry of the stage after it delivered does too.

`claim` in `start.rs` puts it first in the prompt's `{{words}}` of every fresh start, whoever makes the start. `start_stage`'s words, `StartHeld.words` and `RoomWait.words` never hold it. So flume's own fresh starts, after a spent account, an unsettled agent or a conversation not carried, get it once and in its place, with `told` as it is. A start that resumes or carries a conversation is not given it, and neither is an agent kept open: `answer` in `open_sessions.rs` hands that one the question and the answer alone.

Not taken: put the words back into the retry's own from the last start's. A start that waited for room, was made on hold or was cut off before its claim has no such record, and each path would need its own rule.

### 13. A stage keeps what a retry gave it until an agent has read it

`StageHeld` gains `untaken`, `{ question, words }`: the question that the last agent stopped with and the retry's words, each optional, both of a retry whose start has not begun. A retry that starts a stage afresh writes it in the write that ends the stage's hold and its wait:

- `question` is the stop-short's words where the stage ended short, and otherwise the `untaken` question.
- `words` are the retry's own where it gives any, and otherwise the `untaken` words.

So a second retry with other words replaces the first's, one with none keeps them, and the question stays through both. `answered` composes the two as it does today, and its result is what `start_stage` is given. The write that reads a start of the stage begun clears `untaken`, by one helper for the places that write it in `deliver.rs`, `end.rs` and `open_sessions.rs`. The write of a stop-short or of the stage's end clears it too, since that agent worked on it. A send-back clears it, and so does a retry of an earlier stage. An answer that resumes a hibernated agent writes it as any retry does, so it outlives a resume that never began. `flume prompt` shows `sent_back` and `untaken` as the stage's next fresh agent would get them. A hold put on a stage that waits for room leaves it, so the retry that ends the hold gives those words.

A fresh agent's words are then, in order: `sent_back`, flume's own words where flume makes the start, `question`, `words`.

### 14. A retry by a stage's path gives its words to each run it starts

`retry_chart_stage` is given the words. The write that ends the path's hold writes `untaken` of each session it starts, composed as decision 13 has it for a run, and each is started with that. One function maps what a start came to onto an answer, for a run's retry and for a path's. A path's retry is refused where a start was refused, naming each such session and why, and the others run.

### 15. Words that can reach no agent are refused

A retry with words is refused before it ends or changes anything, the hold and the wait standing, where:

| The retry names | The words say |
|---|---|
| the submission, of any kind, a base place's too | a submission runs no agent; retry the stage that the words are for |
| a stage's path whose hold keeps no session yet, or only sessions held by their own names | no run of the stage is there to read them; retry with no words, or name the session |
| a stage whose prompt has no `{{words}}`, by `prompt::asks`, where the start is a fresh one | the stage's prompt takes no words |
| a command stage, as today | a command takes no prompt |

A stage that waits on readiness is known to reach no agent only once readiness ran again. Where it fails again, a retry with words is refused with the failed step and its words, and says that the retry's words are kept: `untaken` holds them, and the next retry with none gives them. A retry with no words answers as now.

A retry with no words is refused for none of these.

### Claims relied on

Each was read in Boom at its newest accepted version. The six of proposal.md, and:

- `an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it@a66b0255766e`
- `a-submit-at-its-live-entrys-head-gives-that-entry-back@83d49c4fb240`
- `a-worktree-names-its-one-submitter@96aa65590c64`
- `every-act-of-flume-is-safe-to-repeat@ce357261788a`
- `an-ends-delivery-is-committed-with-the-write-that-records-the-end@f53af4a657c3`
- `a-settle-reads-only-the-places-where-something-is-pending@1e47ce977420`
- `a-host-fetches-only-for-an-act-even-under-load@63287dfe65c7`
- `one-github-client-per-host@786dccccffe1`
- `code-outside-a-profile-names-no-tool@b5d4362bd9a3`
- `residents-ask-each-other-by-socket@1c25d836b9e1`
- `entries-are-ordered-by-priority-then-by-submission@0b89e50a40f1`

The design departs from none, and proposes none.

## Risks / Trade-offs

- [A place left "submitted" by an older flume is told as waiting at the first settle after the update, and stalls five minutes later, all such places at once] → That is what the report asked for. Each is told once, and its words name the entry.
- [An entry decided between a settle's inbox and its read of the record is acted on from the record, and the inbox's outcome stays owed until the next submit collects it] → It is confirmed then with no act. The merge queue gives it again until that.
- [sluice's read of a request reaches the forge] → One ask for each untaken request in five minutes, by a settle alone.
- [An earlier landing told while a later submission is open can surprise its reader] → The notice says that it is the earlier one, and which is the later.
- [A script that relied on `flume retry --submission` exiting 0 at a refusal now fails] → The exit was wrong, and `reference/commands.md` gives the new one.
- [Existing engine scenarios can assert the old silence for an earlier outcome or a record that no inbox gave] → The task that changes the behavior changes them with it, by the spec it names.

- [A conflict's words stay with a stage whose agent merged the base already, so a later fresh agent of it reads them again] → The merge of a revision that the branch holds changes nothing, and an agent with no words of the conflict is the break that the rule names.
- [A lost conversation whose stage's prompt has no `{{words}}` is retried with words, and its conversation then cannot be carried] → Whether it can is known only at the start. The words stay in `untaken` and in the start's record.
- [A place that an older flume sent back, whose start never began, has its words in that start alone] → A retry of it after the update loses them, as today. Its caller gives them again from status, which still holds the submission's outcome.

## Migration Plan

Each new field reads as absent from an older document, and an older flume ignores each. No store event changes. A roll back leaves held places with a wait in `waiting`, which every earlier flume reads as a retry of the submission.
