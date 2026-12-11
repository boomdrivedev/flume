# Design

## Context

A terminal answers an open `Refused { reason }`. The core's `not_opened` then reads the stage never begun and pushes `the terminal did not open <identity>: <reason>` to the place's failures. It writes no stage end. A start that never comes up goes through `never_begun_with` instead, which writes the screen as the stage's end in the same write that reads the stage never begun. The never-begun end that a settle delivers to the place's recipients carries the stage's end as it stands.

A stage's end already carries flume's own words where flume, not an agent, ended the stage: a command stage's failed run writes its words to `StageEnd.words`. Status prints a stage end's words as `saying: <words>` in the stage's line.

## Decisions

### 1. `not_opened` writes the refusal as the stage's end

`not_opened` writes `StageEnd { words: Some(<failure>) }` as the stage's end, in the same write that reads the stage never begun and pushes the failure. The words are the failure's words, so the place's failures and the stage's end agree. A refused start replaces the end of an earlier start of the stage, since the newest start's end is the stage's.

The core change holds for every terminal's refusal and for a start whose files flume could not write. Each one names why the start did not open.

The path not taken: the herdr profile answering `NotComeUp` with its words as the screen. That misreads the refusal as a program that did not come up, and a refusal of another terminal still ends with no words.

### 2. herdr's words name the setting and the reload

The herdr profile's refusal reads: `herdr ran its own shell, <what herdr shows running>, in the pane <id>, not flume's pane shell, so flume typed nothing: set [terminal] shell_mode = "login" in herdr's configuration and run herdr server reload-config`. It cites `a-zsh-pane-shell-starts-as-sh-so-no-global-zshenv-sets-its-path`. Where herdr shows nothing running, the words leave out what ran.

## Claims

The design rests on `a-zsh-pane-shell-starts-as-sh-so-no-global-zshenv-sets-its-path`, `flume-answers-for-an-agent-only-whether-it-may-work-in-the-place`, and the proposed `herdr-types-only-into-flumes-pane-shell`.

## Risks

- A delivered never-begun end now carries words where it carried none before. A recipient that reads the end's words as an agent's stop-short words reads flume's words instead. A failed run's end already does so.
