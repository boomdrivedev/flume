# change-profile Specification

## Purpose
The change seam, Part B.3, through OpenSpec: a change's location,
whether it exists, whether its planning is complete, its tasks ticked
and whether it is archived, read from its files for OpenSpec's
spec-driven schema and through OpenSpec's status for any other, writing
nothing to the place.

## Requirements

### Requirement: A change read through OpenSpec's files

The change profile SHALL read a change at a revision from its files:
whether it exists, its tasks each ticked or not, and whether it is
archived; whether its planning is complete it SHALL read as the
requirement "Planning complete read through OpenSpec's status" says.
Reading SHALL write nothing to the place (86, 87, C.3).

#### Scenario: Seam scenarios over the profile

- **WHEN** the change seam's scenarios run against the profile over a scratch repository's changes
- **THEN** each passes, the same revision giving the same answer

#### Scenario: Agreement with OpenSpec's own reader

- **WHEN** a scratch change is read at each of five revisions, from created to archived
- **THEN** existence, planning complete and the tasks agree with what the pinned `openspec status` gives at the same revision (59)

### Requirement: Where the change lies

The profile SHALL locate a change by its name at `openspec/changes/<name>`
in the place (127).

#### Scenario: The change part of a prompt

- **WHEN** a code stage's prompt asks for `{{change}}`
- **THEN** it renders `openspec/changes/<name>`

### Requirement: Each task with its task group

The change seam SHALL give each task the task group it is in, each group
with its number and title. The OpenSpec profile SHALL read each
`## <n>. <title>` heading of `tasks.md` as a group holding the tasks
under it, and tasks above every heading as a group with no number or
title; reading SHALL stay a read of the revision alone (86, 87, C.3).

#### Scenario: Groups read from headings

- **WHEN** a scratch change's `tasks.md` holds `## 1. Parser` with two tasks and `## 2. Tests` with one
- **THEN** read-change gives two groups, `1` titled `Parser` and `2` titled `Tests`, and each task in its group, in order

#### Scenario: Tasks above every heading

- **WHEN** a `tasks.md` holds a task before its first group heading
- **THEN** that task is in a group of its own with no number or title, ahead of the others

#### Scenario: The fake change's groups

- **WHEN** the change seam's scenarios run against the fake change with groups scripted, and against the profile
- **THEN** both pass the same scenarios for groups (106)

### Requirement: Planning complete read through OpenSpec's status

The change profile SHALL read whether a standing change's planning is
complete through `openspec status --change <name> --json` in a checkout
of the revision, whatever the change's schema, and SHALL count none of
the change's files for it: a change `openspec status` reads no such
change of SHALL read not planned, and an archived change that no longer
stands SHALL read planned (59, C.3).

#### Scenario: A change that skips specs is planned

- **WHEN** a scratch spec-driven change whose `.openspec.yaml` declares `skip_specs: true` holds its proposal, design and tasks and no delta spec
- **THEN** read-change gives its planning complete, as the pinned `openspec status` gives it at the same revision (59)

#### Scenario: A change with no delta spec and no marker is not planned

- **WHEN** the same change's `.openspec.yaml` declares no `skip_specs`
- **THEN** read-change gives its planning not complete, as the pinned `openspec status` gives it at the same revision (59)

#### Scenario: A change OpenSpec cannot read is not planned

- **WHEN** the same change's `.openspec.yaml` gives `skip_specs` a value that is no boolean, which the pinned `openspec status` refuses as invalid metadata
- **THEN** read-change gives the change standing and its planning not complete

### Requirement: OpenSpec reads a change once for the same files

The change profile SHALL run `openspec status` once for the same inputs, and SHALL give each later read of them, in any process and at any revision, the reading it kept. The inputs are the files of the revision that `openspec status` reads for the change, the change's name, the `openspec` that `PATH` finds and the schemas in the user's own folder. A reading SHALL be kept for seven days from its making.

#### Scenario: A revision that changes none of the files

- **WHEN** the test `a_change_is_read_through_openspec_once_for_the_files_its_status_reads` reads a change, reads it at a revision that changes only the specs, another change and the archive, and reads it at one that adds the change's `design.md`
- **THEN** the second read gives the kept reading and runs no `openspec`, and the third runs it

### Requirement: A read of a change that failed is never kept

Where the change profile cannot read a change's planning through OpenSpec, it SHALL answer that it could not read, with why, and SHALL keep no reading. The next read of the same files SHALL run `openspec status` again.

#### Scenario: A checkout that cannot be made, then can

- **WHEN** a change is read while no checkout can be written in flume's cache folder, and read again once one can
- **THEN** the first read answers that it could not read, with why, and the second gives OpenSpec's reading

### Requirement: A read that was killed leaves no checkout past the next read

Each read of a standing change's planning SHALL first remove each checkout that a read killed before its end left in flume's cache folder, and SHALL leave the checkout of a read that still runs.

#### Scenario: A killed read beside one that runs

- **WHEN** the test `what_a_read_killed_before_its_end_left_is_gone_by_the_next_read` reads a change beside the checkouts of killed reads and of one that runs, and reads it again once that one is killed
- **THEN** after the first read the running read's checkout stands alone, and after the second none stands
