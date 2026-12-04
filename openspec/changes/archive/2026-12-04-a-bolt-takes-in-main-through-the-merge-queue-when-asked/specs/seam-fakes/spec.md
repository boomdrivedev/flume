## ADDED Requirements

### Requirement: The fake merge queue scripts a take

The fake merge queue SHALL answer take as a test scripts it, landing it
where nothing is scripted, and log each take as `take <base> into
<branch>`. A take it lands SHALL move the branch to a merge of the
base's revision, and read-taken SHALL give the newest take of the base
into the branch, never a submission of the branch itself (106, 212).

#### Scenario: Scripted takes

- **WHEN** a test opens `train/x` from `main`, moves `main`, scripts a take refused, then one held under test, asks take twice, then lands the one held
- **THEN** the first answer is refused, the second is under test, read-taken then gives the second landed, `train/x` holds `main`'s new revision, read-submission of `train/x` gives none, and the log names two takes (212)
