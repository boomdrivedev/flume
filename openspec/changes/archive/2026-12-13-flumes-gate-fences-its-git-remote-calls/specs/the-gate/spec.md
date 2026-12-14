## MODIFIED Requirements

### Requirement: Three layers, the gate and CI

The checks SHALL be tagged `check-fast`, `check-tools` or `check-live`,
and each format, lint, typecheck, schema-generated, fence and calls task
`check-static` beside its layer's tag. `.config/sluice.toml` SHALL
require `#check-static` alone of every branch, under the sandboxed
executor, so the one test a gate runs is the count of the calls to a
remote. CI SHALL run `:#check-fast` on Linux and macOS in the devenv
shell (`a-host-fetches-only-for-an-act-even-under-load`; core.21,
core.22).

#### Scenario: The layers each task is in

- **WHEN** `root:layers` reads every project's tasks
- **THEN** every task carries exactly one of the three layer tags, or none with a comment saying why the gate cannot run it
- **AND** each task named `format`, `lint`, `typecheck`, `schema-generated`, `fence` or `calls` carries `check-static` beside a layer tag, and no other task carries it

#### Scenario: flume's policy

- **WHEN** `root:layers` reads `.config/sluice.toml`
- **THEN** `[branches."bolt/*"]` and `[branches.main]` each require `#check-static` and nothing else

## ADDED Requirements

### Requirement: The gate fences the files that run git's calls to a remote

The task `root:fence`, tagged `check-static` beside `check-fast`, SHALL
prove each rule of `.config/ast-grep/rules/git-remote-calls.yml` by its
cases, then fail, naming the file and the line, where a file the rules
do not list runs git's `fetch`, `ls-remote`, `pull` or `remote update`.
The rules SHALL list `crates/flume/src/git.rs` and
`crates/flume/tests/common/mod.rs` alone
(`a-host-fetches-only-for-an-act-even-under-load`).

#### Scenario: The tree as it is

- **WHEN** `root:fence` runs over the tree
- **THEN** each rule's cases pass, and the scan finds no call outside the files the rules list

#### Scenario: A call outside the fence

- **WHEN** a Rust file outside the list builds git's arguments as `["fetch", "origin"]`, or a shell script runs `git -C x pull`
- **THEN** `root:fence` fails, naming each file and line

#### Scenario: A rule with no case

- **WHEN** a rule has no cases, or a case names no rule
- **THEN** `root:fence` fails, naming the rules and the rules whose cases passed

### Requirement: Each test's git reaches only the remotes the tests make

Every git a test runs, flume's own among them, SHALL read the fence of
`tests/git-fence.gitconfig` as its global configuration: it SHALL reach
a repository under the tests' folder, by its path or by `file://`, and a
server on the loopback, and SHALL fail before it reaches any other
remote. The Rust tests' folder SHALL be the system's temporary folder,
and a shell test's its own scratch folder
(`a-host-fetches-only-for-an-act-even-under-load`).

#### Scenario: A remote the test made

- **WHEN** a test's git lists a bare repository the test made, by its path and by `file://`
- **THEN** it reaches it

#### Scenario: A remote no test made

- **WHEN** a test's git lists GitHub by https and by ssh, an http address off the loopback, this checkout by its path and by `file://`, or a path that climbs with `..`
- **THEN** git refuses each, naming a transport not allowed
- **AND** flume's own fetch of a branch from GitHub, run in the test's process, is refused alike
