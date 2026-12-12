# Tasks

Each task names the narrowest check that shows it done, run as written; `<base>` is the branch the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The fake merge queue

- [x] 1.1 The fake merge queue in `crates/flume-fakes/src/merge_queue.rs` has a plan whose submit is made as its inner plan makes it, its request opened or its entry recorded, and answered refused with words saying that the answer could not be read, words that name no tool (design 4). Check: `sluice exec <base> -- moon run fakes:lint`.

## 2. The refused place is pending

- [x] 2.1 One test beside `submission_open` in `crates/flume-core/src/base.rs` reads, from held state alone, that a place waits on its caller after a refusal: live, its verdict `Refused`, its submission's `waiting` standing, nothing due and no start live. One helper beside it holds where `submission_open` or that test holds, a submission in flight (design 1, 2). Check: `sluice exec <base> -- moon run core:lint`.
- [ ] 2.2 `pending` in `crates/flume-core/src/pending.rs` gives `Pending::Submission` where the helper of 2.1 holds (design 2). The engine scenarios `a_refusal_the_records_hold_nothing_for` and `a_landing_read_after_a_lost_answer` in `crates/flume-conformance/src/engine/running_through.rs` hold the `settling` scenarios "A refusal the records hold nothing for" and "A landing after a lost answer", the second with the plan of 1.1 over a request. Each runs the watch's settle, and each fails with `pending` as it was, the watch's settles reading nothing of the refused fix. Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.
- [ ] 2.3 `moved_by_its_merge_queue` in `crates/flume-core/src/pending.rs` holds where the helper of 2.1 holds and the place is live (design 2). The engine scenario `followed_while_refused` in `crates/flume-conformance/src/engine/settling.rs`, beside `followed_while_in_flight`, holds the `settling` scenario "A refused chore followed while it waits", and fails with `moved_by_its_merge_queue` as it was. Check: as 2.2.

## 3. An open entry after a refusal

- [ ] 3.1 `Engine::submission` in `crates/flume-core/src/submit.rs` makes an entry of the branch that is waiting, under test or held, read while the test of 2.1 holds, the place's submission: one write by compare-and-set, only while that test still holds, sets its `id` and `request` from the entry, clears the verdict and `waiting`, and keeps `submits` and `before`; the step answers that it changed something. A landed entry ends the work as before, and any other read leaves the refusal as the verdict. The module's comment says that a place waiting on its caller after a refusal reads the base's records at each settle (design 3). The engine scenario `an_open_entry_read_after_a_lost_answer` in `crates/flume-conformance/src/engine/running_through.rs` holds the `settling` scenarios "An entry under test after a lost answer" and "A held entry after a lost answer", and fails without this step, the refusal held as the fix's verdict. Check: as 2.2.

## 4. The site

- [ ] 4.1 `site/src/content/docs/guides/merge-queue.md` says, under the refused outcome, that while the place waits on you after a refusal, flume reads sluice's records at each settle, a watch's among them: a landing there ends the work, and an open entry there becomes the place's submission and ends the wait, so a submit whose answer flume could not read is followed to its landing. The paragraph on what a watch reads names the refused place as read. Check: `sluice exec <base> -- moon run site:build`.
