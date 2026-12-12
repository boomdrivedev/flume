# Design

## Context

An agent stops short saying whether it needs an answer or found work, and may name the role its words are for (`an-agent-stops-short-only-through-flume-with-its-starts-secret`). A stop-short that needs an answer keeps its stage waiting on one answer, its agent kept open for it (`a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open`, `an-agent-that-needs-an-answer-is-kept-open-for-a-time`). In change@7, as in change@6, found work at apply goes back to propose and found work at verify goes back to apply, each with no answer, as its `kind.toml` says.

change@7's prompts give the way to stop short that flume fills for every stage (`each-prompt-gives-its-agent-the-one-way-to-stop-short`), and say nothing more of which stop-short a question is. The design's ruling is `a-question-for-the-caller-needs-an-answer-and-found-work-is-what-a-stage-before-settles`, proposed in Boom.

## Goals / Non-Goals

**Goals:** change@7's apply and verify prompts tell their agent to ask a question only its caller can settle by a stop-short that needs an answer, and keep found work for what the stage it goes back to settles itself.

**Non-Goals:** change@6's prompts, which are released and keep their content (`a-kinds-content-matches-its-locks-hash-at-each-launch`); status's words for a found-work end, which the fix `a-change-asks-its-caller-by-a-stop-that-needs-an-answer` lands on main; fix@2's and chore@2's code prompts, whose one stage has none before it, so their found work waits on an answer.

## Decisions

### 1. One paragraph after the way to stop short

apply's and verify's prompts each give, after their way to stop short, one paragraph: a question only the caller can settle, a design choice, a ruling or a fact outside the repository, needs an answer, so the agent stops short with it as needing an answer and never as found work; the place then waits on its answer with the agent kept open; and found work goes back to the stage before with no answer, so the agent stops short having found work only for what that stage settles itself. apply names propose and verify names apply, as the kind's transitions do. The paragraph is the same in both prompts but for that stage's name.

The path not taken: a change to the way to stop short that flume fills for every stage. Its words are the agent profile's and every kind's, and they already say found work is work a stage before must do again. The fault is a change's stage with a stage before it, whose agent took a question for work.

### 2. propose keeps its prompt

propose has no stage before it, and its found work runs propose again; a question its agent cannot settle already reaches no stage that settles it but its own. Its prompt keeps the way to stop short alone, as fix@2's and chore@2's code prompts do.

## Risks

- A prompt grows by one paragraph each. The words are the claim's, in the prompts' own form, and name no tool but `flume needs`, which the way to stop short already names.
