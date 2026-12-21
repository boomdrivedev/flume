# Where sluice 0.122.0 reads what flume's profile asks, and an outcome the inbox does not hold yet

Read on deneb on 2026-12-11, from sluice's source at its tag v0.122.0,
the release that `devenv.nix` pins, and from runs of
`cargo test -p flume --features tools --test tools the_sluice_profile_passes_the_merge_queue_scenarios`
through `sluice exec main`, on main at 9af0b9309 and on the fix
`the-sluice-harness-makes-the-queue-unreadable-where-sluice-reads-it`.

## What sluice host lists for each read

The profile asks sluice host on its socket. sluice host runs the
command's own code, and each read below starts by listing one folder.
A listing that is refused fails the read whole.

| The profile's read | sluice's command | The folder it lists | Where in sluice |
|---|---|---|---|
| inbox | `inbox` | `$XDG_STATE_HOME/sluice/host/stores/`, the store of each drive | `StoreDeliveries::kept` (`crates/sluice-store/src/deliveries.rs`), called by `Sluice::owed` (`crates/sluice-core/src/owed.rs`) |
| read-submission | `overview`, then `status <base> --all` of each branch it names | `<common>/sluice/`, the repository's records | `LocalFiles::branches` (`crates/sluice/src/profiles/local_files.rs`), called by `Sluice::overview` (`crates/sluice-core/src/overview.rs`) |

sluice's specs say the same. `drive-store`: a drive's store is kept at
`$XDG_STATE_HOME/sluice/host/stores/sluice_<drive>/`. `inbox`: the
inbox hands over each delivery "in any store the host keeps". The inbox
reads a branch's records only for a delivery that a store holds.

## Why the unreadable scenario read the inbox

The harness's `unreadable()` locked `<repository>/.git/sluice` alone.
In the scenario nothing is submitted, so no store holds a delivery, and
the inbox never lists `.git/sluice`. It answered `{"outcomes": []}`,
exit 0. On main, every run failed:

> merge queue: a merge queue that cannot be read says so: an unreadable inbox was read

The branches' records are still in `.git/sluice`. With only the stores
locked, read-submission read the queue:

> merge queue: a merge queue that cannot be read says so: an unreadable merge queue was read

So `unreadable()` now locks both folders. With both locked, the
scenario passed in each of 5 runs.

## An outcome the inbox does not hold yet

The second failure has a different cause. Its words:

> merge queue: a branch the merge queue cannot read is passed over with its words, and the place's submission on its base is found, followed and landed past it: outcomes the inbox gave: 0 where 1 was due

The same words end a scenario that locks nothing:

> merge queue: the inbox gives a landing, with the commit it landed as and the submission it decides, again until the place confirms it and never after: outcomes the inbox gave: 0 where 1 was due

In 7 runs, before and after the fix, the landing scenario failed in 6
and the refused-branch scenario failed in 3.

The cause is timing between two writes of sluice's round. The round
first writes the submission's decided state and an outbox item to the
branch's records. After that, `perform_outbox` commits the outcome's
delivery to the drive's store (`deliver_outcome`,
`crates/sluice-core/src/step.rs`). Where that commit fails, the item
waits for the branch's next round. The harness's `until_decided`
(`Harness::decide`) reads `sluice status main --all --json` until the
record is no longer queued, testing or landing. The scenario then asks
for the inbox at once. Between the two writes, the status reads the
submission as landed, and the inbox reads no delivery.

No wait was added for it, as the fix's brief ruled. The finding is for
the testing-policy talk.
