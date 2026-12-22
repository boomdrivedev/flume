# Spec Delta

## ADDED Requirements

### Requirement: A take cut off is followed or refused with words

The next settle of a base place whose take was cut off by flume host's end SHALL read the merge queue's takes of its base. The take's own entry there SHALL be followed as any take's. Where they hold none, the take SHALL be refused, saying that flume host ended before the merge queue answered, so its caller can ask again. Where they cannot be read, the take SHALL stay as it is (`a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask`).

#### Scenario: The merge queue made the take

- **WHEN** the engine scenario `take: a take a stop cut off is followed from the merge queue's records, or refused where they hold none` stops a base place's take at the fake merge queue, which makes its entry all the same, starts the host again and settles
- **THEN** the entry is the base place's take, counted once, and the fake merge queue was given one take

#### Scenario: The merge queue never got the take

- **WHEN** the same scenario stops a take before the fake merge queue makes anything of it, starts the host again, settles, and has the caller ask the take again
- **THEN** the settle holds the take refused with those words and launches no fix, and the caller's second ask is taken
