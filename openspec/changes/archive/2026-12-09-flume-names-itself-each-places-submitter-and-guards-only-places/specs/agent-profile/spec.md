# Spec Delta

## ADDED Requirements

### Requirement: The guard acts only in a place's own session

The PreToolUse hook SHALL refuse a submit, merge or push only in a session whose start names the place's branch, which the agent's command names only for a place that has a branch. In a standing role's session, whose place has no branch, and in a session flume did not start, it SHALL refuse nothing and record nothing. The merge queue, not the guard, keeps a place's agent from submitting (`a-worktree-names-its-one-submitter`).

#### Scenario: A standing role's push and submit

- **WHEN** the unit test `a_start_with_no_branch_is_not_guarded` runs the PreToolUse hook for a start of flume's whose environment names no branch, with `git push origin HEAD` and then with `sluice submit main --no-wait`
- **THEN** it allows each, and records no refusal

#### Scenario: The command names the branch only where the place has one

- **WHEN** the unit test `the_command_names_the_places_branch_only_where_it_has_one` builds the agent's command for a fix on `fix/one` and for a standing role's place, which has no branch
- **THEN** the first command's environment names `FLUME_BRANCH` as `fix/one`, and the second names no `FLUME_BRANCH`

#### Scenario: A place's agent is still guarded

- **WHEN** the hooks test `an_agent_tries_to_push` runs the PreToolUse hook for a fix's agent with `git add -A && git push origin HEAD`
- **THEN** it refuses the command, and status lists the refused act
