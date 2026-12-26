# Spec Delta

## ADDED Requirements

### Requirement: The run of a role is a place named per address

A role's run SHALL be a place of its declared kind and repository,
named by the entry's `name`, else `<stream>-<role>`, its agent's
session named by the address, so at most one run of an address is live
at once and two streams' runs of one role are two places. A run
SHALL be found by its role, whatever name its place has (3, 132, 193).

#### Scenario: The run's session

- **WHEN** a wake launches `east/planner`'s run, whose entry names no name, and its first stage starts
- **THEN** the place is `turn--east-planner`, the fake terminal opens the agent under the session name `east/planner`, and status names the place's role address

#### Scenario: Two streams' planners from one declaration

- **WHEN** ends come at once for `east/planner` and `west/planner`, which `acme`'s one roles file declares in one repository and the kind `turn`, named `east` and `west`
- **THEN** two places are launched, `turn--east` and `turn--west`, and each run's `flume inbox` gives its own address's ends (S99)

#### Scenario: A run under its entry's earlier name

- **WHEN** a run of `east/planner` stands as `turn--planner`, launched while the role's entry named it `planner`, the entry then names no name, and an end comes for the address
- **THEN** no run is launched, and the end is delivered into that run's pane

## REMOVED Requirements

### Requirement: A role's run is a place named per address

**Reason**: Its scenario of a run that an earlier flume named is of no run that stands.

**Migration**: The requirement "The run of a role is a place named per address".
