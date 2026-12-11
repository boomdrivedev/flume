# Spec Delta

## MODIFIED Requirements

### Requirement: A launch no one would answer is refused

A launch that finds no recipient, no `$FLUME_RECIPIENT`, no session and
no answerer behind its stream SHALL be refused, naming `--recipient`,
`$FLUME_RECIPIENT`, a session and a stream a role stands behind, and
SHALL make nothing. So SHALL such a launch into a stream two roles stand
behind, naming both (4, 7, 193; core.8). A launch that flume host makes
from an offer SHALL name no recipient and SHALL NOT be refused for it.

#### Scenario: A launch from a shell into a stream no role stands behind

- **WHEN** a launch in the stream `default` names no recipient, `FLUME_RECIPIENT` is unset, the fake terminal names no session, and no source declares a role standing behind `default`
- **THEN** the launch is refused naming the four ways to give a recipient, and no branch, worktree or held state is made

#### Scenario: Two roles behind one stream

- **WHEN** the sources `acme` and `beta` each declare a role of `east` standing behind it, and a launch from no session names `east` and no recipient
- **THEN** the launch is refused naming both roles and their sources, and nothing is made (193)

#### Scenario: A launch from an offer

- **WHEN** the engine scenario `a_place_from_an_offer_names_no_recipient` launches a place from a settled take with `FLUME_RECIPIENT` unset, no session and no role behind its stream
- **THEN** the place is launched with no recipient

### Requirement: flume finds no clone by its address

A command SHALL take its repository by the folder it runs in or is
given, and flume SHALL find no clone by an address and ask no other
tool where a repository is (143; record 0055). flume host's launch from
an offer alone SHALL find its repository by the offer's address, and
only at the host's one clone of it under the root of clones that the
host's configuration names.

#### Scenario: No clone found by its address

- **WHEN** `flume launch --repository acme/acme` runs in a folder holding nothing at `acme/acme`
- **THEN** the launch is refused naming the folder it was given, and nothing is made (4; record 0055)

#### Scenario: An offer's repository

- **WHEN** the engine scenario `a_place_runs_the_offers_launch_under_its_lease` launches a place from an offer of `acme/atlas`
- **THEN** the place runs in the fake host's clone of `acme/atlas`, and no other folder is read for it
