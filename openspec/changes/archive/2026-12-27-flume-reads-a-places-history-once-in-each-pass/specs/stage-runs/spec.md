# Spec Delta

## ADDED Requirements

### Requirement: A base's count takes each other agent's last known state

The count of the places on a base that a settle shows SHALL take each other place's agent as the terminal last gave it to flume host, and SHALL ask the terminal nothing of it. An agent with no known state SHALL count as running. An agent's exit SHALL end what is known of it. No step SHALL decide by a last known state (`one-observation-says-whether-a-starts-agent-lives`).

#### Scenario: Three places on one base

- **WHEN** the engine scenario "clues: a base's count takes each other agent's last known state" has three fixes on one base, settles one whose agent asks, and then settles another whose agent works
- **THEN** the second settle's show counts one asking and two running, and the fake terminal logs an ask of the settled place's agent alone

#### Scenario: After a restart and after an exit

- **WHEN** the same scenario builds the core again with no memory and settles one place, and in another run the asking agent exits and its place is settled before the other
- **THEN** the first count takes each agent not read yet as running, and the second counts no asking agent
