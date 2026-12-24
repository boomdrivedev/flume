# Design

## Context

See proposal.md for why. Each settle of a submitted place makes two reads in `crates/flume-core/src/submit.rs`:

- **The inbox.** `collect` acts on each outcome and then confirms it. The sluice profile knows the states `landed`, `failed`, `conflict` and `refused`. A hold's notice comes in the state `waiting`, so the profile passes the branch over.
- **The record.** `read_submission` gives the place's own entry. An entry behind a hold reads as waiting, with nothing of the hold.

A base place has no inbox. Its take is read in `crates/flume-core/src/take.rs`, from the record alone.

Every end that flume tells goes one way: a write puts it in the place's `ends`, that write commits its delivery to flume's store, and the settle hands it to each recipient. This change uses that way.

### What sluice says

| What | Where | Since |
|---|---|---|
| the hold: `check`, `file`, `why`, `at`, `ids`, `since` | `key_held` in a branch's status, null where there is none | 0.109.0 |
| `told`, every entry the hold keeps, those queued after a held one among them | the same | 0.143.0 |
| the notice, one for each entry a worktree submitted: the entry's record, still `waiting`, with prose and the delivery key `<id>:held-<start>` | the inbox, while the hold stands | 0.143.0 |

- `<start>` is the hold's `since` with only its letters and digits, as `20261222T101500Z`.
- The notice has no field for the check or the file. Only the status gives them as fields.
- An entry submitted by name has no notice. A pull request's is posted on its check. The status covers both.

So the least sluice this change needs is **0.109.0 to tell**, below the 0.114.0 that flume already asks for, and **0.143.0 for there to be a notice to confirm**. `devenv.nix` pins 0.129.0, which has the first and not the second.

## Goals / Non-Goals

**Goals:**

- One telling for each hold and place, whichever read finds it first.
- No second way of telling or of confirming.

**Non-Goals:**

- Telling that a hold ended. The work's own outcome follows.
- Moving the pin of sluice, or the least version that flume hands work to.
- Changing how flume confirms any other outcome.

## Decisions

### 1. The hold is a field of the submission, read from the status

The seam (`crates/flume-seams/src/merge_queue.rs`) gains `BranchHold { check, file, since }`, and `Submission` an optional `branch_hold`. The sluice profile (`crates/flume/src/profiles/merge_queue/sluice/mod.rs`) fills it wherever it builds a `Submission` from a branch's status, where `ids` or `told` names the entry. The core names no tool (`code-outside-a-profile-names-no-tool@b5d4362bd9a3`).

The name says `branch`, since `hold` alone is already a caller's hold on a stage.

Alternatives:

- **The inbox alone.** It misses a base place, a take, a pull request and every sluice before 0.143.0.
- **Following `after` to find entries behind a held one.** `told` already names them, by sluice's own reading. Before 0.143.0 only the entries in `ids` are found.

### 2. The notice is an outcome of the inbox, with its fields from the status

`SubmissionOutcome` gains `BranchHeld { branch, hold }`. For a record that is `waiting` under a key `<id>:held-<start>`, the profile reads the branch's status, kept by its version, and takes the `key_held` whose `since`, cut to letters and digits, is `<start>`. Nothing is parsed from the prose.

| The status | The inbox gives |
|---|---|
| has that hold | the notice, with its key |
| was read and has none, or a later one | nothing: the hold is over, and sluice stops giving its notice |
| could not be read | the branch passed over with words, the notice left owed |

A `waiting` record under any other key stays passed over, as now.

### 3. One end for each hold, by its key

`EndOf` gains `BranchHeld { branch, check, file, since }`, with the key `branch-held/<branch>/<since>`. One function of the core puts it in `ends` in one write, unless an end with that key is there, as the stall and the own-work report do. It answers whether the end stands, written now or before. Three callers use it:

1. `collect`, for a notice of the place's submission or of an earlier one of its own that is still open. It confirms where the answer is yes.
2. The settle's read of the place's own open entry, for `branch_hold`. It has nothing to confirm.
3. `collect_take`, for the open take that is the place's. The branch is the take's target, the base place's own branch.

The key holds the hold and no submission, so a new submit during one hold tells nobody again. The branch is in the key because a base place can wait on two: its base's and its own.

The end writes no verdict and no `waiting`, so nothing that follows a submission's outcome moves. A notice of a submission that the place never made is confirmed and told to nobody, as its outcome is now.

Alternative: **a state `Held` for the submission.** That state means a landing that the forge refused, on which the caller must act (`a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands`). Here the caller has nothing to do.

### 4. The notice is confirmed last, and not past something unread

In sluice a reader's confirmation moves its position, which covers every delivery before it. So `collect` leaves a hold's notice unconfirmed where the same inbox passed a branch over, or gave before it an outcome whose act was not written. The hold is told all the same. The notice stays in the inbox while the hold stands, and a later settle confirms it (`flume-confirms-an-outcome-only-once-it-acted-on-it@b5037f47fcd4`).

An outcome's own confirm is as the change before this one left it.

