## ADDED Requirements

### Requirement: A delivered end carries its agent's partial line

Where an agent's last words, read as its stage's end is read delivered,
begin with a line that starts `partial:` in any case, the end SHALL
keep that line whole as `partial`, and its delivery's message, its
notice, the inbox and status SHALL give it after what ended, as `code
delivered, partial: <what is left>`. Any other end SHALL carry none
(`a-stage-of-flumes-own-kinds-delivers-all-its-place-names-or-stops-short`).

#### Scenario: A delivery that leaves a part

- **WHEN** a fix's code agent, whose last words begin with the line `partial: b.rs is left, since docs/b.md does not exist` and go on with its report, delivers for `ops`, and the settle hands the end to its pane
- **THEN** the fake terminal records one notice naming `code delivered, partial: b.rs is left, since docs/b.md does not exist` and the end's key, and status gives that line as the stage's end's `partial` and on the end recorded

#### Scenario: A delivery whole

- **WHEN** a second fix's code agent, whose last words begin with "I made both files." and hold `partial:` on a later line, delivers for `ops`
- **THEN** its notice names `code delivered` with no line after it, and its stage's end carries no `partial`
