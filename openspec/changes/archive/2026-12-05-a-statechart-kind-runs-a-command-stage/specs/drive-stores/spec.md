## MODIFIED Requirements

### Requirement: A run's end is committed before the write that records it

Where a write records an end of a run whose outcome is one of the five, or `failed`, flume SHALL first commit `StageEnded`, naming the run's id as the store holds it, and the end's number, one past the ends of the run that the held state records; a `failed` end SHALL be committed as `v2.StageEnded` and every other as `v1.StageEnded`. Where the store refuses, or holds no run of that stage and number, flume SHALL write nothing, and the next settle SHALL read the end again. A stuck end SHALL commit nothing (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: An end

- **WHEN** a fix's code stage delivers over the fakes
- **THEN** the fake drive store's log holds the commit of `StageEnded` `delivered`, end 1 of the code stage's run 1, before the fake store's write that records the end

#### Scenario: A run that stops short twice

- **WHEN** a stage stops short needing an answer, is answered, and stops short again, over the fakes
- **THEN** the store holds the stage's run with two ends, each `ended-short`, numbered 1 and 2

#### Scenario: An end the store refuses

- **WHEN** a fix's code stage delivers over the fakes while the fake drive store refuses every commit, and then a settle runs once it takes commits again
- **THEN** after the first settle the held state records no end of the stage, and after the second the store holds the end and the held state records it

#### Scenario: A failed run

- **WHEN** update@1's move exits 2 over the fakes
- **THEN** the fake drive store's log holds the commit of `v2.StageEnded` `failed`, end 1 of `main.move#1/1`'s run 1, before the fake store's write that records the end, and the store's facts and status both give the run's end `failed`
