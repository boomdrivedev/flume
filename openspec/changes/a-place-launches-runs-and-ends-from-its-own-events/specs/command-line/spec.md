## MODIFIED Requirements

### Requirement: flume host answers a read ask

flume host's socket SHALL take `{"ask":"read"}`, bring the store into line, answer one `{"document": {"store": <id>, "places": [...]}}` line with the store's id and its places, and close the connection. Where its store is not open, it SHALL answer one `error` line naming why, and SHALL still answer status (`reads-go-through-the-resident`, `flume-host-serves-status-and-its-subscription-on-its-socket`). A read that names a place SHALL answer that place's facts alone, read from the store's tables with no run of the lead first.

#### Scenario: A read

- **WHEN** the unit test `a_read_gives_the_stores_document` asks `read` of flume host's socket, served in the kit over a store that holds one place
- **THEN** it reads one document line with the store's id and that place, and the connection closes

#### Scenario: A store that is not open

- **WHEN** flume host runs while another process holds its store's folder, and `flume store --json` is asked
- **THEN** the answer is a refusal naming the store's folder, and status still answers

#### Scenario: A read of one place

- **WHEN** the unit test `a_read_of_a_place_gives_its_facts_alone` asks `read` naming a place of flume host's socket, served in the kit over a store that holds two places, and then names an id the store does not hold
- **THEN** the first answer holds that place alone, the second holds none, and the lead ran no run for either

## ADDED Requirements

### Requirement: flume host answers a commit ask

flume host's socket SHALL take `{"ask":"commit","events":[...]}`, each event as `{"name": "v1.<Name>", "args": {...}}`, commit them through its open store in one batch, answer one `{"committed": <n>}` line with the number of events the store took, and close the connection. Where the store refuses them, or is not open, it SHALL answer one `error` line naming why, and SHALL commit nothing (`each-command-of-flume-asks-flume-host`).

#### Scenario: A commit

- **WHEN** the unit test `a_commit_ask_commits_through_the_open_store` asks `commit` of flume host's socket with one place's `PlaceLaunched`, served in the kit over an open store, and asks the same again
- **THEN** the first answer is `{"committed": 1}`, the second `{"committed": 0}`, and the store holds the place once

#### Scenario: A commit the store refuses

- **WHEN** the unit test `a_refused_commit_ask_commits_nothing` asks `commit` with a `PlaceEnded` of a place the store does not hold
- **THEN** the answer is one `error` line naming the place, and the store holds nothing of it

### Requirement: Every process reaches flume's store through flume host

Each process of flume's but flume host SHALL read a place's launch and end, and commit a place's events, through flume host's `read` and `commit` asks. flume host SHALL read and commit through its open store, and while its store is not open, its reads and commits SHALL be refused, naming why.

#### Scenario: A launch and a drop through flume host

- **WHEN** the end-to-end test `a_place_launches_and_ends_from_its_own_events` launches a place on a scratch host whose flume host the kit serves, drops it, and asks `flume store --json`
- **THEN** the store gives the place with its launch's name, kind, branch and base and its end `dropped`, and the place's document held no name, branch or base while it stood