### 5. No new event in flume's store

The notice is one more delivery, in the version that the store's deliveries have when this is built: `v4.Delivery` in this tree. Its key has a new form and its message new words, and both are text to the store. No event and no field is added, so no version is.

What a reader gets wrong that passes over this delivery: nothing about the place. The work still waits, and its landing or failure comes as a delivery of its own. The reader only does not learn why the work waits, which `flume status` gives.

### 6. Status reads the hold from the same record

`flume status` already gives the submission as the record gives it, so `branch_hold` is in its JSON. `crates/flume/src/commands/print.rs` prints one line for it. It is read each time and never held, so it goes when the hold does. The place's line stays `submitted`.

### Claims relied on

- `a-key-the-tree-does-not-bear-out-holds-the-branch@96f536086318`
- `flume-confirms-an-outcome-only-once-it-acted-on-it@b5037f47fcd4`
- `each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it@fdd3edb4ad56`
- `an-ends-delivery-is-committed-with-the-write-that-records-the-end@f53af4a657c3`
- `an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it@a66b0255766e`
- `a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask@b30146ba6841`
- `a-settle-reads-only-the-places-where-something-is-pending@1e47ce977420`
- `every-act-of-flume-is-safe-to-repeat@ce357261788a`
- `flume-reads-sluices-records-on-sluice-hosts-socket@fc1d9d42ad23`
- `each-surface-answers-from-one-core-in-one-form-that-only-gains-fields@3fa3e02b37a9`
- `code-outside-a-profile-names-no-tool@b5d4362bd9a3`

This change proposes no claim: the first two already state the rule.

## What the tree holds as this is built

The branch holds the bolt at `8d8b4b636`, which holds main up to `ad4f07d78`:

- **`collect_take` in `crates/flume-core/src/take.rs`** returns while a command asks the take, follows the place's open take by its own entry where a newer one stands past it, refuses one that is gone, and decides with `fix_when` when a fix may start. Decision 3's third caller goes where that function has read the take as the place's own and still open.
- **The seam, the profile and the fake have `read_take`**, one more read that gives a `Submission`. It gives `branch_hold` too.
- **`status.rs` and `print.rs`** give each fact's source and why work waits. The hold's line goes beside the submission's, in that form.
- **The host's settings have selectors and streams.** Nothing here reads them.

main alone holds `18e9a8e69`: **a read of the store gives a shared document**, which a write takes by `into_owned`. The new end is written through `update`, as the others are, and nothing here keeps a reference to a document that was read.

## What was checked again

Each was read in the merged tree, or in sluice's at v0.146.3. The fourth moved; the others stand.

1. `collect` in `submit.rs` confirms an outcome after its act, and `decides`, `earlier` and `acted` sort the outcomes. `submit.rs` is as it was.
2. The settle's arm for an open entry runs for a base place and for a request's entry, whose inbox gives nothing. Where a newer entry stands past the place's own, `own_entry` reads the place's own open one, so the hold is told there too.
3. An end is pushed once by `EndHeld::same`, and its delivery is committed with that write (`held.rs`, `deliveries.rs`), just before the document's. Where only the document's write is refused, the recipients can be told already; sluice's notice then stays owed, and the next settle records the end under the same key and tells nobody again.
4. Moved: the exhaustive matches on `EndOf` are `key()`, `end_key()` and `recipients()` in the seams' `held.rs` and `what_ended` in `ends.rs`. `newest` in `wait.rs` passes over a form it does not name. main added none. Those on `SubmissionOutcome` are `verdict_of` and the `collect` sort in `submit.rs`, `Taken::from` in `take.rs` and `handed` in the fake.
5. `END_KEY_FORMS` in `crates/flume-seams/src/held.rs` is the one list of key forms in the code. The site has two, in `callers-and-holds.md` and `state.md`.
6. A place with an open submission or an open take is pending for each watch (`pending.rs`).
7. flume's store gives a delivery as `v4.Delivery`.
8. sluice's status gives `key_held` with `ids`, `told` and `since`, and its inbox a hold's notice as `waiting` with the key `<id>:held-<start>`, while the hold keeps the entry waiting.

No reader in this tree takes the forms of an end as a closed list but the seams' own types: the Claude Code plugin's hooks and the herdr plugin's scripts read no end, and the site's lists are prose.

## Risks / Trade-offs

- [The pinned sluice sends no notice, so no test runs one from a real sluice] → The profile's tests answer from a stand-in with documents in v0.146.3's form. The record's path, which tells the launcher, needs no newer sluice.
- [An older flume cannot read a held document that has the new end, and would not list that place] → Roll forward. No other place is touched, and the merge queue goes on with the work.
- [Before sluice 0.143.0, work queued behind a held entry is not told] → It waits and lands as before, and is told once sluice is newer.
- [A branch that stays unreadable keeps a notice unconfirmed] → The launcher is told already. sluice stops giving the notice when the hold ends.
- [A hold that begins and ends between two settles is told to nobody] → There is nothing left to wait for.
