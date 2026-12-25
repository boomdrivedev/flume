# Spec Delta

## MODIFIED Requirements

### Requirement: The drive store says which versions it speaks

The drive store seam SHALL say whether its store's commit takes events of a version of flume's store. A store SHALL speak each version that flume-events gives, and no other, unless a test opens it speaking fewer. The seam SHALL name no tool (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`).

#### Scenario: A store as the cloud speaks it

- **WHEN** the drive store scenario `a store speaks the versions it was opened with` asks the store as the harness opens it which versions it speaks, and commits to it a `v4.Delivery`, a `v5.LaunchDeclined`, a `v3.PlaceLaunched` and a `v8.StageStarted` of that place
- **THEN** it speaks each version flume-events gives and not the next, takes all four, gives the delivery among its delivery events after 0, and gives the one place, with its stream, its priority and its run
