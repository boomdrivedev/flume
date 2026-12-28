# Verify

Read at `be1d62489b`, against `bolt/flume-next`. **The work falls short in two things, and the change is not archived.**

## What the apply stage must do

1. **`flume:test` fails.** `resident::tests::a_panic_in_the_lead_is_said_and_the_lead_goes_on` (`crates/flume/src/resident.rs:5852`) asserts 2 lines of "the core panicked: a core that panics" and gets 3. The lead's run now also does the requests to merge, on the same core, and says a third panic. The test's count and its comment, "does the moves and the live controls", are from before this change.
2. **One request can submit its base place twice.** See "The known gap". It fails the first requirement of `merge-requests`: a request "SHALL submit nothing more, after a restart too".
3. **A superseded citation.** `design.md`, decision 2, cites `a-bolts-kind-names-the-kind-that-mends-its-branch@b38dc3cb08d9`. The accepted version is `d09d05a8f4a1`. Only the citation changes; the work fits the new version.

## The checks

`sluice exec bolt/flume-next`, once: exit 1, `failed: flume:test`, 865 passed and 1 failed in the crate's unit tests. Every other check that it ran passed, the 22 scenarios of `merge_requests` in `conformance:test` among them. `site:release` was left out, since it runs only in the pool `forge`.

`cargo test` stops at the first test program that fails, so the gate never ran the crate's `end_to_end` program. These were run beside it, by name:

| Run | Outcome |
|---|---|
| The five tests of `end_to_end` that the specs name | 5 passed |
| `the_sluice_profile_passes_the_merge_queue_scenarios`, of `check-tools` | passed |

The rest of `end_to_end` has not run on this head.

## OpenSpec

- `openspec instructions apply --json`: `all_done`, 22 of 22 tasks.
- `openspec validate --strict`: valid.
- `openspec archive`: not run.

## The requirements

| Spec | Outcome |
|---|---|
| `merge-requests` | "A request to merge submits its base place once" is not met where the submission is decided before its status is written. Every named scenario passes, and the other requirements are met. |
| `seam-contracts` | Met, the withdraw over the fake and over the pinned sluice |
| `merge-queue-profile` | Met |
| `drive-store-profile` | Met |
| `command-line` | Met |
| `base-places` | Met |

## The three things asked

### 1. The accepted version of the bolt's kind

| `d09d05a8f4a1` | The work |
|---|---|
| After a fix lands, the drive asks again by the next number (`b38dc3cb08d9`: under the ask that stands) | Fits: the request ends `head-changed` with the new commit, and flume submits nothing itself |
| A member's retry asks again by the next number for the same commit | Fits: a new number at the same head is submitted |
| A unit took the ask back and was dropped, and the drive asks by the next number | Fits: `a_canceled_request_is_withdrawn` then queues request 2 |
| land-failed only after Flume reports the fixes past their bound | Differs in the word: see below |

`failed` is also said where the bound is not reached: each entry that a conflict named left the queue unlanded, or a hand withdrew the submission. The place does wait on its caller then (`a-base-place-whose-named-entries-left-the-queue-unlanded-waits-for-its-callers-retry@b24f3efd9685`), and the schema has no other word for it, though its text says "its fixes are past their bound". The cloud must read the reason. This asks nothing of the apply stage.

### 2. The withdraw scenarios over the real sluice

They ran, and both pass. No filter names one scenario, so the one test that holds them ran, with every merge queue scenario: 1 passed, 194 filtered out, 34 seconds.

### 3. The known gap

It is real. In a temporary scenario, since taken out, the store refused the status, the submission failed, and a core built afresh did the requests: **2 submits for one request, its one status `queued`.** `merge_asked` looks only at whether the merge queue has the submission now (`queue_has`), not at whether this request's submission was made and decided.

What a person sees:

- The kind launches no fix, or its bound is reached: the page shows nothing, then `queued`, for a commit whose checks have failed already. The checks run again, and `failed` comes one run late. The first failure is told to the place's recipients, and never on the request.
- A fix is live: `blocked`, naming the fix, though the request was queued. Nothing is submitted twice.
- The conflict named an entry that is still queued: by reading, not by a run, the request is submitted again before that entry is decided, and can conflict again.
- The submission landed: `merged`. No harm.

It needs flume host to stop, or the store to refuse the status, between the submit and its status, and the submission to be decided before the next run. A submit with no answer ("not known") leads to the same.

Accepted rules forbid it:

- `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`: before a tool repeats an act with no recorded end, it reads whether the act happened.
- `every-act-of-flume-is-safe-to-repeat@ce357261788a`: it names a place submitted twice as a breach.
- `a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live@c60a184034b2`: one ask, and a second submission that nobody asked for.

The store may already tell it, with no new event: each submit of a base place first writes `v10.RetryRequested` with the target `submission`, in the same log as the request. The place holds the verdict. How to use them is the apply stage's choice. A scenario must hold it: the status refused, the submission failed, a fresh core, one submit in all and the request `failed`. A new number at the same head must still submit.

## The claims

| Claim | What it asks here | The work |
|---|---|---|
| `a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live@c60a184034b2` | Submit on the caller's ask alone, no live place; the ask can be taken back, and the store says withdrawn or landed first | Fits, but for the gap |
| `a-base-place-whose-named-entries-left-the-queue-unlanded-waits-for-its-callers-retry@b24f3efd9685` | No submit by flume itself once the named entries left | Fits: `failed`, and the next number asks. The gap can break it |
| `a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time@9125ba3bc5c5` | Fixes stay flume's, one at a time, in their bound | Fits: `queued` stands while a fix or a named entry works |
| `a-bolts-kind-names-the-kind-that-mends-its-branch@d09d05a8f4a1` | Binds the cloud: the next number after a fix | Fits, with the difference of the word above |
| `a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes@68bfbcd361e6` | A base place that nobody asked to merge is never stalled for it | Not touched by this change, which the design names a non-goal |
| `each-submission-carries-the-promotion-policy-that-its-caller-names@709da84a62d3` | The ask is no approval; the policy comes from the launch | Fits: the request goes through the same submit and carries no policy |
| `flume-never-names-a-bolt@a9ad73ec942e` | No field, event or command of flume names a bolt | Fits: the command, the events and the pages say base place |
| `nothing-waits-on-a-member-between-approval-and-merge@191da5b1707f` | Binds the cloud: no member's act of the drive's own | Fits: each status leaves the next ask to the caller, and none asks a member |

The brief and the change name no mockup.
