## MODIFIED Requirements

### Requirement: Each git call goes through the child call

Each git process that flume starts SHALL run through the child call of
the flume process that starts it: in a process group of its own, with
its record under `children/` of flume's state folder while it runs. The
record SHALL be removed once the group has ended
(`each-process-a-tool-starts-goes-through-weir-residents-child-call`,
`workers-end-with-their-owner`).

#### Scenario: A git call's group and record

- **WHEN** the unit test `a_git_call_runs_in_its_own_group_with_its_record` makes the git fetcher's fetch for a launch through a child call on a scratch state folder, from a remote whose `upload-pack` waits on the test, and reads the folder while it waits
- **THEN** the folder holds one record, which names the test's process and the word `git`, the git process leads a process group of its own, and once the test lets the `upload-pack` go, the launch's head gives the remote's head and the folder holds no record

### Requirement: A call to a remote stops at the family's limit

The `git fetch` that the git fetcher runs SHALL run for
weir-bounded's `TRY_FOR`, 30 seconds, at most. Past it, the call's
whole process group SHALL be ended, and the head or the record SHALL
be refused with words that name the call, the remote and the limit. A
git call that reaches no remote SHALL take no limit, and flume SHALL
run no `git ls-remote`
(`weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote`).

#### Scenario: The limit of each call

- **WHEN** the unit test `only_a_call_to_a_remote_has_a_limit` reads a launch's head of a branch that the remote lacks through the git fetcher, and prunes the repository's worktrees, through a child call that records each call
- **THEN** the one `git fetch` has the limit `TRY_FOR`, no `git ls-remote` was called, and every other call has no limit

#### Scenario: A remote that does not answer

- **WHEN** the unit test `a_fetch_past_its_limit_is_ended_whole` reads a launch's head through the git fetcher with a limit of 1 second, from a remote whose `upload-pack` sleeps 600 seconds
- **THEN** the head is refused with words that name the fetch, `origin` and `1s`, and no process of the call's group runs once the head is refused

## REMOVED Requirements

### Requirement: A branch read at origin through git

**Reason**: The history makes no call to a remote. The head of a branch at `origin` for an act is the host's fetcher's, which reads it through sluice host's refresh, or through the git fetcher's one fetch at a launch (`sluice-host-alone-fetches-and-only-when-an-act-asks`, point 10).
**Migration**: fetcher-profile's "The sluice fetcher reads a head through sluice host's refresh" and "The git fetcher fetches at a launch alone" hold the read, with no `git ls-remote`.

### Requirement: A launch's fetch records the default branch through git

**Reason**: A launch records the default branch its copy lacks through the host's fetcher, and the history makes no call to a remote.
**Migration**: fetcher-profile's "The sluice fetcher records a default branch through sluice host" and "The git fetcher records the default branch with its one fetch" hold the record.

### Requirement: The record's fetch stops at the family's limit

**Reason**: The record's fetch is the git fetcher's one fetch, whose limit "A call to a remote stops at the family's limit" holds.
**Migration**: The unit tests `only_a_call_to_a_remote_has_a_limit` and `a_fetch_past_its_limit_is_ended_whole` hold the git fetcher's fetch to `TRY_FOR`.
