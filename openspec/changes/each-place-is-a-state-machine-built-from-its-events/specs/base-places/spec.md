## MODIFIED Requirements

### Requirement: Each forecast and each failure launches one fix at most

A forecast whose head and base's revision are a fix's cause, or a failure whose submission is one, SHALL launch nothing more. A fix SHALL begin as an effect of its base place, by an event committed before the fix is launched. A reaction that finds a fix begun with no outcome SHALL launch it, and a launch refused because the fix's place now stands SHALL take that place as the fix.

#### Scenario: Two settles at once

- **WHEN** two rounds of settles of every place are asked of flume host at once while the merge queue forecasts a conflict of `train/spring`
- **THEN** `train--spring`'s task decides its settles in turn, the second reading the fix the first began, so one fix, `mend--spring-1`, is launched, and `train--spring` holds one fix

#### Scenario: A launch that died between its writing and its making

- **WHEN** fix 1 of `train--spring` began and the core was rebuilt before it launched, and a settle runs
- **THEN** that settle launches `mend--spring-1`, and `train--spring` holds one fix

#### Scenario: A fix's launch run again

- **WHEN** fix 1 of `train--spring` made `mend--spring-1` and flume host restarted before its launch's outcome was committed, and the base place's reaction runs the launch again
- **THEN** the launch finds `mend--spring-1` standing, launches nothing again and takes it as the fix once its make has ended: its outcome `FixLaunched` is committed once, the place is asked and made once, and `train--spring` holds one fix with no effect open
