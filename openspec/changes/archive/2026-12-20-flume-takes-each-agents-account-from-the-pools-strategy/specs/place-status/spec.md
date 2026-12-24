# Spec Delta

## MODIFIED Requirements

### Requirement: Status gives a place's stream, intent, account and moves

Status SHALL give a place's stream and intent, each with where it came
from, its current agent's account with whether its conversation or the
strategy chose it, each stage's move between accounts with from, to,
why, when and that the cache was lost, and each start that began
without its settings, naming its variables alone. An earlier version's
stream from its intent, account from an affinity and intent's move
SHALL read as written (56, 143, 145 to 147, 161).

#### Scenario: A stage that moved

- **WHEN** status is asked of a place whose code stage moved from work-1 to work-2 when work-1 was spent
- **THEN** the agent's account reads work-2 from the strategy, and the place's moves give code, work-1, work-2, spent, when, and the cache lost, in the JSON and the person's form (56, 146)

#### Scenario: Two programs of one place

- **WHEN** status is asked of a place whose code started on agent-2 from the strategy while agent-1 was spent, and whose review started on other-1 from the strategy
- **THEN** the place's moves are empty, the review's agent reads other-1 from the strategy, and its line says from the strategy (56, 147, S80)

#### Scenario: An intent that moved for one program

- **WHEN** status is asked of a place whose held state an earlier version wrote, its stream `from` `intent`, its moves holding the intent's move for `agent` from agent-1 to agent-2, spent, and its review's start on other-1 `from` `affinity`
- **THEN** the place's stream reads from `intent`, its moves give the intent's move with the program `agent`, and the person's form reads that the intent moved for `agent` from agent-1 to agent-2; the review's agent reads other-1 from `affinity`, and its line says from the affinity for `other` (56, 147, S80)

#### Scenario: A start without its settings

- **WHEN** status is asked of a place whose code start began without `CLAUDE_CONFIG_DIR`
- **THEN** it names the start and `CLAUDE_CONFIG_DIR` as missing, and no value (56, 161)

### Requirement: Status says a move off an account past its threshold

A move of a stage off an account past its threshold, or of an intent
as an earlier version wrote it, SHALL give `why` `threshold`, with the
window that held the account and when that window resets; a move
recorded before SHALL read with neither (56, 147, 185; core.14).

#### Scenario: A stage's move past a threshold

- **WHEN** a place's code ran on work-1, work-1 is then past its threshold in `5-hour` until 17:00, and code starts again on work-2
- **THEN** the place's moves give code's move from work-1 to work-2 with `why` `threshold`, `window` `5-hour` and `until` 17:00, and the person's form says work-1 was past its threshold in `5-hour` until 17:00 (56, 147, 185)

#### Scenario: The intent's move past a threshold

- **WHEN** a held state that an earlier version wrote holds the intent's move for `agent` from work-1, past its threshold in `5-hour` until 17:00, to work-2
- **THEN** the place's moves give the intent's move for `agent` from work-1 to work-2 with `why` `threshold`, `window` `5-hour` and `until` 17:00, and the person's form says work-1 was past its threshold in `5-hour` until 17:00 (56, 147, 185)

#### Scenario: A move recorded before

- **WHEN** a held state holds a move with `why` `spent` and no `window` or `until`, as an earlier release wrote it
- **THEN** status gives it as written, with no window and no end (56; core.14)

### Requirement: Status gives an account taken for its conversation

Status SHALL give the account of a start that took its lost start's
account for the conversation it carries as from the conversation,
beside the strategy, in the JSON and the person's form (56, 145).

#### Scenario: The conversation's account

- **WHEN** status is asked of a place whose talk start 2 took work-2, the account its lost start 1 ran under, while the strategy would choose work-1
- **THEN** the agent's account reads work-2 from the conversation, and the person's form says it is its conversation's (56, 145, S113)
