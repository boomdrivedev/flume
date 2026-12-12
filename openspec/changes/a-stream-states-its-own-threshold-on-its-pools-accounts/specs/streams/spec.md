## ADDED Requirements

### Requirement: A stream states a threshold on its pool's accounts

`[streams.<stream>]` SHALL take `threshold`, a whole percent from 1 to
100 of any window of an account of the stream's pool, none where it
gives none, any other value refusing the configuration naming the key.
It SHALL be the managed layer's alone, a local layer setting it not
taken. A stream whose agents run under no account SHALL hold nothing by
it (`a-stream-may-hold-its-own-threshold-below-its-pools`,
`the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it`).

#### Scenario: The values a threshold takes

- **WHEN** `[streams.vpp]` gives `threshold = 1`, then `threshold = 60`, then `threshold = 100`, and `[streams.willdan]` gives none
- **THEN** the host reads `vpp`'s threshold as 1, 60 and 100 in turn, and `willdan`'s as none

#### Scenario: A threshold refused

- **WHEN** `[streams.vpp]` gives `threshold = 0`, `threshold = 101`, `threshold = "60%"` or `threshold = 60.5`
- **THEN** each reading of the configuration is refused naming `[streams.vpp] threshold` and that it is not a whole percentage from 1 to 100

#### Scenario: A threshold set locally

- **WHEN** the managed layer gives `[streams.vpp] threshold = 60`, and the local layer gives `[streams.vpp] threshold = 80`
- **THEN** no key of the local layer is taken, `vpp` reads 60 from the managed layer, and status names `streams.vpp.threshold`

#### Scenario: A threshold with no pool

- **WHEN** `[streams.vpp]` gives `threshold = 60`, and neither `vpp` nor the host names a pool
- **THEN** the configuration is read, and every agent of `vpp` starts under no account

### Requirement: Status gives each stream's threshold and the accounts it holds past it

Status SHALL give each stream's threshold, none where it states none,
and each account of its pool whose reading holds it past the stream's
threshold, with the window and until when, in the JSON form and the
person's. An account held past its pool's threshold alone SHALL be
given under its pool and not under the stream
(`a-stream-may-hold-its-own-threshold-below-its-pools`,
`status-reads-each-fact-where-it-lives-and-changes-nothing`).

#### Scenario: A stream's threshold in status

- **WHEN** status is asked of a host whose `vpp` states `threshold = 60` and whose `willdan` states none, both on the pool `willdan` stating a threshold of 90, work-1's fresh reading giving its `five_hour` window 65% used, resetting at 17:00, and work-2's 40% used
- **THEN** the JSON form gives `vpp` its `threshold` 60 and its `past` holding work-1 with `five_hour` and 17:00, and gives `willdan` neither; the person's form gives under `vpp` `threshold 60% on the pool willdan` and `work-1 past it in five_hour until <its reset>`; and the pool's work-1 gives no `past its threshold` line
