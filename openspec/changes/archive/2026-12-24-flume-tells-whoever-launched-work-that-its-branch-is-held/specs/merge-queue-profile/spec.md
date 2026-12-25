# Spec Delta

## ADDED Requirements

### Requirement: The hold on a branch is read from sluice's status of it

The sluice profile SHALL give a waiting submission its hold from the `key_held` of its branch's status: `check`, `file` and `since`, where `ids` or `told` names the entry. It SHALL give none where neither names it, where `key_held` is absent or null, or where a field of it cannot be read, and the submission SHALL then read as it does with no hold (`a-key-the-tree-does-not-bear-out-holds-the-branch`, `flume-reads-sluices-records-on-sluice-hosts-socket`).

#### Scenario: Each entry of a held branch

- **WHEN** the unit test `a_held_branchs_entries_give_its_check_and_file` reads, from a stand-in sluice host, a status whose `key_held` has entry 5 in `ids`, 6 in `told` alone and 7 in neither
- **THEN** 5 and 6 give the hold with its check, file and since when, 7 gives none, and all three read waiting

#### Scenario: An older or a broken status

- **WHEN** the same test reads a `key_held` with no `told`, one that is null and one with no `file`
- **THEN** the first gives the hold for the entries in `ids`, and the other two give each submission with no hold

### Requirement: sluice's notice of a hold is given with its check and file

The sluice profile SHALL give an inbox's record that waits under a delivery key `<id>:held-<start>` as the notice of a hold, owed under that key, with the check and the file of the branch's `key_held` that began at `<start>`. It SHALL parse nothing from the notice's words (`a-key-the-tree-does-not-bear-out-holds-the-branch`, `flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: A notice and a landing

- **WHEN** the unit test `a_holds_notice_is_given_with_its_check_and_file` has a stand-in sluice host answer the inbox with #5 `landed` under `5:landed` and #6 `waiting` under `6:held-20261222T101500Z`, and the branch's status with that hold, and then confirms the second key
- **THEN** the inbox gives the landing and the notice with its check, file and since when, passes no branch over, and the confirm asks sluice host `confirm` of `6:held-20261222T101500Z`

### Requirement: A notice whose hold the status does not give

Where the branch's status was read and gives no hold that began at the notice's start, the hold has ended, and the profile SHALL leave the notice out of the inbox's answer. Where the status could not be read, it SHALL leave the notice owed and pass its branch over with words (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: Ended, and unread

- **WHEN** the unit test `a_notice_whose_hold_ended_is_left_out` has the stand-in answer the inbox with #6 waiting under a hold's key, first beside a status with no `key_held`, then beside one that sluice host refuses
- **THEN** the first inbox gives no outcome and passes nothing over, the second passes the branch over with words naming #6, and neither confirms anything
