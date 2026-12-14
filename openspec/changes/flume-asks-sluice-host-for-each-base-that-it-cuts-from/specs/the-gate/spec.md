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
