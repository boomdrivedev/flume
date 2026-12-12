# Verify: flumes-reads-start-no-git-process

The work on `change/flumes-reads-start-no-git-process`, at `d9b0bcb8b`, holds the change. The gate's checks pass, every task is done, the change is valid under `--strict`, and each requirement and scenario of its specs is met by the code and by a test that the scenario names.

## The checks

`sluice exec bolt/flumes-status-reads-start-no-git` was run once, with no command after it. It ran the checks that the worktree's own changes affect since `0e0e1f0` on `bolt/flumes-status-reads-start-no-git`. **19 tasks passed and none failed.** sluice recorded the results under their keys for `d9b0bcb`.

| Project | Tasks |
|---|---|
| `conformance` | `format`, `lint`, `calls` (`reads_under_load_call_no_remote` ok) |
| `core` | `format`, `lint` |
| `events` | `format`, `lint`, `schema-generated` |
| `fakes` | `format`, `lint` |
| `flume` | `format`, `lint`, `calls` (`a_bolt_the_copy_lacks_is_unlanded_with_no_call` and `reads_of_status_settles_and_wakes_call_no_remote` ok) |
| `host-socket` | `format`, `lint` |
| `nix` | `typecheck` |
| `root` | `format` |
| `seams` | `format`, `lint` |

## OpenSpec

- `openspec instructions apply --change flumes-reads-start-no-git-process --json` gives `state: all_done`: tasks 1.1 to 6.1, 20 of 20, are done.
- `openspec validate flumes-reads-start-no-git-process --strict` gives `Change 'flumes-reads-start-no-git-process' is valid`.

## Requirements and scenarios

### git-reads

- **Reads start no git process.** `crates/flume/tests/profiles/reads/main.rs` is declared in `crates/flume/Cargo.toml` with `harness = false`. It puts a counting `git` first on its path and counts only the calls whose parent is the test's process. It builds a clone of an origin with five bolts on `train/*` and a policy that lands `main`, plus a live place `fix/work` whose worktree is locked with words and holds an uncommitted `README` and an untracked `notes.txt`. The clone also holds a change and kinds. It runs 100 rounds of the history's reads, the place, change, kinds and merge queue profiles' reads, and a forecast, and asserts that the count is 0 and that each round equals the first. Then it asserts each bolt's head, the place's branch, head and work, the change's tasks and planning, the kinds, the binding, the default branch and `main` at origin as the copy holds it.
  - *A read that git cannot answer:* the same rounds read a revision that the clone does not hold, a path that the revision lacks and a folder that holds no repository. Each answers with none, nothing or could not read, and is counted in the 0.
- **Reads read no git state through a program.** The sluice profile's `forecast` asks sluice host's socket, and the unit test `the_forecast_is_asked_of_sluice_host_on_its_socket_and_starts_no_sluice` gives the seam a `sluice` that is no program and logs its calls. It asserts the stand-in's answer, the ask it read and that no `sluice` ran.
- **git runs only for an act or a call to a remote.** `Git` in `crates/flume/src/git.rs` keeps only `add_worktree`, `prune_worktrees`, `remove_worktree`, `move_checkout`, `cherry`, `delete_branch`, `fetch_branch` and `remote_holds`. Outside the tests, `Git::at` is called only for those acts and for `origin_branch`'s fetch. The reads test moves the standing role's checkout to a bolt after its rounds, asserts that the count is above 0 and reads the checkout at the bolt.

### history-and-host

- **Git's history read in flume's own process.** `GitHistory` reads through `Reader`, which opens the repository with gix at each read. `the_history_scenarios_pass_against_git` runs the scenarios.
  - *The newest commit touching a path is git's:* `the_newest_commit_touching_a_path_is_gits` covers five histories: a line, a merge whose one side touches the path, a merge whose both sides touch it, a merge that changes it from both parents and a commit that puts it back. At each head and from each start, it compares the answers with `git log -1`, `git log <start>..<head> --` and `git merge-base --is-ancestor`, run by the test.
- **The default branch read in flume's own process.** `Reader::default_branch` reads `origin/HEAD` from the copy, else `HEAD`'s branch where there is no `origin`, never an unborn branch. `the_default_branch_is_the_remotes` is the scenario.
- **The repository's origin read in flume's own process.** `origin_url` reads `remote.origin.url` as configured. `a_rewritten_origin_is_read_as_configured` and the history scenarios cover it.

### place-profile

- **A place is a plain git worktree.** The make, the removal, the prune, the move and the branch's `cherry` and `branch -D` stay git acts. The reads of a place, its location and the claimed folder go through `Reader::worktrees` and `Reader::status`. The seam scenarios, S10 and S9 stay in `crates/flume/tests/profiles/place_git_worktree.rs`.
  - *A place's work is what git status names:* `a_places_work_is_what_git_status_names` reads nine cases: staged, changed, renamed, deleted, conflict, untracked in `new/folder` with an ignored file, detached, locked with words and locked with none. It compares each with `git status --porcelain=v2 --branch --untracked-files=all -z` run in the place, checks that the ignored file is never read and checks the lock's words, `locked` where the lock gives none.

### merge-queue-profile

- **sluice forecasts a base place's branch.** `forecast` asks `{"ask":"forecast","folder","branch","worktree","head","json":true}` on sluice host's socket and reads the code and `conflict` as before. With no sluice host on the socket, it could not read, naming the socket.
  - *A forecast starts no program:* the unit test asserts a conflict on `README.md` with the answer's head and base, and the ask `forecast` naming `main`, `train/a` as head and the repository as folder and worktree. With the stand-in's socket gone, the forecast could not read, naming the socket, and no `sluice` ran.
  - *A base place's branch forecast over a scratch repository:* this scenario's text is unchanged, and its test runs the pinned sluice in the tools layer, which the gate does not run.

### launch-offers

- **A host decides an offer from its copy.** `offer_resolves` calls `resolve_launch` with `BaseRead::Held`. `base_held` reads the merge queue's `base_held`, else `origin_held`, else the clone's own branch. The launch from a won take, in `offers.rs` line 284, reads with `BaseRead::Now`.
  - *A decision reads the copy:* the engine scenario `an_offers_decision_reads_the_copy` in `crates/flume-conformance/src/engine/launch_offers.rs` brings an offer of a clone whose merge queue lands its base, and one of a clone that binds no merge queue. It decides three times and asserts two takes, no `origin_branch` or `base_revision` logged, `origin_held` read, and each take's kinds read at the base as the copy holds it.

### seam-contracts

- **The merge queue seam reads the copy.** `base_revision` is reached only from `BaseRead::Now`: a launch, a submit and a take.
  - *The calls of reads under load:* `crates/flume-conformance/src/engine/calls.rs` adds a decision of the drive's offers to each of its 100 rounds, with an open offer into a stream with no room declined. It counts `origin_branch` and `base_revision` and finds none. `conformance:calls` passed in the gate.

## Outcome

The checks pass and the work holds. The change is archived with `openspec archive flumes-reads-start-no-git-process --yes`.
