## ADDED Requirements

### Requirement: The fake merge queue names a conflict's entries and reads an entry by its id

The fake merge queue SHALL take a plan of a conflict contested by the
entries a test names, giving them on the record and the outcome, and a
plan for a submission by its id, a hand's among them, and SHALL answer
read-entry from its record of the branch by the entry's
id, whoever made it, none where no submission to that branch holds the
id, logging each as `read_entry #<id> of <branch>`. It SHALL pass the
merge queue seam's scenarios of a conflict's entries and read-entry
(106, 203; sluice 65).

#### Scenario: A conflict contested by an entry ahead

- **WHEN** the unit test `the_fake_merge_queue_names_a_conflicts_entries_and_reads_one_by_its_id` hands a submission of `bolt/a` to `main` waiting, planned to stay open through every round, plans a submission of `bolt/b` in conflict on `README.md` with that entry, submits `bolt/b` and runs a round, reads the entry of `bolt/a` by its id, lands it and reads it again, then reads an id no submission holds
- **THEN** `bolt/b`'s record and outcome name `README.md` and the entry of `bolt/a`; the reads give it waiting, then landed with its commit, then none; and the log names each `read_entry` (203)
