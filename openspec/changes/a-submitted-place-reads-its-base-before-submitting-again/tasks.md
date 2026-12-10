# Tasks

Each task names the narrowest check that shows it done, run as written; `<base>` is the branch the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The reproduction

- [x] 1.1 The engine scenario `a_landing_read_before_a_submit_anew` in `crates/flume-conformance/src/engine/running_through.rs` holds the `settling` scenario "A retry after a restart reads the landing". Before 2.1 it fails with "submissions once the retry ran: 2 where 1 was due". Check: `sluice exec <base> -- moon run conformance:test`.
- [x] 1.2 The engine scenario `an_open_entry_stays_the_submission_through_a_submit_anew` in the same file holds the `settling` scenario "A submit anew while the entry is under test", for a refusal and for the same request. Before 2.2 and 2.3 it fails, the refusal held as the place's verdict. Check: as 1.1.

## 2. The submit

- [ ] 2.1 `submit_here` in `crates/flume-core/src/submit.rs` reads the branch's newest entry on the base before its claim. Where the place's own entry landed on the base, the work is over, landed, and nothing is submitted (design 1). Check: as 1.1.
- [ ] 2.2 A refusal at submit goes through `refused_at_submit`. It reads the base's records again with the `before` from before the claim, ends the work on a landing in the write that counts the submit, keeps an open entry as the place's submission, and otherwise records the refusal as before (design 2). Check: as 1.1.
- [ ] 2.3 A request answered for the place's open entry's request keeps that entry as the place's submission (design 3). Check: as 1.1.
