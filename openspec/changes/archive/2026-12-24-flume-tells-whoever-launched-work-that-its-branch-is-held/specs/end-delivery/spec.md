# Spec Delta

## ADDED Requirements

### Requirement: A notice of a held branch says that the work goes on waiting

The words of a held branch's end SHALL name the branch, the check and the file, and say that nobody's work is blamed, that this work stays in the merge queue, and what ends the hold. They SHALL ask nothing of the reader and SHALL name no repository (`a-key-the-tree-does-not-bear-out-holds-the-branch`).

#### Scenario: The words

- **WHEN** the unit test `a_held_branch_is_told_in_plain_words` words the end of a hold of `main` on `root:format` and `src/lib.rs`
- **THEN** they are "still waits in the merge queue: main is held, because the check root:format read src/lib.rs, and the tested files do not hold it as the check read it. Nobody's work is blamed. This work goes on by itself once a change of main ends the hold", and the notice's command is `flume status <place>`

### Requirement: A held branch's end is owed to the place's recipients

The end of a held branch SHALL be a delivery to each of the place's recipients, under the key `branch-held/<branch>/<since>`, committed with the write that records it and owed until each confirms it, as any end is (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`, `an-ends-delivery-is-committed-with-the-write-that-records-the-end`).

#### Scenario: Two recipients

- **WHEN** the engine scenario "branch held: whoever launched the work is told once, and the work goes on waiting" holds the base of a fix launched for `ops` and `boomdrive`
- **THEN** the store of the fix's drive holds one delivery under that key for both, `ops`'s confirm of the key delivers it to `ops`, and `boomdrive` is still owed it

### Requirement: A held branch's end answers no wait on the submission

A wait on a place's submission SHALL go on past the end of a held branch and answer the submission's own end (`a-key-the-tree-does-not-bear-out-holds-the-branch`).

#### Scenario: A wait during a hold

- **WHEN** the unit test `a_wait_on_the_submission_passes_a_held_branch` reads the newest end of the submission of a place that holds a held branch's end, first alone and then with submission 1 landed
- **THEN** the first finds none, and the second finds the landing
