# Design

## Context

See proposal.md, Why, for the case of 2026-12-19.

`Engine::facts` and `Engine::delivered` in `crates/flume-core/src/reading.rs` read a stage's deliverable at one head of the place's branch, and read it again where the head moved. Each form reads against `StartHeld::counted()`. That is the `Counted` of the first of the stage's starts since it last delivered, or of the start itself. Its `head` is the branch's head when that start began, or when the stage came to wait for room. Its `at` is when it began, and its `made_from` is how many lines `made.jsonl` held then. `commits` holds where `History::holds_since(head, counted.head)`. No form reads the place's working tree.

An answer to an agent kept open goes through `Engine::answer` in `crates/flume-core/src/open_sessions.rs`. It claims the stop-short with an `AnswerClaim` in one write before anything is typed (`claim_answer`, `crates/flume-core/src/acts.rs`). It then hands the words to the session and records them with `Kept::carry_on`. A take whose command ended is recorded by the settle of the take, `crates/flume-core/src/answer_takes.rs`, through the same `carry_on`. `carry_on` sets the stage `begun` under the same start and raises `answered`. It leaves the count where it was. An answer to an agent hibernated waiting on it goes through `Engine::answer_hibernated` in `crates/flume-core/src/hibernate.rs`. It records the answer on the hibernated start and resumes the stage. A resume takes over its start's number, head, lines and answers (`crates/flume-core/src/start.rs`). `Engine::stop_words` in `crates/flume-core/src/agent_acts.rs` reads the same facts as a settle.

## Goals / Non-Goals

**Goals:**

- A stage's work counts from its last ask: the stage's entry, or the newest answer its start took.
- At each ask, flume writes the branch's head, the time and the lines of `made.jsonl`, and Boom's last log entry for a stage that proposes.
- A `commits` deliverable never counts while a file that git tracks differs from the head.
- The stop check keeps the agent at work until the stage has the work it owes.

**Non-Goals:**

- Counting the versions a stage proposes. That count reads the entry this change writes, and waits on a read of Boom by correlation that no boom release gives yet. It is the next change, `flume-counts-a-steps-boom-versions-by-their-correlation`.
- The `plan` form, which flume reads in no kind today.
- A command stage's run. It takes no answer, and its end reads its exit and its commit (`a-command-stage-runs-one-declared-command-in-place-of-an-agent`).

## Decisions

### 1. The last ask is kept on the start

A new `Ask` in `crates/flume-seams/src/held.rs` holds `at`, `head`, `made_from` and `boom`, Boom's last log entry (decision 5). `Counted` gains `boom` too. `StartHeld` gains `asked: Option<Ask>`, the ask of the newest answer the start took. It is none until the start takes an answer, and in a start written before. `StartHeld::last_ask()` gives `asked`, or else the ask that its `counted()` holds, the stage's entry.

A retry's start, a fix round's start and a repetition's start carry the stage's count as today, and no ask. So a retry still counts what an earlier start of the stage made. An answer given as a retry, once its agent was let go, is a retry's prompt and no ask. `a-deliverable-counts-only-when-made-since-its-stages-last-ask` scopes the answer to the same start, and the term `start` says that an answer goes on in the same start and a retry makes a new one. A resume takes over its start's `asked` with its number, head, lines and answers, since a resume is no retry and goes on with its start (`a-resume-goes-on-with-the-hibernating-stages-own-session`).

The path not taken: the ask kept on the stage, so that a retry after an answered start counts from that answer. A retry's prompt is no ask, and the claim's own list keeps a retry that delivers on an earlier start's commit.

### 2. An answer's ask is read before its words are typed

`claim_answer` reads the ask before its write. The ask is the place's branch head, else its base revision, the host's time, the lines `made.jsonl` holds, and Boom's last log entry for a stage that proposes. It reads one for an answer handed to the agent kept open, and for one that resumes a hibernated stage. `AnswerClaim` gains `ask: Option<Ask>`, written in the claim's one write before any word is typed. An answer that a fresh agent carries writes none.

The write that records the answer sets the start's `asked` to the claim's ask. That write is `Kept::carry_on`, given the ask by `Engine::answer` and by the settle of a take, or the record of `answer_hibernated`. A take written before holds no ask. Its answer records the ask read at the write that records it.

The ask is read before the words reach the agent. So a commit the agent makes once it takes the answer counts, even where it lands before the write that records the answer.

The path not taken: the ask read in the write that records the answer. The agent can commit between its receipt and that write, and that commit would then not count.

### 3. Every form reads from the last ask

`Engine::delivered` reads `start.last_ask()` in place of `start.counted()`, for each form:

| Form | Counts where |
|---|---|
| `commits` | a commit past the ask's head, on a tree that matches the head (decision 4) |
| `change`, `tasks` | the newest commit touching the change's folder is past the ask's head |
| `archived` | a commit past the ask's head |
| `report:<path>` | a write after the ask's time; the report may stand uncommitted |
| `committed:<path>` | a commit past the ask's head touching the path |

