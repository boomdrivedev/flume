# Verify

The change at head `7747c444d` of `change/a-step-delivers-only-the-work-made-since-its-last-ask`, against its base `bolt/flume-follows-each-agent-by-one-observation` at `ed71932`.

**Outcome: archived.** The gate passes, OpenSpec passes, and the work meets every requirement and scenario of the change's delta specs.

## The gate

`sluice exec bolt/flume-follows-each-agent-by-one-observation`, run once in the place with no command after it, exited 0:

- moon completed 25 tasks, 13 of them cached. sluice passed 24 tasks, 13 of them replayed, and recorded 11 results under their keys for `7747c44`.
- `flume:test` passed: the binary's own tests ran 699, all passed, among them `resident::tests::a_control_the_store_holds_wakes_the_lead`, which task 3.5 makes read the store's controls only once the lead holds the answer. The other suites of `flume:test` passed too.
- `conformance:test`, `conformance:calls`, `conformance:coverage`, `core:test`, `seams:test`, `fakes:test`, `flume:calls`, `flume:lint`, `flume:format`, `plugin-claude:test`, `nix:typecheck`, `nix:test`, `root:changes`, `root:fence`, `root:format`, `site:install` and `site:build` passed.
- moon logged "No internet connection, skipping dependency install" for the rust toolchain. The run went on and recorded its results.

## OpenSpec

- `openspec instructions apply --change a-step-delivers-only-the-work-made-since-its-last-ask --json`: `state` `all_done`, all 18 tasks done.
- `openspec validate a-step-delivers-only-the-work-made-since-its-last-ask --strict`: "Change 'a-step-delivers-only-the-work-made-since-its-last-ask' is valid".

## The specs against the work

### stage-runs: An answer moves its start's last ask

- `claim_answer` (`crates/flume-core/src/acts.rs`) reads the answer's ask before the claim's write, and writes it on the take as `AnswerClaim::ask`. `ask_now` (`crates/flume-core/src/reading.rs`) gives the branch's head (else the base revision), the host's time, the lines of `made.jsonl` and Boom's entry. `Taking::asks` is true for an answer handed to the agent kept open (`open_sessions.rs`) and for one that resumes a hibernated stage (`hibernate.rs`). It is false for the retry that a fresh agent carries (`acts.rs`).
- The write that records the answer moves `StartHeld::asked`. These writes are `Kept::carry_on` (given the ask by `Engine::answer` and by the settle of a take, `answer_takes.rs`) and the record of `answer_hibernated`. A take written before this change holds no ask, so its record holds the ask read at that write.
- A resume takes over its start's `asked` and `boom` (`start.rs`). Every other start begins with none.
- Scenarios:
  - "an answer taken in its session moves the start's last ask" (`open_sessions.rs`) asserts the head, the time and `made_from: 2`.
  - "a commit made once the agent took its answer counts though its take's command ended" (`caller_acts.rs`) asserts that the last ask holds the head before the commit, and that construct delivers at the commit.
  - "an answer that resumes a hibernated code counts from the answer" (`hibernation.rs`) asserts that code is begun, the resumed start's ask, and the stop check's words.
  - The S131 scenario asserts that the retry's start, number 2, holds no ask (`a_retrys_start_holds_no_ask`, `stage_runs.rs`).

### stage-runs: A commits deliverable counts only on a tree that matches its head

- `Engine::facts` reads the place through the bound place seam's `read`, in the same pass, only for a `commits` deliverable with a commit past its last ask. `tree_at` counts the deliverable only for a live read at the facts' head with no uncommitted file. It gives the reason a read that is gone, unread or at another head does not count. Untracked files are not read. No other form reads the tree.
- Scenarios:
  - "a commits deliverable counts only once no tracked file differs from the head" covers `lock.rs` changed, the stop check naming it with "commit or restore", delivery at the commit's head once the tree is clean, and delivery with `notes.txt` untracked.
  - "a change written counts with a tracked file changed" covers construct delivering with `README.md` changed.

  Both are in `stage_runs.rs`. `places.rs` counts one more `read` in the place: the commit's tree.

### stage-runs: A stage ends at its deliverable, read at one head

