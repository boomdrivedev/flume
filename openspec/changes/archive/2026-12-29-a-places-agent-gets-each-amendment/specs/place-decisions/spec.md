# Spec Delta

## MODIFIED Requirements

### Requirement: One table says where each fact of a place lives

Flume SHALL hold one table, to read by, that names for each fact of a place's state the event and the field, the material or the value worked out at a read that it comes from.

#### Scenario: Every fact has a home

- **WHEN** the test `each_fact_of_a_place_has_one_home` compares the table with every field of a place's state
- **THEN** each field has one row and each row names a field, those of an amendment and of its receipts among them, and the 8 rows for facts that events alone say are apart
