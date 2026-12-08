## ADDED Requirements

### Requirement: The drive store says which versions it speaks

The drive store seam SHALL say whether its store's commit takes events of a version of flume's store. A store SHALL speak each version that flume-events lists as spoken by the cloud, and no other, unless a test opens it speaking more. The seam SHALL name no tool (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`).

#### Scenario: A store as the cloud speaks it

- **WHEN** the drive store scenario `a store speaks the versions it was opened with` asks the store as the harness opens it, and then a store the harness opens speaking every version of the schema, whether each speaks versions 1, 2 and 3
- **THEN** the first speaks versions 1 and 2 and not 3, and the second speaks all three
