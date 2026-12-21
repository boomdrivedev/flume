# Verify

The change at head `8b4ae181b` of `change/a-step-delivers-only-the-work-made-since-its-last-ask`, against its base `bolt/flume-follows-each-agent-by-one-observation`.

**Outcome: not archived.** The gate fails one test of `flume:test`. OpenSpec passes, and the work meets every requirement and scenario of the change's delta specs.

## The gate

`sluice exec bolt/flume-follows-each-agent-by-one-observation`, run once in the place with no command after it:

- moon ran 25 tasks: 24 completed, 1 of them cached, and 1 failed. sluice replayed `site:build`, for which it had no recorded result, and that run passed. sluice recorded 24 results for `8b4ae18`.
- **`flume:test` failed**: 698 passed, 1 failed.

  ```
  ---- resident::tests::a_control_the_store_holds_wakes_the_lead stdout ----
  thread 'resident::tests::a_control_the_store_holds_wakes_the_lead' panicked at crates/flume/src/resident.rs:3983:54:
  its answer
  ```

  The test panics at `controls[0].answer_of(None).expect("its answer")`. The lead's wait on the controls returned, because the control was no longer unanswered, but the store's controls then held no answer for it. This change does not touch `crates/flume/src/resident.rs`. The test's world, `a_lost_fix`, settles a place, and with this change a settle of a `commits` stage with a commit past its last ask reads the place's tree once more. This report does not decide whether that read, or a race already in the test, causes the failure. The verify stage runs the gate once, so it ran the test no second time.
- `flume:lint`, `flume:calls` (6 passed) and `site:build` passed.
- sluice's sandbox refused network-outbound for moon and git: name lookups through `/private/var/run/mDNSResponder`, and one more outbound connection by moon. The run went on and recorded its results.

## OpenSpec

- `openspec instructions apply --change a-step-delivers-only-the-work-made-since-its-last-ask --json`: `state` `all_done`, all 17 tasks done.
- `openspec validate a-step-delivers-only-the-work-made-since-its-last-ask --strict`: "Change 'a-step-delivers-only-the-work-made-since-its-last-ask' is valid".

## The specs against the work

### stage-runs: An answer moves its start's last ask

- The answer's ask is read in `claim_answer` (`crates/flume-core/src/acts.rs`) before the claim's write, and written on the take as `AnswerClaim::ask`. `ask_now` (`crates/flume-core/src/reading.rs`) gives the branch's head, else the base revision, the host's time, the lines of `made.jsonl` and Boom's entry. `Taking::asks` is true for an answer handed to the agent kept open (`open_sessions.rs`) and for one that resumes a hibernated stage (`hibernate.rs`). It is false for the retry that a fresh agent carries (`acts.rs`).
- The write that records the answer moves `StartHeld::asked`: `Kept::carry_on`, given the ask by `Engine::answer` and by the settle of a take (`answer_takes.rs`), and the record of `answer_hibernated`. A take written before, which holds no ask, records the ask read at that write.
- A resume takes over its start's `asked` and `boom` (`start.rs`). Every other start begins with none.
- Scenarios: "an answer taken in its session moves the start's last ask" (`open_sessions.rs`) asserts the head, the time and `made_from: 2`. "a commit made once the agent took its answer counts though its take's command ended" (`caller_acts.rs`) asserts the last ask's head before the commit, and delivery at the commit. "an answer that resumes a hibernated code counts from the answer" (`hibernation.rs`) asserts begun, the resumed start's ask and the stop check's words. The S131 scenario asserts that the retry's start, number 2, holds no ask (`stage_runs.rs`).

### stage-runs: A commits deliverable counts only on a tree that matches its head

- `Engine::facts` reads the place through the bound place seam's `read`, in the same pass, only for a `commits` deliverable with a commit past its last ask. `tree_at` counts the deliverable only for a live read at the facts' head with no uncommitted file. It names why a read that is gone, unread or at another head does not count. Untracked files are not read. No other form reads the tree.
- Scenarios: "a commits deliverable counts only once no tracked file differs from the head" covers `lock.rs` changed, the stop check naming it with "commit or restore", delivery once the tree is clean, and `notes.txt` untracked. "a change written counts with a tracked file changed" covers construct with `README.md` changed. Both are in `stage_runs.rs`. `places.rs` now counts one more `read` in the place: the commit's tree.

