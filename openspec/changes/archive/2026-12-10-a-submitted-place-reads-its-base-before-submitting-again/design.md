# Design

## Context

A place's submission holds `before`: the branch's newest entry when the place was launched, and again before each submit. The place never reads that entry as its own. It is an earlier place's entry of the same name, or the place's own earlier entry, which flume decided already.

A submit sets `before` to the branch's newest entry, whatever it is. A settle reads the branch's newest entry. Where it is `before`, the settle reads none. A settle reads a landing and ends the work. A submit read nothing of the landing first.

On deneb, a retry naming the submission reached flume host after #215 landed and before any settle read it. The submit set `before` to #215. The forge refused the pull request, and the refusal became the verdict. No later settle read #215.

## Decisions

### 1. A submit reads the base's records first

`submit_here` reads the branch's newest entry on the base before its claim, the read that gave `before`. The place's own entry is that entry unless it is the place's `before`. Where the place's own entry landed on the base, the place's work is over, landed, and nothing is submitted. Otherwise the submit goes on, and `before` is the entry read.

This holds for the due submit too. Where a hand landed the branch before flume submitted it, the work is over. A settle reads the same thing from the same records (`a-landed-submission-makes-the-work-over-and-flume-tidies-the-place-itself`).

The path not taken: refuse a retry naming the submission while the place's submission is open. A retry can come after a restart, before any settle read the outcome. And a retry still reads nothing when the landing came after the last settle.

### 2. A refusal at submit is read against the records again

Where the merge queue refuses the submit, flume reads the branch's newest entry again. It reads the place's own entry as before the claim. The claim moved the place's last entry into `before`, so the read uses the `before` from before the claim.

- Where the place's own entry landed on the base, the place's work is over, landed. One write counts the submit and ends the work.
- Where it is open, waiting or under test, it stays the place's submission. One write counts the submit and keeps the entry's id, its request and the `before` from before the claim, with no verdict. Each settle reads it again (`an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it`).
- Otherwise the refusal is the verdict, as before.

The refusal's words are never read. The base's records tell whether the branch's work stands in the queue or landed, whatever words the forge gave.

### 3. A request opened again keeps its open entry

Where the merge queue answers a submit with a request, and the place's own entry read before the claim is open and was taken in from that request, that entry stays the place's submission. Without this, `before` holds the open entry, the place waits for an intake of the request, and no settle reads the entry's landing.

A request answered after a decided entry still makes that entry `before`, as before. So a failed entry taken in from the same request is never read as the new submission's entry.

### 4. A state written before stays as it is

A place whose state an earlier flume wrote in this way holds its own landed entry as `before`. Nothing in its state tells that entry from an earlier place's entry of the same name: the seam gives no entry's head. The place still reads none, and waits on its caller's retry or drop. On deneb, crew dropped the place at 20:16Z, and flume tidied it at 20:18Z.

## Risks

- A submit makes one more read of the merge queue's records. The sluice profile answers it from the records it keeps while their version stands.
- A merge queue that refuses a submit while the branch's entry is open, for a reason other than the branch's work, leaves that entry the place's submission. The settles go on reading it until it is decided.
