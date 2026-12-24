## MODIFIED Requirements

### Requirement: A base place's fix is launched as its base place's

A fix SHALL be a place of the identity its base place resolved, on its
branch and in its drive, named by the base place's name and the fix's
number from 1 joined by `-`, at its priority, serving its launch's
intent, with its recipients and stall bound and no settings, holds,
mark or points of its own. It SHALL take its stream by the host's order
for its own repository and kind, never its base place's, and hold the
base place, its number and its cause (9, 15, 43, 70, 143, 147, 165,
202, 203).

#### Scenario: A forecast conflict launches mend

- **WHEN** `train--spring`, launched with `--stream east`, waits on its caller with its recipient `ops` at priority 4, the host's selector of `match = { kind = "mend" }` gives `stream = "build"` and `label = "operation"`, the fake merge queue forecasts `train/spring` in conflict with `main` at `c0ffee` on `README.md`, naming no entry ahead, and a settle of every place runs
- **THEN** that settle launches `mend--spring-1` on the base `train/spring`, its branch `mend/spring-1`, in `build` from `host-kind` and not in `east`, its label `operation` from `host-kind`, at priority 4, its recipients `ops` from its base place; the fix holds `train--spring`, fix 1 and the forecast as its cause; and no caller's command ran (143, 180, 203, S120)

#### Scenario: A fix of an attached drive's base place

- **WHEN** the engine scenario `a_fix_of_an_attached_drives_base_place` attaches the host to `drv-a`, named `vpp`, launches `train--spring` of `drv-a` with `--stream east`, no selector giving `mend` or its repository a stream, and a forecast conflict launches its fix
- **THEN** `mend--spring-1` is a place of `drv-a` and runs in `vpp`, from `drive` (143, 203)

#### Scenario: A fix where nothing names a stream

- **WHEN** the engine scenario `s120_a_base_place_forecast_in_conflict_launches_its_fix` launches the fix of a base place of no attached drive, and no selector gives `mend` or its repository a stream
- **THEN** the fix runs in `default`, from `default` (143, 203, S120)
