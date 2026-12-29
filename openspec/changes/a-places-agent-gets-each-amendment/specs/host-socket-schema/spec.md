# Spec Delta

## ADDED Requirements

### Requirement: The pinned socket holds the amendment and its answer

Version 10 of the pinned copy's `sockets/flume-host/` SHALL hold `Amendment`, which the cloud sends and which names `boomdrive.account.write`, and `AmendmentAnswered`, which flume host sends and which names `boomdrive.host.report`. Flume SHALL name them by their generated types (`a-tool-builds-each-schema-only-from-its-pinned-set`).

#### Scenario: The two messages

- **WHEN** the test `the_pinned_socket_holds_the_amendment_and_its_answer` reads version 10 through `weir_schema`
- **THEN** `Amendment` requires `drive`, `place` and `amendment`, `AmendmentAnswered` requires `drive`, `place`, `amendment_id`, `answer` and `at`, each names its permission, and each example comes back from its Rust type as the same JSON

#### Scenario: One form of an amendment in both

- **WHEN** the test `the_store_and_the_socket_hold_one_form_of_an_amendment` compares `unit_amendment` of version 10 of the store and of the socket in the pinned copy
- **THEN** the two are the same but for their descriptions
