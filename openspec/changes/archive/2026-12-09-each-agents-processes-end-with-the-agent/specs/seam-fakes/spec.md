# Spec Delta

## ADDED Requirements

### Requirement: The fake host scripts a hold and its end

The fake host SHALL give, where a test scripts a scope, the hold words `/host/bin/hold <secret> --` and the scope `hold-<secret>`, and none of either otherwise. It SHALL log each hold asked and each end, with its secret; answer each end ended, or the words a test scripts for its next end; and run what a test gives it during its next end, once.

#### Scenario: A scope, an end that leaves a process, and what runs during an end

- **WHEN** the unit test `the_fake_host_scripts_a_hold_and_its_end` asks the fake host for a hold of `s1`, scripts a scope and asks for a hold of `s2`, scripts `41 sleep` and what runs during the next end, then ends the hold of `s2` twice
- **THEN** the first hold has no words and no scope, the second has `/host/bin/hold s2 --` and `hold-s2`, the first end left `41 sleep` and ran what was given during it, the second answered ended and ran nothing, and the log holds both holds and both ends in order
