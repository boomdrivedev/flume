# Spec Delta

## ADDED Requirements

### Requirement: A kind takes a failure on by its exit

A failed run's exit SHALL be read by its state's transitions only while the stage's failures taken are fewer than its bound, or once its failure was taken. A failure taken by its exit SHALL count once as one taken by `failed` does, and its words SHALL go to the stage that runs agents next (`a-command-stages-failure-goes-on-only-where-its-kind-reads-it`).

#### Scenario: An exit sent to an agent

- **WHEN** a kind's `main.move` reads only `{ ev = "stage.exit", is = 2 }`, to `main.fix`, and its run exits 2
- **THEN** `main.fix`'s agent starts with the failure's words, and status gives one failure of `main.move` taken

#### Scenario: Past the bound by its exit

- **WHEN** that kind gives `max_send_backs = 1`, its fix leads back to `main.move`, and the move exits 2 again
- **THEN** no agent starts, and the place waits on its caller for the failed command stage

#### Scenario: An exit that nothing takes

- **WHEN** that kind's move exits 5
- **THEN** the place waits on its caller for the failed command stage at once

## MODIFIED Requirements

### Requirement: A failure no stage takes waits on its caller

Where a command stage's run failed and its `stage.end` reads nothing, because no transition of its state reads `failed` or its failures taken reached its bound, and no transition takes its exit, the stage SHALL keep working and the place SHALL wait on its caller for a failed command stage, with the failure's words, and stall after five minutes as any wait does (`a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`).

#### Scenario: Past its bound

- **WHEN** update@1's `main.move` gives `max_send_backs = 1`, its first failure is taken to the fix, and its run fails again
- **THEN** `main.move`'s template region stays `working`, the place waits on its caller for the failed command stage with the second failure's words, and is stalled five minutes later

#### Scenario: A kind that takes no failure

- **WHEN** a kind's command stage has no transition reading `failed`, and its run fails
- **THEN** the place waits on its caller for the failed command stage at once
