## MODIFIED Requirements

### Requirement: The stop check, the guard and on-quiet through hooks

The profile SHALL offer send-back, the guard and on-quiet through hooks
(108, 110, 112, 115, 116, 121, C.4). The Stop hook SHALL block a stop
with the core's stop-check words. When it lets the agent stop, it SHALL
ask `flume host` to settle the place, and it SHALL start no process
(nothing-detached). The PreToolUse hook SHALL refuse a shell command
that submits, merges or pushes the place's branch, and record the
refusal. It SHALL never refuse `git merge` into the place's branch.

#### Scenario: An agent that would stop with nothing made

- **WHEN** the Stop hook runs for a code stage's agent with no commit since its start
- **THEN** it blocks the stop with words naming commits and `flume needs` (S24)

#### Scenario: An agent tries to push

- **WHEN** the PreToolUse hook gets `git add -A && git push origin HEAD`
- **THEN** it refuses the command, and status lists the refused act (S25)

#### Scenario: An agent merges the base for a conflict

- **WHEN** the hooks test `an_agent_merges_the_base_for_a_conflict` runs the PreToolUse hook for a fix's agent with `git merge 4f2a9c1`, the revision the merge queue tested against, which the host's clone holds
- **THEN** it allows the command and records no refusal (112)

#### Scenario: A conversation's agent stops

- **WHEN** the Stop hook runs for a conversation's agent
- **THEN** it lets it stop and blocks nothing (109)

#### Scenario: The stop's settle is flume host's

- **WHEN** the Stop hook lets a code stage's agent stop with its deliverable made, and `flume host` runs
- **THEN** no process that the hook started runs when the hook ends, and flume host settles the place: the next stage starts

#### Scenario: No flume host answers

- **WHEN** the Stop hook lets an agent stop, and nothing answers on flume host's socket
- **THEN** the hook lets the stop through, starts no process and settles nothing

## ADDED Requirements

### Requirement: The guard refuses a call to a remote where the merge queue keeps the copy

The PreToolUse hook SHALL refuse a shell command that runs `git fetch`, `git pull`, `git ls-remote` or `git remote update`, wherever the line runs it, where the place's merge queue names a refresh, and record the refusal. Status SHALL list it among the place's refused acts (`an-agent-in-a-place-calls-no-git-remote-where-sluice-runs`).

#### Scenario: An agent fetches

- **WHEN** the hooks test `an_agent_tries_to_fetch` runs the PreToolUse hook for a fix's agent over the fakes, whose merge queue names the refresh `queue-refresh`, with `git fetch origin main`
- **THEN** it refuses the command, status lists `git fetch` under the place's `refused_acts`, and the place is still at its code stage

#### Scenario: Each call to a remote wherever a line runs it

- **WHEN** the unit test `calls_to_a_remote_are_found_wherever_a_line_runs_them` reads `git fetch`, `git -C ../x -c a.b=c fetch --all`, `git pull --rebase`, `git ls-remote --symref origin HEAD`, `git remote update`, `git remote -v update origin`, `cd x && git fetch`, `devenv shell -- git pull`, `timeout 30 git ls-remote origin`, `bash -c 'git fetch && git merge FETCH_HEAD'` and `echo $(git ls-remote origin)`
- **THEN** each names its act: `git fetch`, `git pull`, `git ls-remote` or `git remote update`

#### Scenario: A mention or a read of the copy is no call to a remote

- **WHEN** the unit test `no_mention_or_read_of_the_copy_is_a_call_to_a_remote` reads `git merge origin/main`, `git log origin/main`, `git remote -v`, `git remote add mirror ../m`, `echo 'git fetch'`, `grep -n "git pull" README.md`, `git help fetch`, `git log --grep fetch`, `git commit -m 'fetch the base'` and `sluice refresh main`
- **THEN** it names no act for any of them

### Requirement: A refusal of a call to a remote names the refresh and the copy's age

The words of a refused call to a remote SHALL name the act, the merge queue's refresh, the command that brings the host's copy up, and each copy of the place's repository as `flume status` prints it: its remote, how long ago its last answered fetch began and when, or that none was, and a refusal that stands. Where the copies could not be read, the words SHALL say so, with why, and still name the refresh.

#### Scenario: The refusal's words

- **WHEN** `an_agent_tries_to_fetch` reads the refusal, the fake merge queue keeping the copy of `origin` last fetched at a time it gives
- **THEN** the words name `git fetch`, `queue-refresh`, and `copy of origin: fetched` with that time

#### Scenario: Copies that could not be read

- **WHEN** the hooks test `a_refusal_names_copies_that_could_not_be_read` runs the PreToolUse hook with `git pull` for a fix's agent, the fake merge queue's copies set to could not be read with its words
- **THEN** it refuses the command, its words name `git pull`, `queue-refresh` and the fake's words, and status lists `git pull`

### Requirement: A call to a remote goes where no merge queue keeps the copy

The PreToolUse hook SHALL let a call to a remote go, and record nothing, where the place's merge queue names no refresh, where its binding names no merge queue, or where flume cannot read the place's binding: the guard refuses a call to a remote only where it can name the refresh.

#### Scenario: A merge queue that keeps no copy

- **WHEN** the hooks test `a_fetch_goes_where_no_merge_queue_keeps_the_copy` runs the PreToolUse hook for a fix's agent with `git fetch origin main`, the fake merge queue set to keep no copy
- **THEN** it allows the command, and status lists no refused act

### Requirement: The guard of a call to a remote acts only in a place's own session

The PreToolUse hook SHALL refuse a call to a remote only in a session whose start names the place's branch, as it refuses a push. In a standing role's session, whose place has no branch, and in a session flume did not start, it SHALL refuse no call to a remote and record nothing.

#### Scenario: A standing role's fetch

- **WHEN** the unit test `a_start_with_no_branch_is_not_guarded` runs the PreToolUse hook for a start of flume's whose environment names no branch, with `git fetch origin` and with `git pull`
- **THEN** it allows each, and records no refusal
