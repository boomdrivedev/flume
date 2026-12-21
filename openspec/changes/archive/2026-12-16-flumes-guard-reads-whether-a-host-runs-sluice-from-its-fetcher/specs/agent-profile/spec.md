## RENAMED Requirements

- FROM: `### Requirement: The guard refuses a call to a remote where the merge queue keeps the copy`
- TO: `### Requirement: The guard refuses a call to a remote where the host's fetcher is sluice`

- FROM: `### Requirement: A call to a remote goes where no merge queue keeps the copy`
- TO: `### Requirement: A call to a remote goes where flume fetches for itself`

## MODIFIED Requirements

### Requirement: The guard refuses a call to a remote where the host's fetcher is sluice

The PreToolUse hook SHALL refuse a shell command that runs `git fetch`, `git pull`, `git ls-remote` or `git remote update`, wherever the line runs it, where the host's managed configuration names sluice as the host's fetcher, whatever the place's binding names, and record the refusal. It SHALL read that fact from the host's fetcher that reads each act's base. Status SHALL list it among the place's refused acts (`flume-reads-whether-a-host-runs-sluice-from-one-fact`).

#### Scenario: An agent fetches

- **WHEN** the hooks test `an_agent_tries_to_fetch` runs the PreToolUse hook for a fix's agent over the fakes, whose fake fetcher names the refresh `fetcher-refresh` and whose merge queue names the refresh `queue-refresh`, with `git fetch origin main`
- **THEN** it refuses the command, status lists `git fetch` under the place's `refused_acts`, and the place is still at its code stage

#### Scenario: A merge queue that names no refresh

- **WHEN** the hooks test `a_fetch_is_refused_where_the_merge_queue_names_no_refresh` runs the PreToolUse hook for a fix's agent with `git fetch origin main`, the fake merge queue set to keep no copy and the fake fetcher naming `fetcher-refresh`
- **THEN** it refuses the command, and status lists `git fetch` under the place's `refused_acts`

#### Scenario: The core reads the host's fetcher

- **WHEN** the hooks test `the_core_answers_what_keeps_a_places_copy` asks the core what keeps a fix's place's copy as it was launched, then for a place that does not stand, then with the fake merge queue set to keep no copy, then with the fake fetcher set to fetch for flume itself
- **THEN** the answers are kept with `queue-refresh` and the merge queue's copy of `origin` aged at the host's clock; kept with `fetcher-refresh` and copies that could not be read, naming that no such place stands; kept with `fetcher-refresh` and the fake fetcher's copies; and not kept

#### Scenario: Each call to a remote wherever a line runs it

- **WHEN** the unit test `calls_to_a_remote_are_found_wherever_a_line_runs_them` reads `git fetch`, `git -C ../x -c a.b=c fetch --all`, `git pull --rebase`, `git ls-remote --symref origin HEAD`, `git remote update`, `git remote -v update origin`, `cd x && git fetch`, `devenv shell -- git pull`, `timeout 30 git ls-remote origin`, `bash -c 'git fetch && git merge FETCH_HEAD'` and `echo $(git ls-remote origin)`
- **THEN** each names its act: `git fetch`, `git pull`, `git ls-remote` or `git remote update`

#### Scenario: A mention or a read of the copy is no call to a remote

- **WHEN** the unit test `no_mention_or_read_of_the_copy_is_a_call_to_a_remote` reads `git merge origin/main`, `git log origin/main`, `git remote -v`, `git remote add mirror ../m`, `echo 'git fetch'`, `grep -n "git pull" README.md`, `git help fetch`, `git log --grep fetch`, `git commit -m 'fetch the base'` and `sluice refresh main`
- **THEN** it names no act for any of them

### Requirement: A refusal of a call to a remote names the refresh and the copy's age

The words of a refused call to a remote SHALL name the act, say that the host's fetcher alone calls the remote, and name the refresh and each copy of the place's repository as `flume status` prints it: the place's merge queue's refresh and copies where its merge queue names a refresh, else the host's fetcher's. Where the copies could not be read, the words SHALL say so, with why, and still name the refresh.

#### Scenario: The refusal's words

- **WHEN** `an_agent_tries_to_fetch` reads the refusal, the fake merge queue keeping the copy of `origin` last fetched at a time it gives
- **THEN** the words name `git fetch`, `queue-refresh`, and `copy of origin: fetched` with that time, and do not name `fetcher-refresh`

#### Scenario: The host's fetcher's refresh

- **WHEN** `a_fetch_is_refused_where_the_merge_queue_names_no_refresh` reads the refusal, the fake fetcher keeping the copy of `origin` last fetched at a time it gives
- **THEN** the words name `git fetch`, `fetcher-refresh`, and `copy of origin: fetched` with that time

#### Scenario: Copies that could not be read

- **WHEN** the hooks test `a_refusal_names_copies_that_could_not_be_read` runs the PreToolUse hook with `git pull` for a fix's agent, the fake merge queue's copies set to could not be read with its words
- **THEN** it refuses the command, its words name `git pull`, `queue-refresh` and the fake's words, and status lists `git pull`

### Requirement: A call to a remote goes where flume fetches for itself

The PreToolUse hook SHALL let a call to a remote go, and record nothing, where the host's managed configuration names `git` as the host's fetcher or names none, whatever the place's merge queue names; and where flume's core cannot be built, or was built with no host's fetcher (`flume-reads-whether-a-host-runs-sluice-from-one-fact`).

#### Scenario: A host whose fetcher is flume's own

- **WHEN** the hooks test `a_fetch_goes_where_flume_fetches_for_itself` runs the PreToolUse hook for a fix's agent with `git fetch origin main`, the fake fetcher set to fetch for flume itself and the fake merge queue naming `queue-refresh`
- **THEN** it allows the command, and status lists no refused act

#### Scenario: A merge queue that keeps no copy

- **WHEN** `a_fetch_goes_where_flume_fetches_for_itself` then sets the fake merge queue to keep no copy and runs `git fetch origin main` again, the fake fetcher still set to fetch for flume itself
- **THEN** it allows the command, and status lists no refused act
