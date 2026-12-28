# Spec Delta

## ADDED Requirements

### Requirement: sluice withdraws a submission by its number on its base

The profile SHALL ask withdraw of sluice host on its socket, as `sluice withdraw <id> --branch <base> --as operator --json` run in the repository asks it, and start no `sluice`. It SHALL read the state `withdrawn` as withdrawn, and an answer that is `asked` as asked. Where sluice refuses, it SHALL read the entry by its id: one that left the queue is decided, and any other answer is refused, in sluice's words.

#### Scenario: The ask and its answers

- **WHEN** the unit test `a_withdraw_is_asked_of_sluice_host_on_its_socket` withdraws entry 7 of `main` through a stand-in sluice host that answers in turn `withdrawn`, `withdrawn` with `already`, and `landing` with `asked`
- **THEN** each ask is `withdraw` with the repository's folder, the number 7, `main`, `operator` and `json`, with no caller; the answers are withdrawn, withdrawn and asked; and no `sluice` was started

#### Scenario: Refusals

- **WHEN** the unit test `a_withdraw_sluice_refuses_is_read_from_its_record` has the stand-in host refuse the withdraw with code 2, once where its record gives entry 7 landed and once where it gives it waiting, and asks once where no sluice host answers
- **THEN** the first is decided, the second is refused in sluice's words, and the third is refused naming the withdraw
