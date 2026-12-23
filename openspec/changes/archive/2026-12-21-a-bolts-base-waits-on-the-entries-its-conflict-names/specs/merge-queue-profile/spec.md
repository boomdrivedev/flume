## ADDED Requirements

### Requirement: sluice's conflict names its entries, and an entry is read by its id

The sluice profile SHALL read a conflict record's entries from its
`conflict.with[]`, each by its `id` and what submitted it, its
`from.head`, else its `from.worktree`, on read-submission, read-taken,
a submit's decided answer and the inbox's outcomes. It SHALL answer
read-entry from sluice host's status of the branch, kept by its version
as read-taken keeps it: the record whose `id` is the one asked, none
where there is none (112, 203, C.6; sluice 65).

#### Scenario: A record contested by entries ahead

- **WHEN** the unit test `a_conflict_records_entries_are_read_with_what_submitted_each` reads a record in `conflict` whose `conflict.with[]` names entry 7 from the worktree `unit/x` and entry 9 from the head `unit/y`, and one whose `with[]` is empty
- **THEN** the first gives the conflict with entry `7` from `unit/x` and entry `9` from `unit/y`, its words naming both, and the second gives none (112, 203)

#### Scenario: An entry read by its id from sluice host's status

- **WHEN** the unit test `an_entry_is_read_by_its_id_from_sluice_hosts_status` asks read-entry of entry 7 of `main` through a stand-in sluice host whose status of `main` holds entry 7 landed as `e5e5` from the head `bolt/x`, then of entry 8, which it holds not
- **THEN** the first gives entry 7 landed with commit `e5e5`, its branch `bolt/x`, the second gives none, and no `sluice` command ran (203, C.6)
