## MODIFIED Requirements

### Requirement: The tables hold each live control and its answers

The profile's tables SHALL hold each live control by its id, with its act and its time, and each answer of it by the control and the host, with whether it was done, its words and its time. A live control SHALL change no place's row but a move's: its first answer, where done, SHALL set the place's stream now, the launch's stream kept beside it, as the fold does (`flumes-store-records-each-wait-for-room-and-each-priority`).

#### Scenario: A place with a move answered not done

- **WHEN** the test `the_tables_give_what_the_events_mean` commits, through the profile and through the fold, a place's `v3.PlaceLaunched` in `work`, and a `move` of it to `personal` answered not done
- **THEN** the profile's `places` equals the fold's, giving the place its launch's stream `work`

#### Scenario: A place with a move answered done

- **WHEN** the same test then commits, through the profile and through the fold, a second `move` of the place to `personal` answered done
- **THEN** the profile's `places` equals the fold's, giving the place the stream `personal` and its launch's stream `work`
