## MODIFIED Requirements

### Requirement: Each event is checked against its schema before a commit

The profile SHALL hold each event of a commit to its version's JSON Schema, through the check that flume-events gives, before it asks the store, and SHALL refuse the whole commit where one event fails, naming the event and where it fails, and holding no value of the event's (`each-stores-schema-is-closed-json-schema-one-folder-per-version`).

#### Scenario: Words past their limit

- **WHEN** the drive store scenario `an event its schema refuses` commits a place's `PlaceLaunched` and a `QuestionAsked` whose words are longer than its schema allows
- **THEN** the commit is refused, naming `v1.QuestionAsked` and `/words` and holding none of the words, and the store holds no place

## ADDED Requirements

### Requirement: The store opens as the cloud speaks it

The profile SHALL open flume's store of each drive with the store as the cloud speaks it: the spoken versions and the makers that flume-events gives, and its generated check. weir-resident's commit SHALL then refuse the whole commit, before LiveStore takes any event, where an event is past one sync message's size, of a version the cloud does not speak, or names as its maker another than the host that `host.toml` attaches (`a-refused-push-waits-on-its-copy-and-is-shown`).

#### Scenario: A move made by another on an attached drive

- **WHEN** the test `a_move_made_by_another_is_refused_at_the_commit` opens flume's store of a drive through `profiles::drive_store` with a scratch `host.toml` that attaches the drive as the host `hst-21fe31dfa154a261626bf854046fd227`, commits a place's launch and a question of it, and then a `v1.MoveMade` on that question whose `by` names a member
- **THEN** the store's backend is the cloud at the file's origin as that host, the last commit is refused naming `v1.MoveMade` and `by`, and the store holds no move

#### Scenario: A store with no backend checks no maker

- **WHEN** the test `a_move_committed_wakes_the_wait_on_the_moves` commits a place's launch and a `v1.MoveMade` whose `by` names a member to flume's store of `local`, which has no backend
- **THEN** the store takes the move, and the wait on the moves wakes
