## ADDED Requirements

### Requirement: A command's run is given its place's id

flume SHALL give each command stage's run `FLUME_PLACE_ID` in its environment, beside `FLUME_AGENT`, `FLUME_PLACE` and `FLUME_STAGE`: the place's id in flume's store, which status gives as the place's `store_id` and the run's `StageStarted` names as its place. The run's start's record SHALL hold the digest of `FLUME_PLACE_ID` beside theirs, and no value (`a-place-is-named-in-flumes-store-by-its-trace`, `a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word`).

#### Scenario: The run's place id

- **WHEN** update@1 is launched with parameters over the fakes
- **THEN** the fake terminal's run of `main.move#1/1` gives `FLUME_PLACE_ID` the place's `store_id` as status gives it, which the place's `StageStarted` in the fake drive store's log names as its place, and the start's record names `FLUME_AGENT`, `FLUME_PLACE`, `FLUME_PLACE_ID` and `FLUME_STAGE`, each by a digest

### Requirement: The command reads its place's id

flume's launcher SHALL keep `FLUME_PLACE_ID` in the environment of the command it becomes, removing only `FLUME_AGENT` and `FLUME_SECRET`, so the command and each process it starts read the place's id. A run whose `FLUME_PLACE_ID` is missing or differs from its record SHALL have begun otherwise, run nothing, and name the variable and none of its value (`flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it`).

#### Scenario: The command's environment

- **WHEN** a command stage's program writes its environment to a file and exits, and its run's printed line is run as a person runs it
- **THEN** the file gives `FLUME_PLACE_ID` the place's `store_id` as `flume status --json` gives it, and neither `FLUME_AGENT` nor `FLUME_SECRET`

#### Scenario: Another place's id

- **WHEN** a command stage's run's environment file gives `FLUME_PLACE_ID` another id before its printed line is run
- **THEN** the program does not run, the launcher exits non-zero, and its word in `launched.json` reads not matched, naming `FLUME_PLACE_ID` as the variable that differed and holding none of either id
