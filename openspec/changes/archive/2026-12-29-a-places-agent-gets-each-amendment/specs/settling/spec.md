# Spec Delta

## MODIFIED Requirements

### Requirement: A landing kind's place is submitted at its head

Once a landing kind's last stage has delivered and its agent has ended, a settle SHALL submit the place's own branch at its head to its base through the merge queue seam, holding no wait on the verdict, unless one of its amendments has reached no agent, the place holds no change against its base, or its work is over. A landed place SHALL be tidied by flume, the merge queue removing nothing of it. A kind that does not land SHALL never reach the merge queue (66, 111, 113).

#### Scenario: A fix lands and the merge queue removes it

- **WHEN** a fix's code stage delivers, its agent goes quiet, the place is submitted, and the fake merge queue lands it
- **THEN** the merge queue removes nothing; the next settle collects the landing, and flume removes the place through the place seam and its branch when it holds nothing its base lacks, and keeps no held state of it (S1, 66, 67, 113)

#### Scenario: A landing before flume submits

- **WHEN** a hand submits and lands a place's own branch before its last stage has ended
- **THEN** the core reads the work over, submits nothing, and tidies the place (S30, 63)

#### Scenario: Another place's landing

- **WHEN** a place's work reaches its base inside another place's landing
- **THEN** the place stays and its next stage waits on its caller (S8, 63)

#### Scenario: An amendment that no agent has

- **WHEN** the engine scenario `amendments: one kept before the claim keeps the place from the merge queue` settles a place whose last agent ended and whose amendment reached no agent
- **THEN** the merge queue is asked for nothing, and the place waits on its caller
