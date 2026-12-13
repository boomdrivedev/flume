# Tasks

Each task names the narrowest check that shows it done, run as written. `<base>` is the branch that the place running it was cut from and lands on.

## 1. The specs

- [x] 1.1 The delta specs of `launch-offers`, `launching` and `seam-contracts` hold each requirement within OpenSpec's bound as the archive writes it. Check: `sluice exec <base> -- moon run root:changes`.

## 2. The seams

- [x] 2.1 Git's history gives `named_branch`, the reader reads it in flume's own process, and the fake history gives the branch the repository was made with; the history scenario "a branch the copy names" and `a_named_branch_is_heads_else_origins_first` hold the `seam-contracts` scenarios (design 2). Check: `sluice exec <base> -- cargo test -p flume --lib git::tests` and `sluice exec <base> -- cargo test -p flume --test host the_history_scenarios_pass_against_git`.
- [x] 2.2 The kinds seam gives `read_binding_on`, weir's profile reads it at `origin/<branch>` as the copy holds it, and `the_binding_is_read_at_a_branch_the_copy_names` holds the `seam-contracts` scenario (design 3). Check: `sluice exec <base> -- cargo test -p flume --test profiles the_binding_is_read_at_a_branch_the_copy_names`.
- [x] 2.3 The fake history's record of a repository with no `origin` makes no call and gives the branch its `HEAD` names, and a test's scratch repository standing for a host's clone names `main` as its default branch (design 4). Check: `sluice exec <base> -- cargo test -p flume --test profiles kinds_weir place_git_worktree`.

## 3. The decision

- [x] 3.1 An offer's decision reads a branch the copy names and the binding there, records nothing, and the take's launch records the default branch; the engine scenarios `a_decision_records_no_default_branch`, `a_lack_the_takes_launch_finds_ends_refused` and `an_offer_naming_no_base` hold the `launch-offers` and `launching` scenarios (design 1). Check: `sluice exec <base> -- cargo test -p flume-conformance --test engine`.
- [x] 3.2 The count over the fakes decides an offer naming no base in each round over a copy with no default branch, and holds the `seam-contracts` scenario "The calls of a launch over a copy with no default branch". Check: `sluice exec <base> -- moon run conformance:calls`.

## 4. No tool named outside a profile

- [x] 4.1 The core, the seams, the fakes, the conformance suite and the `flume` crate outside its profiles cite `a-host-fetches-only-for-an-act-even-under-load` and `flumes-reads-start-no-git-process`, and name no tool. Check: `sluice exec <base> -- cargo test -p flume-conformance --test no_tool`.
