## REMOVED Requirements

### Requirement: The tables hold each live control and a place's stream now

**Reason**: No live control changes a place's stream (`a-launch-fixes-what-its-place-runs`), so a place's row holds no stream now. Its scenario "A moved place" names a move done; a MODIFIED block keeps every scenario name it had, so the requirement is removed and added.

**Migration**: "The tables hold each live control and its answers" holds the tables of the controls and their answers.

## ADDED Requirements

### Requirement: The tables hold each live control and its answers

The profile's tables SHALL hold each live control by its id, with its act and its time, and each answer of it by the control and the host, with whether it was done, its words and its time. A live control SHALL change no place's row, as the fold changes no place.

#### Scenario: A place with a move answered not done

- **WHEN** the test `the_tables_give_what_the_events_mean` commits, through the profile and through the fold, a place's `v3.PlaceLaunched` in `work`, and a `move` of it to `personal` answered not done
- **THEN** the profile's `places` equals the fold's, giving the place its launch's stream `work`
