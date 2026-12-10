# Verify: flume-names-itself-each-places-submitter-and-guards-only-places

Checked on 2026-12-09 at
`change/flume-names-itself-each-places-submitter-and-guards-only-places`
0f4f31426, cut from `bolt/flume-is-each-places-one-submitter` at
f6ca901e2, which is still the bolt's head on origin. The check covers the
change's proposal, design, five delta specs and tasks.

**The work holds, and the change is archived.** The gate's whole checks
pass at 0f4f31426. Every task is done as OpenSpec reads them, and the
change passes the strict check. Every requirement of the five specs is
built, and each of their 36 scenarios has a test that asserts its WHEN
and THEN. Each task's own check passes, the tools tests over the pinned
sluice 0.122.0 among them.

## The whole checks

`devenv shell -- sluice exec bolt/flume-is-each-places-one-submitter`,
run once with the worktree clean, ran the gate's `#check-static` tasks
that 0f4f31426 affects against the bolt at f6ca901e2. It passed all 23
and recorded their results for 0f4f314:

- `seams`, `fakes`, `core`, `conformance`, `flume`, `events` and
  `host-socket`: format and lint;
- `events:schema-generated`;
- `nix`: format, lint and typecheck;
- `plugin-claude`: format and typecheck;
- `plugin-herdr:lint`;
- `models:typecheck`;
- `root:format`.

## OpenSpec

- **Tasks.** `openspec instructions apply --change flume-names-itself-each-places-submitter-and-guards-only-places --json`
  gives the state `all_done`: all 31 tasks of the six groups are done,
  and none is open.
- **Validation.** `openspec validate flume-names-itself-each-places-submitter-and-guards-only-places --strict`
  answers "Change 'flume-names-itself-each-places-submitter-and-guards-only-places' is valid".

## Each task's own check

The gate runs no test, so each task's check was run once as the task
names it, after the gate:

| Tasks | Check | Outcome |
|---|---|---|
| 1.1, 1.2 | `cargo test -p flume-seams` `a_worktrees_claim_and_its_release`, `a_submitters_act` | 2 passed |
| 1.3, 1.4 | `cargo test -p flume-fakes` `the_fake_merge_queue_keeps_each_claim_until_its_release`, `the_fake_submitter_records_each_act` | 2 passed |
| 1.5 | `cargo test -p flume-conformance --test seams the_fake_merge_queue_passes_the_claim_scenarios` | 1 passed |
| 2.2 to 2.6 | `cargo test -p flume-conformance --test engine` `each_place_names_flume_host_its_submitter`, `the_engine_passes_its_scenarios` | 2 passed |
| 2.1, 2.7 | `cargo test -p flume-core` | 132 passed |
| 3.1 to 3.3, 3.5, 4.1 to 4.3, 5.1, 5.2 | `cargo test -p flume --lib` with the 14 tests the tasks name | 14 passed |
| 3.4, 5.3 | `cargo test -p flume --test profiles` `a_take_submits_the_base_by_name_and_is_read_from_the_branchs_records`, `hooks::` | 38 passed |
| 6.2 to 6.6 | `cargo test -p flume --features tools --test tools` with the nine tests the tasks and the merge-queue-profile scenarios name, over sluice 0.122.0 | 9 passed |
| 3.6, 5.4 | `sluice exec bolt/flume-is-each-places-one-submitter -- moon run site:build` | passed |
| 6.1 | `sluice exec bolt/flume-is-each-places-one-submitter -- moon run root:toolchain` | passed |

`site:build` warned that moon could not archive its outputs into its
cache. The build passed, and the warning is moon's cache, not the work.

## The specs against the work

### place-submitter (7 requirements, 12 scenarios)

- **A launch claims before its first start.** `launch.rs` calls
  `claim_worktree` once the place is made, before readiness and the first
  start. `has_worktree` keeps a base place and a standing role's place
  out. The scenarios `submitters: a launch claims its worktree before its
  first start` and `submitters: a base place and a standing role claim no
  worktree` assert the claim held on `fix/one`, logged before the first
  open, and no claim for `train/a` or the woken role.
