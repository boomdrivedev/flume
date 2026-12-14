## MODIFIED Requirements

### Requirement: The gate counts the calls to a remote

The tasks `conformance:calls` and `flume:calls` SHALL run the count of
the calls to a remote under load, over the fakes on the fake host's
clock and over real git with an `origin` that counts each
`upload-pack`, each in `target/calls`, each tagged `check-static`
beside `check-fast`. The count SHALL hold the reads, which ask the
host's fetcher nothing, and the acts, each of which asks it once
(`a-host-fetches-only-for-an-act-even-under-load`).

#### Scenario: The counts in the gate

- **WHEN** `moon run :#check-static` runs
- **THEN** it runs `conformance:calls` and `flume:calls`, and each passes: the reads with a count of 0, each act with one ask of the fetcher, the sluice fetcher with no call to `origin`, and the git fetcher with one call for the launches within one floor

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
- **AND** flume's own fetch of GitHub, run in the test's process, is refused alike
