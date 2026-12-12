## ADDED Requirements

### Requirement: Each git call goes through the child call

Each git process that flume starts SHALL run through the child call of
the flume process that starts it: in a process group of its own, with
its record under `children/` of flume's state folder while it runs. The
record SHALL be removed once the group has ended
(`each-process-a-tool-starts-goes-through-weir-residents-child-call`,
`workers-end-with-their-owner`).

#### Scenario: A git call's group and record

- **WHEN** the unit test `a_git_call_runs_in_its_own_group_with_its_record` reads a branch at origin through a child call on a scratch state folder, from a remote whose `upload-pack` waits on the test, and reads the folder while it waits
- **THEN** the folder holds one record, which names the test's process and the word `git`, the git process leads a process group of its own, and once the test lets the `upload-pack` go, the read gives the remote's head and the folder holds no record

### Requirement: A call to a remote stops at the family's limit

A `git fetch` and a `git ls-remote` that flume runs SHALL each run for
weir-bounded's `TRY_FOR`, 30 seconds, at most. Past it, the call's whole
process group SHALL be ended, and the read SHALL be refused with words
that name the call, the remote and the limit. A git call that reaches
no remote SHALL take no limit
(`weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote`).

#### Scenario: The limit of each call

- **WHEN** the unit test `only_a_call_to_a_remote_has_a_limit` reads a branch's head, a branch at origin that the remote lacks, the repository's remotes and its default branch through a child call that records each call
- **THEN** the `git fetch` and the `git ls-remote` each have the limit `TRY_FOR`, and every other call has no limit

#### Scenario: A remote that does not answer

- **WHEN** the unit test `a_fetch_past_its_limit_is_ended_whole` reads a branch at origin with a limit of 1 second, from a remote whose `upload-pack` sleeps 600 seconds
- **THEN** the read is refused with words that name the fetch, `origin` and `1s`, and no process of the call's group runs once the read is refused
