# Spec Delta

## ADDED Requirements

### Requirement: A fix carries its base place's rules

The fix that flume launches for a base place SHALL name the rules that the base place's launch named, in the same order.

#### Scenario: A fix of a bolt with rules

- **WHEN** the engine scenario "piece rules: a bolt's fix gets them" launches a base place with a rule, and its submission fails so that flume launches its fix
- **THEN** the fix's place names that rule, and its agent's prompt holds the rule's text after its brief
