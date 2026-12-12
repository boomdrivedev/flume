# Spec Delta

## ADDED Requirements

### Requirement: The profile gives the live controls in the store's settled order

The profile SHALL give each live control that its store holds, each with every host's answer of it. It SHALL read the controls from the store's log of every writer in the store's settled order: those the cloud confirmed, up to the upstream head, where the store has a backend, and the whole log where it has none. It SHALL read the answers from the whole log, the host's own unconfirmed answers among them.

#### Scenario: Controls and their answers

- **WHEN** the test `the_profile_gives_the_live_controls_in_settled_order` opens a store of `local` speaking every version, commits a `pause` `ctl-1`, a `reprioritise` `ctl-2`, an answer of `ctl-1` naming `hst-a` and one naming no host
- **THEN** the profile gives `ctl-1` and then `ctl-2`, `ctl-1` with its two answers and `ctl-2` with none

### Requirement: The profile gives a wait on the live controls

The profile SHALL give a wait through weir-resident on the controls of its store that a host has not answered, which a commit that changes them wakes, whether flume committed it or the store's sync brought it (`a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute`).

#### Scenario: A control committed and answered

- **WHEN** the test `a_control_committed_wakes_the_wait_on_the_controls` opens flume's store through the profile in weir-resident's kit, takes the wait on the controls that no host named `hst-a` answered, and commits a `pause` to the open store, then its answer naming `hst-b`, then its answer naming `hst-a`
- **THEN** the wait wakes after the control and gives it, gives it still after the answer of `hst-b`, and gives none after the answer of `hst-a`

### Requirement: The tables hold each live control and a place's stream now

The profile's tables SHALL hold each live control by its id, with its act and its time, and each answer of it by the control and the host, with whether it was done, its words and its time. A place's row SHALL hold its stream now: the stream of the newest move of the place that a host answered done, else its launch's, as the fold gives it.

#### Scenario: A moved place

- **WHEN** the test `the_tables_give_what_the_events_mean` commits, through the profile and through the fold, a place's `v3.PlaceLaunched` in `work`, a `move` of it to `personal` answered done, and a `move` of it to `nightly` answered not done
- **THEN** the profile's `places` equals the fold's, giving the place's stream now `personal` and its launch's stream `work`

### Requirement: The profile's commit holds a control's answer against the store

The profile SHALL hold each `LiveControlAnswered` of a commit against the controls of its whole log, as the guard of a repeated commit says, under the profile's lock, so two commits at once never take one answer twice.

#### Scenario: An answer committed twice

- **WHEN** the test `a_repeated_answer_of_a_control_commits_nothing` commits a `pause` through the profile, then its answer done naming `hst-a`, then its answer not done naming `hst-a`, then a `reprioritise` with its answer done and an answer of it naming `hst-b`
- **THEN** the store's event log holds one answer of the pause and one of the reprioritise, and the profile gives the pause answered done by `hst-a`
