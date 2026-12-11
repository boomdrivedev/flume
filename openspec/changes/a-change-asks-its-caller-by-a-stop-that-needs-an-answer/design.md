# Design

## Context

An agent stops short saying whether it needs an answer or found work, and may name the role its words are for (`an-agent-stops-short-only-through-flume-with-its-starts-secret`). A stop-short that needs an answer keeps its stage waiting on one answer, its agent kept open for it (`a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open`, `an-agent-that-needs-an-answer-is-kept-open-for-a-time`). In a statechart kind, `chart.rs` ends a stage `sent-back` on found work within its bound and leaves it `working` on a stop-short that needs an answer, so change@6's apply waits on such a stop-short and goes back to propose on found work, as its `kind.toml` says. Its verify goes back to apply.

change@6's prompts give the way to stop short that flume fills for every stage (`each-prompt-gives-its-agent-the-one-way-to-stop-short`), which says when each applies, and say nothing more of which a question is. Its apply agents read a design question as work a stage before must do, and asked their caller with `--found`.

Four places word the role a stop-short named, each matching the stop-short's kind on its own: a stage's line and a stall's words in `print.rs`, a waiting place's line in the inbox in `print.rs`, and `session_words` in `wait.rs`. Each says `asking <role>`, whatever the stop-short says.

## Decisions

### 1. The prompts name the stage found work goes back to

apply's and verify's prompts each give, after their way to stop short, one paragraph: a question only the caller can settle, a design choice, a ruling or a fact outside the repository, is a stop-short that needs an answer, never found work; the place waits on it with the agent kept open; and found work is only for what the stage it goes back to settles itself. apply names propose and verify names apply, as the kind's transitions do. The paragraph rests on the claim this change proposes, `a-question-for-the-caller-needs-an-answer-and-found-work-is-what-a-stage-before-settles`.

The path not taken: a change to the way to stop short that flume fills for every stage. Its words are the agent profile's and every kind's, and they already say found work is work a stage before must do again. The fault is a change's stage that has one stage before it, whose agent took a question for work.

### 2. One function words the role

`to_role(needs, role)` in `answer.rs` gives `handed to <role>` for a stop-short that found work and `asking <role>` otherwise, a stop-short written before with no `needs` reading as needing an answer, as each place reads it today. The four places call it. The JSON form keeps `addressee` and `needs` as they are, since a reader of it reads both.

The path not taken: wording by whether the place waits on an answer to the stop-short. Found work from a stage with none before it, fix@2's and chore@2's code, or past a kind's bound, waits on an answer. Its waiting line already says the place waits on its caller, and the stop-short's own line says what the agent said. Wording by the wait would need the stage's line to read the place's waiting move, which it does not hold.

### 3. The other kinds

fix@2's and chore@2's code prompts hold the way to stop short and no words of their own on found work, so no prompt of theirs steers a question into found work. Their found work waits on an answer, and status words its role as handed to, by Decision 2. The prompts change at change@6, the version a bare change launches, and change@1 to change@5 keep theirs. flume ships no plan kind.

## Risks

- A found-work end that waits on an answer reads `handed to <role>` beside a waiting line that names its caller. The role still holds the words, and the waiting line says what the place waits on.
- The bolt `a-piece-runs-only-its-own-checks` edits change@6's verify words. Its landing merges into this branch's verify paragraph by keeping both changes' words.