- **A refused claim leaves the launch whole.** `submitters: a refused
  claim leaves the launch whole` asserts the first stage opened, the place
  live and no claim held. `WorktreeClaims::record` keeps a refusal said
  until its words change, and `a_refused_worktree_claim_is_said_once`
  asserts two lines over four settles, each naming the place and its
  words.
- **Claimed at flume host's start, and again after each settle.**
  `claim_at_start` runs once flume host's stores are open and its socket
  is bound. `Watch::settle` calls `claim_refused_worktrees` and
  `say_refusals`. The two engine scenarios and
  `flume_host_claims_each_live_place_at_its_start` assert the live fix's
  claim alone, and no second claim at the second settle.
- **Released before removal.** `tidy.rs` and a dead launch's cleanup in
  `settle.rs` release before the place seam's remove. A refused release
  goes into `Tidied::worktree_claims_kept` and keeps no place. The two
  tidy scenarios assert the worktree still stood with no remove made when
  the release was asked, and the removal with the words given.
- **Only flume host's engine acts.** `submit`, `take_base`,
  `claim_worktree` and `release_worktree` ask the engine's submitter
  where it holds one. `profiles.rs` gives every engine
  `SocketSubmitter`, and `Opened::cores` takes it away from flume host's.
  `submitters: an engine with a submitter asks it for each act` asserts
  the four acts and no call of the fake merge queue's.
- **The `submitter` ask.** `served.rs` takes the ask, makes it through
  `act_as_submitter` on the blocking pool and answers `taken` or `error`.
  `a_submitter_ask_is_made_in_flume_hosts_engine` and
  `a_commands_retry_is_submitted_by_flume_host` assert both scenarios.
- **Only flume host submits through the pinned sluice.**
  `a_place_is_submitted_only_by_flume_host` asserts sluice's claim on
  `fix/one`, the script's exit 7 with sluice's words naming the submitter
  and `fix/one`, nothing queued, and the retry queued and landed from the
  place's worktree.

### merge-queue-profile (6 requirements, 15 scenarios)

The profile's `submitted` asks `submit` on sluice host's socket after its
hello, reads the release from the hello's `version`, and starts no
`sluice` command. `claim_worktree` and `release_worktree` send `claim`
and `release-claim` naming flume host's socket. The unit tests over the
stand-in sluice host assert the drive, release, claimed-refusal, claim
and release scenarios. The stand-in of
`merge_queue_sluice_documents.rs` asserts the take's one `submit` ask.
The tools tests over sluice 0.122.0 assert the herdr and Rex
submissions with no session and no `sluice` command, the base place's
branch and the take with no `--version` and no `submit` logged, and the
take in conflict.

### seam-contracts (3 requirements, 4 scenarios)

`MergeQueue` gains `claim_worktree` and `release_worktree`, each
defaulting to `NotOffered`. `flume_seams::Submitter` and `SubmitterAct`
form the submitter seam. The round trips, `a claim stands until its
release` over the fake and the pinned sluice,
`submitters: a merge queue that offers no claim is asked once` and
`a_commands_retry_is_submitted_by_flume_host` assert the four scenarios.

### seam-fakes (2 requirements, 2 scenarios)

`FakeMergeQueue` keeps each claim with its branch until its release,
logs both, and scripts refusals and no claim. `FakeSubmitter` records
each act. Their two tests assert both scenarios as worded.

### agent-profile (1 requirement, 3 scenarios)

The Claude Code profile sets `FLUME_BRANCH` only where the place's
branch is not empty. `Start::of` reads an empty variable as none, and
PreToolUse refuses only where the start names a branch.
`the_command_names_the_places_branch_only_where_it_has_one`,
`a_start_with_no_branch_is_not_guarded` and `an_agent_tries_to_push`
assert the three scenarios.

## Findings

None. No requirement or scenario falls short of the work.