### stage-runs: A stage ends at its deliverable, read at one head

- `Engine::delivered` reads each form from `start.last_ask()`: `commits`, the change's forms, `archived` and `committed:<path>` from its head, and `report:<path>` from its time.
- Scenarios: "an answered code agent that changes a file and goes quiet is kept at work" asserts begun under start 1, the stop check's words ("since the answer it took", the head then, `flume needs`), and delivery at the new head once the tree is clean. "a report written before an answer is owed again after it" asserts that the report is owed again and is delivered once written again, uncommitted. The existing scenarios S3, S2 and the re-read across heads are unchanged.

### stage-runs: The stop check

- `stop_words` names each deliverable as owed `since_last_ask`: "since the stage started", or "since the answer it took, when the branch's head was <head>". For `commits` it names each tracked file changed, to commit or restore, or why the tree did not count. The stop-short words are kept. `group_words` takes the same `since`.
- As design 4 decides, the tree is read only once a commit past the last ask exists. So an answered agent with `lock.rs` changed and no commit past the ask is sent back for the commit, and `lock.rs` is not named. The scenario asks only for the commit since the answer, the head then and the way to stop short. Once the agent commits, the words name `lock.rs`.

### made-things: A declared thing with no line is not yet made

- `made_since` and `unmade` count from `last_ask().made_from`. `lines_from` and `stage_made` still carry every line since the stage's count began.
- Scenario: "a line written before an answer is owed again after it" (`made_things.rs`) asserts begun and the stop check naming `preview`, then delivery at the second commit with both lines carried. "A line an earlier start wrote" still holds, since a retry carries no ask.

### proposing-stages: Each ask of a stage that proposes holds Boom's last log entry

- `Engine::boom_entry` returns none for a stage that proposes nothing, or for a binding with no claims profile. Otherwise it reads the claim store's `sends` after the position the drive's notes keep, else after entry 0, and gives `BoomEntry::Read { entry: last }` or `BoomEntry::Unread { reason }`. `claim` reads it before its write, and a resume does not read it again. `entered` and `carried_count` hold it on the count, and `ask_now` holds it on the answer's ask.
- Scenario: "each ask of a stage that proposes holds Boom's last log entry" (`proposing_stages.rs`) asserts entry 40 from one read `sends <drive> 0`, entry 44 at the answer, the read's words "the store cannot be opened" on the count, and, for gather, no entry and no read of the sends.

### The held state and the site

- `Ask`, `BoomEntry`, `Counted::boom`, `StartHeld::{boom, asked, last_ask}` and `AnswerClaim::ask` (`crates/flume-seams/src/held.rs`) are each `serde(default, skip_serializing_if = "Option::is_none")`. `a_start_written_before_counts_from_itself` and `a_held_state` cover reading a document written before and the round trip.
- `site/src/content/docs/guides/kinds.mdx` (the deliverables table and the paragraphs after it) and `site/src/content/docs/guides/claude-code.mdx` (the stop check) say what tasks 2.8 and 3.4 ask. `site:build` passed.

## Notes for the apply stage

- The gate's failure above is the one thing that stops the archive.
- The Boom claims the design cites stand, `a-deliverable-counts-only-when-made-since-its-stages-last-ask@80bd5dcebac4` and `after-an-answer-a-stage-owes-new-work-traced-to-its-start@94b8aeac5f13` among them. These lines still cite the claim's earlier name, `a-deliverable-counts-only-when-made-since-its-stage-started`. The first three are in files this change touched; the others are in files it did not:
  - `crates/flume-core/src/reading.rs:2`
  - `crates/flume-core/src/start.rs:1015` and `:1282`
  - `crates/flume-core/src/answer.rs:521`
  - `crates/flume-core/src/end.rs:585`
  - `crates/flume-fakes/src/git.rs:23`
  - `crates/flume-conformance/src/seams/history.rs:3`
  - `crates/flume-conformance/src/engine/kept_branches.rs:237`
  - `openspec/specs/command-stages/spec.md:83`

  No task asks for these to change, and this report does not hold them against the work.
