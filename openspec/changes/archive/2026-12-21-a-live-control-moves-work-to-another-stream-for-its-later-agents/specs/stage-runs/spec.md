## MODIFIED Requirements

### Requirement: A stop-short may name the role it is for

A stop-short SHALL take an optional role or address, `flume needs
[--found] --to <role or address> "<words>"`, among those the stage's
prompt listed: a role alone names that role of the stream its agent
opened in, and an address names a role of any stream. Its end SHALL be
delivered to that address alone and not to the place's recipients, and
status SHALL give the whole address it named. A name outside the list
SHALL be refused, naming the list, and the stage SHALL go on (41, 43,
56, 132).

#### Scenario: A question for its own stream's ops

- **WHEN** a construct of a place in `east`, whose recipient is `east/operator`, stops short naming `ops`, and no run of `east/ops` stands
- **THEN** the stage ends short, the end stands pending for `east/ops` alone, the settle wakes `east/ops`, and `east/operator` is woken for none of it (S93)

#### Scenario: A question for another stream's role

- **WHEN** a construct of a place in `east` stops short naming `west/ops`, which its list gave
- **THEN** the end stands pending for `west/ops` alone, and the settle wakes `west/ops`, whose run runs in `west`

#### Scenario: A name outside the list

- **WHEN** an agent stops short naming `south/ops` or `reviewer`, neither in its list
- **THEN** the stop-short is refused naming the roles and addresses it may name, and the stage goes on

#### Scenario: No address named

- **WHEN** an agent stops short naming none
- **THEN** the end goes to the place's recipients, as before

#### Scenario: A role named after a move

- **WHEN** the engine scenario `a_moved_agents_stop_short_names_its_own_streams_role` has a construct of a place in `east`, whose prompt listed `east/ops`, moved to `west` by a live control while it runs, and the agent stops short naming `ops`
- **THEN** the stage ends short, and the end stands pending for `east/ops` alone (S93)
