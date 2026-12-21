# Design

## Context

An agent stops short saying whether it needs an answer or found work, and may name the role its words are for (`an-agent-stops-short-only-through-flume-with-its-starts-secret`). A stop-short that needs an answer keeps its stage waiting on one answer, its agent kept open for it (`a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open`, `an-agent-that-needs-an-answer-is-kept-open-for-a-time`). Found work goes back to the stage the kind names, with no answer. The design's ruling is `a-question-for-the-caller-needs-an-answer-and-found-work-is-what-a-stage-before-settles`.

Four places word the role a stop-short named, each matching the stop-short's kind on its own: a stage's line and a stall's words in `print.rs`, a waiting place's line in the inbox in `print.rs`, and `session_words` in `wait.rs`. Each says `asking <role>`, whatever the stop-short says.

## Goals / Non-Goals

**Goals:** status, the inbox and a session's words give a found-work stop-short's role as handed to it.

**Non-Goals:** the words of a kind's prompts. A released version of flume's own kinds keeps its content (`a-kinds-content-matches-its-locks-hash-at-each-launch`), so change@6's prompts stay as released, and the words for apply and verify belong to the next version of change.

## Decisions

### 1. One function words the role

`to_role(needs, role)` in `answer.rs` gives `handed to <role>` for a stop-short that found work and `asking <role>` otherwise, a stop-short written before with no `needs` reading as needing an answer, as each place reads it today. The four places call it. The JSON form keeps `addressee` and `needs` as they are, since a reader of it reads both.

The path not taken: wording by whether the place waits on an answer to the stop-short. Found work from a stage with none before it, fix@2's and chore@2's code, or past a kind's bound, waits on an answer. Its waiting line already says the place waits on its caller, and the stop-short's own line says what the agent said. Wording by the wait would need the stage's line to read the place's waiting move, which it does not hold.

### 2. The other kinds

fix@2's and chore@2's code prompts hold the way to stop short and no words of their own on found work, so no prompt of theirs steers a question into found work. Their found work waits on an answer, and status words its role as handed to, by Decision 1. flume ships no plan kind.

## Risks

- A found-work end that waits on an answer reads `handed to <role>` beside a waiting line that names its caller. The role still holds the words, and the waiting line says what the place waits on.