- `Engine::delivered` reads each form from `start.last_ask()`. `commits`, the change's forms, `archived` and `committed:<path>` read from its head, and `report:<path>` reads from its time.
- Scenarios:
  - "an answered code agent that changes a file and goes quiet is kept at work" asserts that code is begun under start 1. It asserts the stop check's words: "commits", "since the answer it took", the head then and `flume needs`. It asserts delivery at the new head once the agent commits and the tree is clean.
  - "a report written before an answer is owed again after it" asserts that the report is owed again, with the words naming its path "since the answer it took". It asserts that the report is delivered once written again, uncommitted.
  - S3, S2 and the re-read across heads stand unchanged and pass.

### stage-runs: The stop check

- `stop_words` (`crates/flume-core/src/agent_acts.rs`) names each deliverable as owed `since_last_ask`: "since the stage started", or "since the answer it took, when the branch's head was <head>". For `commits` it names each tracked file changed, to commit or restore, or the reason the tree did not count. It keeps the stop-short words. `group_words` takes the same `since`.
- Design 4 reads the tree only once a commit past the last ask exists. So an answered agent with `lock.rs` changed and no commit past the ask is sent back for the commit, and the words do not name `lock.rs`. The scenario asks only for the commit since the answer, the head then and the way to stop short. Once the agent commits, the words name `lock.rs`.

### made-things: A declared thing with no line is not yet made

- `made_since` and `unmade` count from `last_ask().made_from`. `lines_from` and `stage_made` still carry every line since the stage's count began.
- Scenarios:
  - "a line written before an answer is owed again after it" (`made_things.rs`) asserts that the stage is begun and that the stop check names `preview`. It then asserts delivery at the second commit with both lines carried.
  - "A line an earlier start wrote" still holds, since a retry carries no ask.

### proposing-stages: Each ask of a stage that proposes holds Boom's last log entry

- `Engine::boom_entry` returns none for a stage that proposes nothing, or for a binding with no claims profile. Otherwise it reads the claim store's `sends` after the position that the drive's notes keep, else after entry 0, and gives `BoomEntry::Read { entry: last }` or `BoomEntry::Unread { reason }`. `claim` reads it before its write, and a resume does not read it again. `entered` and `carried_count` hold it on the count, and `ask_now` holds it on the answer's ask.
- Scenario: "each ask of a stage that proposes holds Boom's last log entry" (`proposing_stages.rs`) asserts:
  - entry 40 on draft's count and last ask, from one read `sends <drive> 0`;
  - entry 44 on the last ask after the answer;
  - "the store cannot be opened" on the count when the read cannot run;
  - for gather, no entry on its count or its ask, and no read of the sends.

### The held state and the site

- `Ask`, `BoomEntry`, `Counted::boom`, `StartHeld::{boom, asked, last_ask}` and `AnswerClaim::ask` (`crates/flume-seams/src/held.rs`) are each `serde(default, skip_serializing_if = "Option::is_none")`. `a_start_written_before_counts_from_itself` and `a_held_state` cover reading a document written before this change, and the round trip.
- `site/src/content/docs/guides/kinds.mdx` (the deliverables table and the paragraphs after it) and `site/src/content/docs/guides/claude-code.mdx` (the stop check) say what tasks 2.8 and 3.4 ask. `site:build` passed.

## Notes

- The Boom claims that the design cites stand. Among them are `a-deliverable-counts-only-when-made-since-its-stages-last-ask@80bd5dcebac4` and `after-an-answer-a-stage-owes-new-work-traced-to-its-start@94b8aeac5f13`. These lines still cite the claim's earlier name, `a-deliverable-counts-only-when-made-since-its-stage-started`. The first three are in files this change touched; the others are in files it did not:
  - `crates/flume-core/src/reading.rs:2`
  - `crates/flume-core/src/start.rs:1015` and `:1282`
  - `crates/flume-core/src/answer.rs:521`
  - `crates/flume-core/src/end.rs:585`
  - `crates/flume-fakes/src/git.rs:23`
  - `crates/flume-conformance/src/seams/history.rs:3`
  - `crates/flume-conformance/src/engine/kept_branches.rs:237`
  - `openspec/specs/command-stages/spec.md:83`

  No task asks for these to change, and this report does not hold them against the work.
