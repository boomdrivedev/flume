## ADDED Requirements

### Requirement: flume host owns the children of its cores

Before it serves, `flume host` SHALL own the children of flume's state
folder: it ends each leftover group whose owner ended, runs at most
512 children at one time, the bound of its blocking pool, and ends each
child with its stop. Each core that it builds SHALL run its git through
these children
(`a-resident-ends-its-leftover-worker-groups-when-it-starts`,
`workers-end-with-their-owner`).

#### Scenario: flume host's git

- **WHEN** the unit test `flume_hosts_cores_run_git_through_its_children` owns flume host's children in weir-resident's kit, and a core built as flume host builds it reads a branch at origin from a remote whose `upload-pack` waits on the test
- **THEN** the children's count is 1 while the `upload-pack` waits, and the state folder's record names the test's process, and once the test lets it go, the count is 0 and the folder holds no record

#### Scenario: A leftover group

- **WHEN** the unit test `flume_host_ends_a_leftover_group_when_it_starts` writes a record in the kit's `children/` for a `sleep 600` that leads its own group, naming an owner that ended, and owns flume host's children
- **THEN** the `sleep` no longer runs and its record is gone

### Requirement: Every other command runs its git through a child call of its own

A command, a hook and `flume mcp` SHALL each build their core over a
child call on flume's state folder, which they make where it does not
stand. Each git process that they start SHALL run in a group of its
own, with a record that names the command's process
(`each-process-a-tool-starts-goes-through-weir-residents-child-call`).

#### Scenario: A command's git

- **WHEN** the unit test `a_commands_core_runs_git_through_its_child_call` builds a command's core with a scratch state folder that does not stand, and the core reads a branch at origin from a remote whose `upload-pack` waits on the test
- **THEN** the state folder stands, and its `children/` holds one record, which names the test's process, while the `upload-pack` waits, and none once the test lets it go
