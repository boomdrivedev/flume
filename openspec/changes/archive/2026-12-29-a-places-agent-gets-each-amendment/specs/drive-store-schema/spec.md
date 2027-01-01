# Spec Delta

## ADDED Requirements

### Requirement: The pinned store holds an amendment's two events

Version 10 of the pinned copy's `stores/flume/` SHALL hold `AmendmentKept`, with a `unit_amendment` whole, and `AmendmentReceived`, with an amendment's id, a run and how its agent has it, both naming `boomdrive.host.report`. Flume SHALL make them by their generated types and SHALL write no other event for an amendment that it keeps or that an agent gets (`a-tool-builds-each-schema-only-from-its-pinned-set`).

#### Scenario: The two events

- **WHEN** the test `the_pinned_store_holds_the_amendments_events` reads version 10 through `weir_schema`
- **THEN** `AmendmentKept` requires `place_id`, `lease`, `amendment`, `cause` and `at`, `AmendmentReceived` requires `place_id`, `lease`, `run_id`, `amendment_id`, `by`, `cause` and `at`, and each example comes back from its Rust type as the same JSON

#### Scenario: Their meaning

- **WHEN** the test `an_amendment_and_its_receipts_fold` folds a place's launch, two `v10.AmendmentKept`, the second once the place is submitted, and a `v10.AmendmentReceived` of each way
- **THEN** the place holds both amendments whole in the store's order, the second alone as queued, each with the runs that have it, and a second `v10.AmendmentReceived` of one run changes nothing