`Engine::made_since` and `Engine::unmade` count the lines of `made.jsonl` from the ask's `made_from`. So each thing the stage declares needs a line written since its last ask. The stage's end still carries every line since its count began (`lines_from`), so a line written before the question is carried as written (`a-stage-records-what-it-makes-and-flume-carries-it-as-written`). Every fact is still read at one head, and read again where the head moved.

### 4. A `commits` deliverable needs a tree that matches its head

Once a `commits` deliverable has a commit past its ask's head, `Engine::facts` reads the place through the bound place seam's `read`, in the same pass. The deliverable counts only where that read is live, gives the head the facts were read at, and names no uncommitted file. The git_worktree profile reads it in flume's own process (`flumes-reads-start-no-git-process`). Its `uncommitted` holds each tracked file that differs from the head, staged or not. An untracked file holds nothing, since a report may stand uncommitted. `Facts` gains `changed`, the uncommitted files, and `tree`, why the tree did not count: the place is gone, could not be read, or stands at another head. A settle reads no tree for a stage with no commit past its ask.

Only `commits` reads the tree, as `after-an-answer-a-stage-owes-new-work-traced-to-its-start` names it. The forms of a change and `committed:<path>` read their own facts at the head, as before.

The path not taken: the tree read for every form read from a commit. The claim names the commits deliverable alone.

### 5. Boom's last log entry at each ask of a stage that proposes

Each ask of a stage that proposes holds Boom's last log entry on the place's drive, where the stage's binding names a claims profile. The entry is the `last` of the claim store's `sends`, read after the position the drive's notes keep for that profile, else after entry 0. That read writes nothing (`a-reader-keeps-its-own-position`). The boom profile gives it as the `head` of `boom sends --json`.

`Ask::boom` is `BoomEntry::Read { entry }`, or `BoomEntry::Unread { reason }` with the words of a read that could not run. It is none for a stage that proposes nothing, or a binding with no claims profile. So no other stage reaches the claim store (`a-stage-that-proposes-waits-on-the-persons-round-in-boom`). The entry at a stage's entry is read in `claim`, beside the lines of `made.jsonl`, before the claim's write. Nothing in this change reads the entry.

The path not taken: a claim store call of its own for the log's last entry. boom gives it in the answer of `boom sends` already, and a new call needs a seam method, a fake and a boom read.

### 6. The stop check names the work owed since the last ask

`Engine::stop_words` reads the same facts. So an agent answered in its session, with no commit past the head at its answer, is sent back. Its words name the deliverable as owed since the last ask: "since the stage started" where the last ask is the stage's entry, and "since the answer it took", with the head then, where it is an answer. For `commits` with tracked files changed, the words name each file and say to commit or restore it. Where the tree could not be read, they say why.

## Claims

- `a-deliverable-counts-only-when-made-since-its-stages-last-ask`: decisions 1 to 4 build it.
- `after-an-answer-a-stage-owes-new-work-traced-to-its-start`: decisions 2, 4 and 6. After an answer, the stage owes a commit past the head at the answer, a report written since, or a new stop-short.
- `each-deliverable-is-one-of-seven-forms-read-where-it-lives`: decision 3 reads each of the six forms flume reads today from the last ask. The versions owed and the `plan` form are not built here.
- `the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said`: decision 6.
- `start`: an answer goes on in the same start, and a retry makes a new one (decision 1).
- `a-resume-goes-on-with-the-hibernating-stages-own-session`: a resume is no retry. Decision 1 carries the ask across it, and decision 2 makes an answer that resumes an ask.
- `an-agent-that-needs-an-answer-is-kept-open-for-a-time` and `a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open`: the answer's take is still claimed once, before anything is typed. Decision 2 adds the ask to that one write.
- `flumes-reads-start-no-git-process`: decision 4 reads the tree through the place seam, in flume's own process.
- `a-reader-keeps-its-own-position` and `a-stage-that-proposes-waits-on-the-persons-round-in-boom`: decision 5 reads Boom's last entry through the claim store's `sends`, for a stage that proposes alone.
- `a-stage-records-what-it-makes-and-flume-carries-it-as-written`: decision 3 keeps every line in the end.
- `code-outside-a-profile-names-no-tool` and `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed`: the core reads the tree through the place seam and Boom through the claim store, each the profile its binding names.

The design departs from no claim.

## Risks / Trade-offs

- [A tool rewrites a tracked file in the place, a lock file among them, and holds a `commits` stage] → The stop check names the file, so the agent commits or restores it.
- [Each settle of a running `commits` stage reads the place's status once more] → The read runs in flume's own process, and only once a commit past the ask holds.
- [An answer whose work the agent judges already done still owes a commit or a new stop-short] → That is the claim's rule. The stop check says what is owed and how to stop short.
- [The start after a spent account, or after a lost conversation, is a start of its own and counts from the stage's count, as a retry does] → None in this change: the claims keep a retry's count, so such a start counts what the place made since the stage's entry.
- [Each ask of a stage that proposes runs one more `boom sends`] → A read that could not run delays nothing, and the ask holds its words.
